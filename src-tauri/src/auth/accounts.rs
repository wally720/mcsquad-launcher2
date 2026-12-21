use super::{
    MicrosoftAuthError, MicrosoftSession,
    minecraft::{MinecraftAuthError, MinecraftProfile, MinecraftSession, login_minecraft},
    refresh_microsoft, valid_client_id,
    vault::{AccountVault, VaultError},
};
use crate::storage::write_atomically;
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    fs, io,
    path::{Path, PathBuf},
    sync::atomic::{AtomicBool, Ordering},
};

#[derive(Debug, PartialEq, Eq)]
pub enum AccountError {
    InvalidConfiguration,
    InvalidMetadata,
    MetadataIo(io::ErrorKind),
    MissingAccount,
    ReauthenticationRequired,
    AccountChanged,
    Microsoft(MicrosoftAuthError),
    Minecraft(MinecraftAuthError),
    Vault(VaultError),
}

/// Only the public display profile and selection are persisted here.
#[derive(Default, Serialize, Deserialize)]
pub struct AccountIndex {
    profiles: BTreeMap<String, MinecraftProfile>,
    selected: Option<String>,
}

impl AccountIndex {
    pub fn profiles(&self) -> impl Iterator<Item = &MinecraftProfile> {
        self.profiles.values()
    }

    pub fn active(&self) -> Option<&MinecraftProfile> {
        self.selected.as_ref().and_then(|id| self.profiles.get(id))
    }

    fn validate(&self) -> Result<(), AccountError> {
        if self
            .selected
            .as_ref()
            .is_some_and(|id| !self.profiles.contains_key(id))
            || self
                .profiles
                .iter()
                .any(|(id, profile)| !valid_profile(profile) || id != &profile.id)
        {
            return Err(AccountError::InvalidMetadata);
        }
        Ok(())
    }
}

pub struct AccountStore {
    client_id: String,
    file: PathBuf,
}

impl AccountStore {
    pub fn new(app_data: &Path, client_id: &str) -> Result<Self, AccountError> {
        if !app_data.is_absolute() || !valid_client_id(client_id) {
            return Err(AccountError::InvalidConfiguration);
        }
        let client_id = client_id.to_ascii_lowercase();
        let file = app_data.join(format!("accounts-{client_id}.json"));
        Ok(Self { client_id, file })
    }

