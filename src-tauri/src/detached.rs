use mcsquad_launcher::{
    preparation_cancel::LaunchCancellation,
    prepare::{LaunchPhase, LaunchProgress},
};
use std::{
    fs::{File, OpenOptions},
    io::{self, BufRead, BufReader, Read, Write},
    path::{Path, PathBuf},
    process::{ChildStdin, Command, Stdio},
    sync::{Arc, Mutex},
};

pub(crate) const FLAG: &str = "--detached-game-worker";
const REQUEST_LIMIT: u64 = 128 * 1024;
const FAILED: &str = "No se pudo iniciar el supervisor de Minecraft.";
pub(crate) const CANCELLED: &str = "Se canceló la preparación de Minecraft.";

#[derive(Default)]
pub(crate) struct LaunchAttempt {
    id: u32,
    pub control: LaunchCancellation,
    input: Mutex<Option<ChildStdin>>,
}

impl LaunchAttempt {
    pub fn cancel(&self) -> bool {
        let mut input = self.input.lock().expect("launch pipe state");
        let accepted = self.control.cancel();
        if accepted && let Some(mut input) = input.take() {
            let _ = input.write_all(&[1]);
        }
        accepted
    }

    fn connect(&self, mut pipe: ChildStdin) {
        let mut input = self.input.lock().expect("launch pipe state");
        if self.control.is_cancelled() {
            let _ = pipe.write_all(&[1]);
        } else {
            *input = Some(pipe);
        }
    }
}

#[derive(Default)]
pub(crate) struct ActiveLaunch(Arc<Mutex<Option<Arc<LaunchAttempt>>>>);

pub(crate) struct ActiveAttempt {
    active: Arc<Mutex<Option<Arc<LaunchAttempt>>>>,
    pub attempt: Arc<LaunchAttempt>,
}

impl ActiveLaunch {
    pub fn start(&self, id: u32) -> ActiveAttempt {
        let attempt = Arc::new(LaunchAttempt {
            id,
            ..LaunchAttempt::default()
        });
        *self.0.lock().expect("launch state") = Some(attempt.clone());
        ActiveAttempt {
            active: self.0.clone(),
            attempt,
        }
    }

    pub fn cancel(&self, id: u32) -> bool {
        self.0
            .lock()
            .expect("launch state")
            .as_ref()
            .is_some_and(|attempt| attempt.id == id && attempt.cancel())
    }
}

impl Drop for ActiveAttempt {
    fn drop(&mut self) {
        *self.active.lock().expect("launch state") = None;
    }
}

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

pub(crate) fn start(
    app_data: &Path,
    attempt: &LaunchAttempt,
    progress: impl FnMut(LaunchProgress),
) -> Result<(), String> {
    let exe = std::env::current_exe().map_err(|_| "No se encontró el ejecutable del launcher.")?;
    start_worker(&exe, &[FLAG], app_data, attempt, progress)
}

fn start_worker(
    exe: &Path,
    flags: &[&str],
    app_data: &Path,
    attempt: &LaunchAttempt,
    mut progress: impl FnMut(LaunchProgress),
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
        let mut input = child.stdin.take().ok_or(FAILED)?;
        serde_json::to_writer(&mut input, app_data).map_err(|_| FAILED)?;
        writeln!(input).map_err(|_| FAILED)?;
        attempt.connect(input);
        let output = child.stdout.take().ok_or(FAILED)?;
        read_notices(BufReader::new(output), |update| {
            if update.phase == LaunchPhase::Starting {
                attempt.control.begin_start();
            }
            progress(update);
        })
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
    input: impl Read + Send + 'static,
    mut output: impl Write,
    launch: impl FnOnce(
        PathBuf,
        &LaunchCancellation,
        &mut dyn FnMut(LaunchProgress),
    ) -> Result<(), &'static str>,
) {
    let mut started = false;
    let result = (|| {
        let mut input = BufReader::new(input);
        let mut line = String::new();
        const INVALID: &str = "Solicitud de lanzamiento inválida.";
        input
            .by_ref()
            .take(REQUEST_LIMIT)
            .read_line(&mut line)
            .map_err(|_| INVALID)?;
        if !line.ends_with('\n') {
            return Err(INVALID);
        }
        let path: PathBuf = serde_json::from_str(&line).map_err(|_| INVALID)?;
        if !path.is_absolute() || !path.is_dir() {
            return Err("Directorio de datos inválido.");
        }
        let control = Arc::new(LaunchCancellation::default());
        let reader_control = control.clone();
        std::thread::spawn(move || {
            let mut signal = [0];
            if input.read_exact(&mut signal).is_err() || signal == [1] {
                reader_control.cancel();
            }
        });
        launch(path, &control, &mut |update| {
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
    fn a_late_cancel_cannot_cancel_a_new_launch_attempt() {
        let active = ActiveLaunch::default();
        drop(active.start(6));
        let next = active.start(7);
        assert!(!active.cancel(6));
        assert!(!next.attempt.control.is_cancelled());
        assert!(active.cancel(7));
        assert!(next.attempt.control.is_cancelled());
    }

    #[test]
    fn worker_only_acknowledges_an_actual_start_and_keeps_exclusive_game_ownership() {
        let root = tempfile::tempdir().unwrap();
        let mut request = serde_json::to_vec(root.path()).unwrap();
        request.extend([b'\n', 0]);
        let mut reply = Vec::new();
        worker(
            io::Cursor::new(request.clone()),
            &mut reply,
            |root, _, progress| {
                let lock = reserve_game(&root)?;
                assert!(reserve_game(&root).is_err());
                progress(LaunchPhase::Java.into());
                progress(LaunchPhase::Running.into());
                drop(lock);
                Err("A failure after start must not become a second reply.")
            },
        );
        let mut observed = Vec::new();
        assert!(read_notices(reply.as_slice(), |update| observed.push(update)).is_ok());
        assert_eq!(
            observed,
            [LaunchPhase::Java.into(), LaunchPhase::Running.into()]
        );
        assert_eq!(reply.iter().filter(|&&byte| byte == b'\n').count(), 2);
        assert!(reserve_game(root.path()).is_ok());

        let mut reply = Vec::new();
        worker(io::Cursor::new(request), &mut reply, |_, _, _| {
            Err("Spawn failed.")
        });
        assert_eq!(
            read_notices(reply.as_slice(), |_| {}),
            Err("Spawn failed.".into())
        );
        assert_eq!(read_notices(&[b'x'; 2049][..], |_| {}), Err(FAILED.into()));
    }
}
