use mcsquad_launcher::prepare::{LaunchPhase, LaunchProgress};
use std::{
    fs::{File, OpenOptions},
    io::{self, BufRead, BufReader, Read, Write},
    path::{Path, PathBuf},
    process::{Command, Stdio},
};

pub(crate) const FLAG: &str = "--detached-game-worker";
const REQUEST_LIMIT: u64 = 128 * 1024;
const FAILED: &str = "No se pudo iniciar el supervisor de Minecraft.";

#[derive(serde::Serialize, serde::Deserialize)]
enum Notice {
    Progress(LaunchProgress),
    Started,
    Failed(String),
}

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

pub(crate) fn start(app_data: &Path, progress: impl FnMut(LaunchProgress)) -> Result<(), String> {
    let exe = std::env::current_exe().map_err(|_| "No se encontró el ejecutable del launcher.")?;
    start_worker(&exe, &[FLAG], app_data, progress)
}

fn start_worker(
    exe: &Path,
    flags: &[&str],
    app_data: &Path,
    progress: impl FnMut(LaunchProgress),
) -> Result<(), String> {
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
        read_notices(BufReader::new(output), progress)
    })();
    // Reap while the launcher lives, without keeping it alive or owning game files.
    std::thread::spawn(move || {
        let _ = child.wait();
    });
    result
}

fn read_notices(
    mut input: impl BufRead,
    mut progress: impl FnMut(LaunchProgress),
) -> Result<(), String> {
    loop {
        let mut line = String::new();
        input
            .by_ref()
            .take(2048)
            .read_line(&mut line)
            .map_err(|_| FAILED)?;
        if !line.ends_with('\n') {
            return Err(FAILED.into());
        }
        match serde_json::from_str(&line).map_err(|_| FAILED)? {
            Notice::Progress(update) => progress(update),
            Notice::Started => {
                progress(LaunchPhase::Running.into());
                return Ok(());
            }
            Notice::Failed(error) => return Err(error),
        }
    }
}

fn write_notice(mut output: impl Write, notice: Notice) -> io::Result<()> {
    serde_json::to_writer(&mut output, &notice).map_err(io::Error::other)?;
    writeln!(output)?;
    output.flush()
}

pub(crate) fn worker(
    input: impl Read,
    mut output: impl Write,
    launch: impl FnOnce(PathBuf, &mut dyn FnMut(LaunchProgress)) -> Result<(), &'static str>,
) {
    let mut started = false;
    let result = (|| {
        let path: PathBuf = serde_json::from_reader(input.take(REQUEST_LIMIT))
            .map_err(|_| "Solicitud de lanzamiento inválida.")?;
        if !path.is_absolute() || !path.is_dir() {
            return Err("Directorio de datos inválido.");
        }
        launch(path, &mut |update| {
            if started {
                return;
            }
            let notice = if update.phase == LaunchPhase::Running {
                started = true;
                Notice::Started
            } else {
                Notice::Progress(update)
            };
            let _ = write_notice(&mut output, notice);
        })
    })();
    if !started {
        let error = result.err().unwrap_or("Java no se inició.");
        let _ = write_notice(output, Notice::Failed(error.into()));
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
        worker(request.as_slice(), &mut reply, |root, progress| {
            let lock = reserve_game(&root)?;
            assert!(reserve_game(&root).is_err());
            progress(LaunchPhase::Java.into());
            progress(LaunchPhase::Running.into());
            drop(lock);
            Err("A failure after start must not become a second reply.")
        });
        let mut observed = Vec::new();
        assert!(read_notices(reply.as_slice(), |update| observed.push(update)).is_ok());
        assert_eq!(
            observed,
            [LaunchPhase::Java.into(), LaunchPhase::Running.into()]
        );
        assert_eq!(reply.iter().filter(|&&byte| byte == b'\n').count(), 2);
        assert!(reserve_game(root.path()).is_ok());

        let mut reply = Vec::new();
        worker(request.as_slice(), &mut reply, |_, _| Err("Spawn failed."));
        assert_eq!(
            read_notices(reply.as_slice(), |_| {}),
            Err("Spawn failed.".into())
        );
        assert_eq!(read_notices(&[b'x'; 2049][..], |_| {}), Err(FAILED.into()));
    }
}
