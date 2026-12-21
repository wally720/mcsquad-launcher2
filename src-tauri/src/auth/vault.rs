use super::valid_client_id;
use keyring::{Entry, Error};
use oauth2::RefreshToken;

#[derive(Debug, PartialEq, Eq)]
pub enum VaultError {
    InvalidIdentity,
    InvalidToken,
    Unavailable,
}

pub struct AccountVault(Entry);

impl AccountVault {
    #[cfg(test)]
    pub(crate) fn mock() -> Self {
        Self(Entry::new_with_credential(Box::<
            keyring::mock::MockCredential,
        >::default()))
    }

    /// Use only the platform credential store; never fall back to plaintext configuration files.
    pub fn new(client_id: &str, account_uuid: &str) -> Result<Self, VaultError> {
        let (service, account) = identity_key(client_id, account_uuid)?;
        // keyring uses a non-persistent mock on unsupported targets. Do not treat it as a vault.
        if !cfg!(any(
            target_os = "windows",
            target_os = "macos",
            target_os = "linux"
        )) {
            return Err(VaultError::Unavailable);
        }
        Entry::new(&service, &account)
            .map(Self)
            .map_err(|_| VaultError::Unavailable)
    }

    pub fn remember(&self, refresh: &RefreshToken) -> Result<(), VaultError> {
        if refresh.secret().is_empty() || refresh.secret().chars().any(char::is_control) {
            return Err(VaultError::InvalidToken);
        }
        self.0
            .set_password(refresh.secret())
            .map_err(|_| VaultError::Unavailable)
    }

    pub fn refresh_token(&self) -> Result<Option<RefreshToken>, VaultError> {
        match self.0.get_password() {
            Ok(value) if !value.is_empty() => Ok(Some(RefreshToken::new(value))),
            Ok(_) => Err(VaultError::InvalidToken),
            Err(Error::NoEntry) => Ok(None),
            Err(_) => Err(VaultError::Unavailable),
        }
    }

    pub fn forget(&self) -> Result<(), VaultError> {
        match self.0.delete_credential() {
            Ok(()) | Err(Error::NoEntry) => Ok(()),
            Err(_) => Err(VaultError::Unavailable),
        }
    }
}

fn identity_key(client_id: &str, account_uuid: &str) -> Result<(String, String), VaultError> {
    if !valid_client_id(client_id)
        || account_uuid.len() != 32
        || !account_uuid.bytes().all(|byte| byte.is_ascii_hexdigit())
    {
        return Err(VaultError::InvalidIdentity);
    }
    Ok((
        format!(
            "com.mcsquad.launcher.microsoft.{}",
            client_id.to_ascii_lowercase()
        ),
        account_uuid.to_ascii_lowercase(),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn namespaces_tokens_per_registered_application_and_account() {
        let account = "AABBCCDDAABBCCDDAABBCCDDAABBCCDD";
        let first = identity_key("a1234567-0000-0000-0000-000000000123", account).unwrap();
        let second = identity_key("b1234567-0000-0000-0000-000000000123", account).unwrap();
        assert_ne!(first.0, second.0);
        assert_eq!(first.1, account.to_ascii_lowercase());
        assert!(identity_key("not-an-app", account).is_err());
    }

    #[test]
    fn stores_rotates_and_forgets_without_using_the_host_vault_in_tests() {
        let vault = AccountVault(Entry::new_with_credential(Box::<
            keyring::mock::MockCredential,
        >::default()));
        assert!(vault.refresh_token().unwrap().is_none());
        vault
            .remember(&RefreshToken::new("fixture-1".into()))
            .unwrap();
        vault
            .remember(&RefreshToken::new("fixture-2".into()))
            .unwrap();
        assert_eq!(
            vault.refresh_token().unwrap().unwrap().secret(),
            "fixture-2"
        );
        vault.forget().unwrap();
        vault.forget().unwrap();
        assert!(vault.refresh_token().unwrap().is_none());
    }
}
