use serde::Serialize;
use std::{path::PathBuf, sync::Mutex, time::Instant};
use tauri::{DragDropEvent, Manager, ipc::Channel};

#[derive(Serialize)]
pub(crate) struct ModDrag {
    position: Option<tauri::PhysicalPosition<f64>>,
    drop_id: Option<u32>,
}

#[derive(Default)]
pub(crate) struct ModDrops {
    channel: Option<Channel<ModDrag>>,
    sequence: u32,
    pending: Option<(Instant, Option<PathBuf>)>,
}

impl ModDrops {
    fn update(&mut self, event: &DragDropEvent) -> ModDrag {
        self.pending = None;
        let (position, drop_id) = match event {
            DragDropEvent::Enter { position, .. } | DragDropEvent::Over { position } => {
                (Some(*position), None)
            }
            DragDropEvent::Drop { paths, position } => {
                self.sequence = self.sequence.wrapping_add(1);
                let file = match paths.as_slice() {
                    [file] => Some(file.clone()),
                    _ => None,
                };
                self.pending = Some((Instant::now(), file));
                (Some(*position), Some(self.sequence))
            }
            _ => (None, None),
        };
        ModDrag { position, drop_id }
    }

    #[cfg(any(windows, test))]
    fn take(&mut self, id: u32) -> Result<PathBuf, &'static str> {
        if id == self.sequence
            && let Some((time, path)) = self.pending.take()
            && time.elapsed().as_secs() < 5
        {
            return path.ok_or("Suelta un solo archivo JAR a la vez.");
        }
        Err("La selección caducó. Vuelve a soltar el mod.")
    }
}

#[tauri::command]
pub(crate) fn watch_mod_drops(
    state: tauri::State<'_, Mutex<ModDrops>>,
    channel: Channel<ModDrag>,
) -> Result<(), &'static str> {
    if !cfg!(windows) {
        return Err("La importación de mods está disponible en Windows.");
    }
    let mut drops = state
        .lock()
        .map_err(|_| "No se pudo habilitar el arrastre.")?;
    drops.pending = None;
    drops.channel = Some(channel);
    Ok(())
}

pub(crate) fn handle(window: &tauri::Window, event: &DragDropEvent) {
    let state = window.state::<Mutex<ModDrops>>();
    if let Ok(mut drops) = state.lock()
        && let Some(channel) = drops.channel.clone()
    {
        let message = drops.update(event);
        drop(drops);
        let _ = channel.send(message);
    }
}

#[cfg(windows)]
pub(crate) fn take(window: &tauri::WebviewWindow, id: u32) -> Result<PathBuf, &'static str> {
    window
        .state::<Mutex<ModDrops>>()
        .lock()
        .map_err(|_| "No se pudo leer la selección.")?
        .take(id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn drops_are_single_use_and_never_send_paths_to_the_page() {
        let mut state = ModDrops::default();
        let event = |paths| DragDropEvent::Drop {
            paths,
            position: tauri::PhysicalPosition::new(10., 20.),
        };
        let first = state.update(&event(vec!["a.jar".into()]));
        assert_eq!(
            serde_json::to_value(&first).unwrap(),
            serde_json::json!({"position":{"x":10.0,"y":20.0},"drop_id":1})
        );
        state.update(&event(vec!["b.jar".into()]));
        assert!(state.take(1).is_err());
        assert_eq!(state.take(2).unwrap(), PathBuf::from("b.jar"));
        assert!(state.take(2).is_err());
        state.update(&event(vec!["a.jar".into(), "b.jar".into()]));
        assert!(state.take(3).is_err());
        state.update(&event(vec!["a.jar".into()]));
        state.update(&DragDropEvent::Leave);
        assert!(state.take(4).is_err());
        state.update(&event(vec!["a.jar".into()]));
        state.pending.as_mut().unwrap().0 -= std::time::Duration::from_secs(6);
        assert!(state.take(5).is_err());
    }
}
