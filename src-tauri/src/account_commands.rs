use mcsquad_launcher::auth::{
    MCSQUAD_CLIENT_ID, MicrosoftAuthError, MicrosoftLogin,
    accounts::{AccountError, AccountIndex, AccountStore},
    minecraft::{MinecraftAuthError, MinecraftProfile, Service},
};
use std::{
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
    time::Duration,
};
use tauri::{AppHandle, Manager, State, async_runtime::spawn_blocking};
use tauri_plugin_opener::OpenerExt;

#[derive(Default)]
pub struct AccountOperations(Arc<Mutex<Option<Arc<AtomicBool>>>>);

pub(crate) struct Operation {
    active: Arc<Mutex<Option<Arc<AtomicBool>>>>,
    cancelled: Arc<AtomicBool>,
}

impl Drop for Operation {
    fn drop(&mut self) {
        if let Ok(mut active) = self.active.lock() {
            *active = None;
        }
    }
}

impl AccountOperations {
    pub(crate) fn reserve(&self) -> Result<Operation, &'static str> {
        let mut active = self
            .0
            .lock()
            .map_err(|_| "No se pudo acceder a las cuentas.")?;
        if active.is_some() {
            return Err("Hay otra operación de cuenta en curso.");
        }
        let cancelled = Arc::new(AtomicBool::new(false));
        *active = Some(cancelled.clone());
        Ok(Operation {
            active: self.0.clone(),
            cancelled,
        })
    }
}

pub(crate) fn store(app: &AppHandle) -> Result<AccountStore, &'static str> {
    let dir = app
        .path()
        .app_local_data_dir()
        .map_err(|_| "No se encontró el directorio de cuentas.")?;
    AccountStore::new(&dir, MCSQUAD_CLIENT_ID).map_err(account_error)
}

#[tauri::command]
pub async fn list_accounts(app: AppHandle) -> Result<AccountIndex, &'static str> {
    let store = store(&app)?;
    spawn_blocking(move || store.read().map_err(account_error))
        .await
        .map_err(|_| "No se pudieron leer las cuentas.")?
}

#[tauri::command]
pub async fn sign_in_microsoft(
    app: AppHandle,
    ops: State<'_, AccountOperations>,
) -> Result<MinecraftProfile, &'static str> {
    let operation = ops.reserve()?;
    let store = store(&app)?;
    let login = MicrosoftLogin::begin(MCSQUAD_CLIENT_ID).map_err(microsoft_error)?;
    // The renderer cannot supply or open arbitrary URLs with this command.
    app.opener()
        .open_url(login.authorization_url().as_str(), None::<&str>)
        .map_err(|_| "No se pudo abrir el navegador.")?;
    spawn_blocking(move || {
        let microsoft = login
            .finish(&operation.cancelled, Duration::from_secs(180))
            .map_err(microsoft_error)?;
        store
            .remember(&microsoft, &operation.cancelled)
            .map(|session| session.profile)
            .map_err(account_error)
    })
    .await
    .map_err(|_| "No se pudo completar el inicio de sesión.")?
}

#[tauri::command]
pub fn cancel_account_operation(ops: State<'_, AccountOperations>) -> Result<(), &'static str> {
    let active = ops
        .0
        .lock()
        .map_err(|_| "No se pudo cancelar la operación.")?;
    if let Some(cancelled) = active.as_ref() {
        cancelled.store(true, Ordering::Release);
    }
    Ok(())
}

#[tauri::command]
pub async fn select_account(
    app: AppHandle,
    ops: State<'_, AccountOperations>,
    account: String,
) -> Result<(), &'static str> {
    let operation = ops.reserve()?;
    let store = store(&app)?;
    spawn_blocking(move || {
        let _operation = operation;
        store.select(&account).map_err(account_error)
    })
    .await
    .map_err(|_| "No se pudo seleccionar la cuenta.")?
}

#[tauri::command]
pub async fn forget_account(
    app: AppHandle,
    ops: State<'_, AccountOperations>,
    account: String,
) -> Result<(), &'static str> {
    let operation = ops.reserve()?;
    let store = store(&app)?;
    spawn_blocking(move || {
        let _operation = operation;
        store.forget(&account).map_err(account_error)
    })
    .await
    .map_err(|_| "No se pudo cerrar la sesión local.")?
}

fn microsoft_error(error: MicrosoftAuthError) -> &'static str {
    match error {
        MicrosoftAuthError::Cancelled => "Se canceló el inicio de sesión.",
        MicrosoftAuthError::CallbackTimeout => {
            "No se recibió la respuesta de Microsoft. Verificá el inicio de sesión en el navegador."
        }
        MicrosoftAuthError::AuthorizationRejected => "Microsoft no concedió acceso.",
        MicrosoftAuthError::InvalidConfiguration => {
            "La aplicación de Microsoft no está configurada correctamente."
        }
        MicrosoftAuthError::Listener(_) => "No se pudo iniciar la redirección local.",
        MicrosoftAuthError::TokenExchange => {
            "No se pudo completar el inicio de sesión con Microsoft."
        }
    }
}

pub(crate) fn account_error(error: AccountError) -> &'static str {
    match error {
        AccountError::Microsoft(error) => microsoft_error(error),
        AccountError::Minecraft(MinecraftAuthError::MissingProfile) => {
            "La cuenta no tiene un perfil de Minecraft: Java Edition."
        }
        AccountError::Minecraft(MinecraftAuthError::Rejected(Service::MinecraftLogin, 403)) => {
            "Minecraft Services rechazó el acceso de la aplicación."
        }
        AccountError::Minecraft(_) => "No se pudo verificar la cuenta de Xbox o Minecraft.",
        AccountError::Vault(_) => "No se pudo acceder al almacén seguro de credenciales.",
        AccountError::ReauthenticationRequired => "La cuenta requiere iniciar sesión de nuevo.",
        AccountError::MissingAccount => "No se encontró la cuenta.",
        AccountError::AccountChanged => "Microsoft devolvió un perfil distinto del seleccionado.",
        _ => "No se pudieron guardar o leer las cuentas.",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_one_account_operation_runs_and_it_can_be_cancelled() {
        let ops = AccountOperations::default();
        let operation = ops.reserve().unwrap();
        assert!(ops.reserve().is_err());
        if let Some(flag) = ops.0.lock().unwrap().as_ref() {
            flag.store(true, Ordering::Release);
        }
        assert!(operation.cancelled.load(Ordering::Acquire));
        drop(operation);
        assert!(!ops.reserve().unwrap().cancelled.load(Ordering::Acquire));
    }
}
