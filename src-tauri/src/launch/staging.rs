use std::{
    fs::{self, File, OpenOptions},
    io,
    path::Path,
};

const SESSION_PREFIX: &str = "mcsquad-session-";
pub(super) const ARGS_PREFIX: &str = "java-args-";
const LEASE: &str = "lease";

pub struct LaunchStaging {
    lease: File,
    dir: tempfile::TempDir,
}

impl LaunchStaging {
    pub fn new(root: &Path) -> io::Result<Self> {
        let dir = tempfile::Builder::new()
            .prefix(SESSION_PREFIX)
            .tempdir_in(root)?;
        let lease = options().create_new(true).open(dir.path().join(LEASE))?;
        lease.try_lock()?;
        Ok(Self { lease, dir })
    }

    pub(super) fn path(&self) -> &Path {
        self.dir.path()
    }

    // Java inherits this empty file, not the session arguments. It keeps the lease
    // alive across a supervisor crash; stdin still reads as EOF.
    pub(super) fn child_input(&self) -> io::Result<File> {
        self.lease.try_clone()
    }
}

fn options() -> OpenOptions {
    let mut options = OpenOptions::new();
    options.read(true).write(true);
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        // Windows byte-range locks do not survive the supervisor, but the inherited
        // handle keeps its exclusive share mode until the child closes it.
        options.share_mode(0);
    }
    options
}

/// Recover only launcher-owned argument directories. The caller serializes against
/// creation with the profile's game lock.
pub fn recover_launch_staging(root: &Path) -> io::Result<usize> {
    let mut recovered = 0;
    for entry in fs::read_dir(root)? {
        let entry = entry?;
        if !entry
            .file_name()
            .to_string_lossy()
            .starts_with(SESSION_PREFIX)
            || !plain(&entry.metadata()?, true)
        {
            continue;
        }
        let dir = entry.path();
        let mut arguments = Vec::new();
        let mut has_lease = false;
        let mut known = true;
        for file in fs::read_dir(&dir)? {
            let file = file?;
            let name = file.file_name();
            if !plain(&file.metadata()?, false) {
                known = false;
                break;
            }
            if name == LEASE {
                has_lease = true;
            } else if name.to_string_lossy().starts_with(ARGS_PREFIX) {
                arguments.push(file.path());
            } else {
                known = false;
                break;
            }
        }
        if !known || !has_lease {
            continue;
        }
        let lease_path = dir.join(LEASE);
        let Ok(lease) = options().open(&lease_path) else {
            continue;
        };
        if lease.try_lock().is_err() {
            continue;
        }
        for path in arguments {
            fs::remove_file(path)?;
        }
        drop(lease);
        fs::remove_file(lease_path)?;
        fs::remove_dir(dir)?;
        recovered += 1;
    }
    Ok(recovered)
}