    pub fn read(&self) -> Result<AccountIndex, AccountError> {
        match fs::read(&self.file) {
            Ok(bytes) => {
                let index: AccountIndex =
                    serde_json::from_slice(&bytes).map_err(|_| AccountError::InvalidMetadata)?;
                index.validate()?;
                Ok(index)
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(AccountIndex::default()),
            Err(error) => Err(metadata_error(error)),
        }
    }

    /// Call from a worker after PKCE succeeds. Only the vault receives the rotating refresh token.
    pub fn remember(
        &self,
        microsoft: &MicrosoftSession,
        cancelled: &AtomicBool,
    ) -> Result<MinecraftSession, AccountError> {
        let minecraft = login_minecraft(microsoft).map_err(AccountError::Minecraft)?;
        let refresh = microsoft
            .refresh_token
            .as_ref()
            .ok_or(AccountError::ReauthenticationRequired)?;
        if cancelled.load(Ordering::Acquire) {
            return Err(AccountError::Microsoft(MicrosoftAuthError::Cancelled));
        }
        let vault = self.vault(&minecraft.profile.id)?;
        self.record(&minecraft.profile, refresh, &vault)?;
        Ok(minecraft)
    }

    pub fn select(&self, account: &str) -> Result<(), AccountError> {
        let mut index = self.read()?;
        if !index.profiles.contains_key(account) {
            return Err(AccountError::MissingAccount);
        }
        index.selected = Some(account.to_owned());
        self.write(&index)
    }

    /// Renew only the selected account; never overwrite credentials if the returned UUID changes.
    pub fn renew_selected(&self) -> Result<MinecraftSession, AccountError> {
        let index = self.read()?;
        let account = index.active().ok_or(AccountError::MissingAccount)?;
        let vault = self.vault(&account.id)?;
        let prior = vault
            .refresh_token()
            .map_err(AccountError::Vault)?
            .ok_or(AccountError::ReauthenticationRequired)?;
        let microsoft =
            refresh_microsoft(&self.client_id, &prior).map_err(AccountError::Microsoft)?;
        let minecraft = login_minecraft(&microsoft).map_err(AccountError::Minecraft)?;
        if minecraft.profile.id != account.id {
            return Err(AccountError::AccountChanged);
        }
        let refresh = microsoft
            .refresh_token
            .as_ref()
            .ok_or(AccountError::ReauthenticationRequired)?;
        self.record(&minecraft.profile, refresh, &vault)?;
        Ok(minecraft)
    }

    pub fn forget(&self, account: &str) -> Result<(), AccountError> {
        let mut index = self.read()?;
        if index.profiles.remove(account).is_none() {
            return Err(AccountError::MissingAccount);
        }
        self.vault(account)?.forget().map_err(AccountError::Vault)?;
        if index.selected.as_deref() == Some(account) {
            index.selected = None;
        }
        self.write(&index)
    }

    fn vault(&self, account: &str) -> Result<AccountVault, AccountError> {
        AccountVault::new(&self.client_id, account).map_err(AccountError::Vault)
    }

    fn record(
        &self,
        profile: &MinecraftProfile,
        refresh: &oauth2::RefreshToken,
        vault: &AccountVault,
    ) -> Result<(), AccountError> {
        if !valid_profile(profile) {
            return Err(AccountError::InvalidMetadata);
        }
        let mut index = self.read()?;
        let previous = vault.refresh_token().map_err(AccountError::Vault)?;
        vault.remember(refresh).map_err(AccountError::Vault)?;
        index.profiles.insert(profile.id.clone(), profile.clone());
        index.selected = Some(profile.id.clone());
        if let Err(error) = self.write(&index) {
            match previous {
                Some(old) => vault.remember(&old),
                None => vault.forget(),
            }
            .map_err(AccountError::Vault)?;
            return Err(error);
        }
        Ok(())
    }

    fn write(&self, index: &AccountIndex) -> Result<(), AccountError> {
        index.validate()?;
        let data = serde_json::to_vec(index).map_err(|_| AccountError::InvalidMetadata)?;
        write_atomically(&self.file, &data).map_err(metadata_error)
    }
}

fn valid_profile(profile: &MinecraftProfile) -> bool {
    profile.id.len() == 32
        && profile
            .id
            .bytes()
            .all(|byte| byte.is_ascii_hexdigit() && !byte.is_ascii_uppercase())
        && (3..=16).contains(&profile.name.len())
        && profile
            .name
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_')
}

fn metadata_error(error: io::Error) -> AccountError {
    AccountError::MetadataIo(error.kind())
}

#[cfg(test)]
mod tests {
    use super::*;
    const CLIENT: &str = "a1234567-0000-0000-0000-000000000123";
    const ACCOUNT: &str = "012345670123012301230123456789ab";

    #[test]
    fn saves_only_profile_metadata_and_never_the_refresh_token() {
        let temp = tempfile::tempdir().unwrap();
        let store = AccountStore::new(temp.path(), CLIENT).unwrap();
        let profile = MinecraftProfile {
            id: ACCOUNT.into(),
            name: "PlayerTest".into(),
        };
        let vault = AccountVault::mock();
        store
            .record(
                &profile,
                &oauth2::RefreshToken::new("synthetic-secret".into()),
                &vault,
            )
            .unwrap();
        assert_eq!(store.read().unwrap().active().unwrap().id, ACCOUNT);
        assert_eq!(
            vault.refresh_token().unwrap().unwrap().secret(),
            "synthetic-secret"
        );
        let text = fs::read_to_string(&store.file).unwrap();
        assert!(text.contains("PlayerTest"));
        assert!(!text.contains("synthetic-secret"));
        assert_eq!(store.select("unknown"), Err(AccountError::MissingAccount));
    }

    #[test]
    fn preserves_vault_when_profile_metadata_is_invalid() {
        let temp = tempfile::tempdir().unwrap();
        let store = AccountStore::new(temp.path(), CLIENT).unwrap();
        fs::write(&store.file, b"{bad").unwrap();
        let profile = MinecraftProfile {
            id: ACCOUNT.into(),
            name: "PlayerTest".into(),
        };
        let vault = AccountVault::mock();
        assert_eq!(
            store.record(
                &profile,
                &oauth2::RefreshToken::new("synthetic-secret".into()),
                &vault
            ),
            Err(AccountError::InvalidMetadata)
        );
        assert!(vault.refresh_token().unwrap().is_none());
        assert_eq!(fs::read(&store.file).unwrap(), b"{bad");
    }
}
