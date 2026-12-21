use std::{
    fs::{File, OpenOptions},
    io::{BufRead, BufReader, Read, Write},
    path::{Path, PathBuf},
    process::{Command, Stdio},
};

pub(crate) const FLAG: &str = "--detached-game-worker";
const READY: &str = "STARTED";
const REQUEST_LIMIT: u64 = 128 * 1024;

pub(crate) fn reserve_game(app_data: &Path) -> Result<File, &'static str> {
    let lock = OpenOptions::new()
        .create(true)
        .truncate(false)
        .read(true)
        .write(true)
        .open(app_data.join("game.lock"))
        .map_err(|_| "No se pudo reservar la ejecución de Minecraft.")?;
    lock.try_lock()
        .map_err(|_| "Minecraft ya se está preparando o ejecutando.")?;
    Ok(lock)
}

pub(crate) fn start(app_data: &Path) -> Result<(), String> {
    let exe = std::env::current_exe().map_err(|_| "No se encontró el ejecutable del launcher.")?;
    start_worker(&exe, &[FLAG], app_data)
}

fn start_worker(exe: &Path, flags: &[&str], app_data: &Path) -> Result<(), String> {
    const FAILED: &str = "No se pudo iniciar el supervisor de Minecraft.";
    let mut command = Command::new(exe);
    command
        .args(flags)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        command.creation_flags(CREATE_NO_WINDOW);
    }
    let mut child = command.spawn().map_err(|_| FAILED)?;
    let result = (|| {
        let input = child.stdin.take().ok_or(FAILED)?;
        serde_json::to_writer(input, app_data).map_err(|_| FAILED)?;
        let output = child.stdout.take().ok_or(FAILED)?;
        let mut reply = String::new();
        BufReader::new(output)
            .take(2048)
            .read_line(&mut reply)
            .map_err(|_| FAILED)?;
        match reply.trim_end() {
            READY => Ok(()),
            "" => Err(FAILED.to_owned()),
            error => Err(error.to_owned()),
        }
    })();
    // Reap while the launcher lives, without keeping it alive or owning game files.
    std::thread::spawn(move || {
        let _ = child.wait();
    });
    result
}

pub(crate) fn worker(
    input: impl Read,
    mut output: impl Write,
    launch: impl FnOnce(PathBuf, &mut dyn FnMut()) -> Result<(), &'static str>,
) {
    let mut started = false;
    let result = (|| {
        let path: PathBuf = serde_json::from_reader(input.take(REQUEST_LIMIT))
            .map_err(|_| "Solicitud de lanzamiento inválida.")?;
        if !path.is_absolute() || !path.is_dir() {
            return Err("Directorio de datos inválido.");
        }
        launch(path, &mut || {
            started = true;
            let _ = writeln!(output, "{READY}").and_then(|_| output.flush());
        })
    })();
    if !started {
        let error = result.err().unwrap_or("Java no se inició.");
        let _ = writeln!(output, "{error}").and_then(|_| output.flush());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn worker_only_acknowledges_an_actual_start_and_keeps_exclusive_game_ownership() {
        let root = tempfile::tempdir().unwrap();
        let request = serde_json::to_vec(root.path()).unwrap();
        let mut reply = Vec::new();
        worker(request.as_slice(), &mut reply, |root, started| {
            let lock = reserve_game(&root)?;
            assert!(reserve_game(&root).is_err());
            started();
            drop(lock);
            Err("A failure after start must not become a second reply.")
        });
        assert_eq!(String::from_utf8(reply).unwrap().trim(), READY);
        assert!(reserve_game(root.path()).is_ok());

        let mut reply = Vec::new();
        worker(request.as_slice(), &mut reply, |_, _| Err("Spawn failed."));
        assert_eq!(String::from_utf8(reply).unwrap().trim(), "Spawn failed.");
    }
}