fn plain(metadata: &fs::Metadata, directory: bool) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        if metadata.file_attributes() & 0x400 != 0 {
            return false;
        }
    }
    if directory {
        metadata.is_dir()
    } else {
        metadata.is_file()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        process::{Command, Stdio},
        thread,
        time::{Duration, Instant},
    };

    #[test]
    fn recovers_only_unlocked_managed_sessions() {
        let root = tempfile::tempdir().unwrap();
        let active = LaunchStaging::new(root.path()).unwrap();
        let live_args = active.path().join("java-args-live");
        fs::write(&live_args, b"synthetic-live").unwrap();
        let orphan = LaunchStaging::new(root.path()).unwrap();
        let orphan_dir = orphan.dir.keep();
        drop(orphan.lease);
        fs::write(orphan_dir.join("java-args-orphan"), b"synthetic-orphan").unwrap();
        let unknown = root.path().join("mcsquad-session-unrecognized");
        fs::create_dir(&unknown).unwrap();
        fs::write(unknown.join(LEASE), b"").unwrap();
        fs::write(unknown.join("untouched.txt"), b"keep").unwrap();

        assert_eq!(recover_launch_staging(root.path()).unwrap(), 1);
        assert!(!orphan_dir.exists());
        assert_eq!(fs::read(live_args).unwrap(), b"synthetic-live");
        assert_eq!(fs::read(unknown.join("untouched.txt")).unwrap(), b"keep");
    }

    #[test]
    #[ignore = "requires MCSQUAD_TEST_JAVA pointing to a local Java 21 executable"]
    fn recovers_a_crashed_supervisor_without_deleting_a_live_java_session() {
        use super::super::{GameArguments, JavaInvocation};
        const ROOT: &str = "MCSQUAD_TEST_CRASHED_SUPERVISOR_ROOT";
        let java = std::env::var_os("MCSQUAD_TEST_JAVA").expect("set the Java 21 executable");
        let runtime = crate::java::JavaRuntime::probe(Path::new(&java))
            .expect("launcher must recognize the installed Java runtime");
        assert_eq!(runtime.major, 21);
        if let Some(root) = std::env::var_os(ROOT) {
            let root = Path::new(&root);
            let staging = LaunchStaging::new(root).unwrap();
            let args = GameArguments(vec!["synthetic-lease-token".into()]);
            JavaInvocation::new(
                Path::new(&java),
                root,
                staging.path(),
                &["Probe.java".into()],
                &args,
            )
            .unwrap()
            .wait_with_started(staging.child_input().unwrap(), false, |_| {})
            .unwrap();
            return;
        }
        let root = tempfile::tempdir().unwrap();
        fs::write(
            root.path().join("Probe.java"),
            r#"
import java.nio.file.*;
class Probe {
    public static void main(String[] args) throws Exception {
        if (args.length != 1 || !"synthetic-lease-token".equals(args[0])) System.exit(4);
        Files.writeString(Path.of("java-active"), "ok");
        for (int i = 0; i < 200 && !Files.exists(Path.of("release")); i++) Thread.sleep(100);
        Files.writeString(Path.of("java-finished"), "ok");
    }
}
"#,
        )
        .unwrap();
        let mut supervisor = Command::new(std::env::current_exe().unwrap())
            .args(["--ignored", "--exact", "launch::staging::tests::recovers_a_crashed_supervisor_without_deleting_a_live_java_session"])
            .env(ROOT, root.path())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .unwrap();
        let wait_until = |predicate: &mut dyn FnMut() -> bool| {
            let end = Instant::now() + Duration::from_secs(15);
            while !predicate() {
                assert!(
                    Instant::now() < end,
                    "timed out waiting for Java or recovery"
                );
                thread::sleep(Duration::from_millis(50));
            }
        };
        wait_until(&mut || root.path().join("java-active").is_file());
        supervisor.kill().unwrap();
        assert!(!supervisor.wait().unwrap().success());
        assert_eq!(recover_launch_staging(root.path()).unwrap(), 0);
        assert!(!root.path().join("java-finished").exists());
        let session = fs::read_dir(root.path())
            .unwrap()
            .filter_map(Result::ok)
            .find(|entry| {
                entry
                    .file_name()
                    .to_string_lossy()
                    .starts_with(SESSION_PREFIX)
            })
            .unwrap();
        let args = fs::read_dir(session.path())
            .unwrap()
            .filter_map(Result::ok)
            .find(|entry| entry.file_name().to_string_lossy().starts_with(ARGS_PREFIX))
            .unwrap();
        assert!(args.path().is_file());
        println!("Supervisor terminated; recovery preserved the arguments while Java was active.");
        fs::write(root.path().join("release"), b"go").unwrap();
        wait_until(&mut || recover_launch_staging(root.path()).unwrap() == 1);
        assert!(root.path().join("java-finished").is_file());
        assert!(!session.path().exists());
        println!("Java exited; recovery removed the orphaned session directory.");
    }
}
