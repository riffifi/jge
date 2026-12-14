#[cfg(target_os = "linux")]
mod linux {
    use serde_json::{json, Value};
    use std::collections::VecDeque;
    use std::io::{self, Read, Write};
    use std::os::unix::process::CommandExt;
    use std::process::{Child, ChildStdin, Command, Stdio};
    use std::sync::{mpsc, Arc, Mutex, OnceLock};
    use std::thread;

    const CAP: usize = 32 * 1024;
    const MAX_INPUT: usize = 4096;
    type Log = Arc<Mutex<VecDeque<u8>>>;

    struct Session {
        child: Child,
        _scratch: tempfile::TempDir,
        input: mpsc::SyncSender<String>,
        output: Log,
    }

    fn keep_reading(mut stream: impl Read + Send + 'static, log: Log) {
        thread::spawn(move || {
            let mut chunk = [0; 2048];
            loop {
                match stream.read(&mut chunk) {
                    Ok(0) => break,
                    Ok(n) => {
                        let mut log = log.lock().unwrap();
                        let excess = (log.len() + n).saturating_sub(CAP);
                        log.drain(..excess);
                        log.extend(&chunk[..n]);
                    }
                    Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
                    Err(_) => break,
                }
            }
        });
    }

    fn keep_writing(mut stream: ChildStdin, input: mpsc::Receiver<String>) {
        thread::spawn(move || {
            for line in input {
                if stream.write_all(line.as_bytes()).and_then(|_| stream.write_all(b"\n")).is_err() {
                    break;
                }
            }
        });
    }

    impl Session {
        fn start(executable: &str) -> Result<Self, String> {
            let path = std::path::Path::new(executable);
            if !path.is_absolute() || !path.is_file() {
                return Err("The REPL requires a trusted absolute Ject executable.".into());
            }
            let scratch = tempfile::tempdir().map_err(|e| e.to_string())?;
            let parent = std::process::id();
            let mut command = Command::new(path);
            command.current_dir(scratch.path()).env_clear()
                .env("HOME", scratch.path())
                .env("JECT_HOME", scratch.path().join("packages"))
                .env("PATH", "/usr/bin:/bin")
                .env("TERM", "dumb")
                .env("LANG", "C.UTF-8")
                .process_group(0)
                .stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped());
            // Only async-signal-safe libc calls between fork and exec. Die if the
            // editor disappears before or after this child establishes the link.
            unsafe {
                command.pre_exec(move || {
                    if libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGKILL) < 0 {
                        return Err(io::Error::last_os_error());
                    }
                    if libc::getppid() as u32 != parent {
                        _ = libc::kill(libc::getpid(), libc::SIGKILL);
                    }
                    Ok(())
                });
            }
            let mut child = command.spawn().map_err(|e| e.to_string())?;
            let (send, receive) = mpsc::sync_channel(4);
            let log = Log::default();
            keep_reading(child.stdout.take().unwrap(), log.clone());
            keep_reading(child.stderr.take().unwrap(), log.clone());
            keep_writing(child.stdin.take().unwrap(), receive);
            Ok(Self { child, _scratch: scratch, input: send, output: log })
        }

        fn snapshot(&mut self) -> Value {
            let log = self.output.lock().unwrap();
            let bytes: Vec<u8> = log.iter().copied().collect();
            let running = matches!(self.child.try_wait(), Ok(None));
            json!({"ok": true, "running": running, "text": String::from_utf8_lossy(&bytes)})
        }

        fn submit(&mut self, input: &str) -> Result<(), String> {
            if input.len() > MAX_INPUT || input.contains('\0') {
                return Err("The REPL accepts up to 4 KiB of text per submission.".into());
            }
            if !matches!(self.child.try_wait(), Ok(None)) {
                return Err("This session has ended. Start a new REPL.".into());
            }
            self.input.try_send(input.into()).map_err(|_| "The REPL input queue is busy.".into())
        }
    }

    impl Drop for Session {
        fn drop(&mut self) {
            // Only signal a group while its leader is still our live child.
            if matches!(self.child.try_wait(), Ok(None)) {
                unsafe { _ = libc::kill(-(self.child.id() as i32), libc::SIGKILL) };
                let _ = self.child.wait();
            }
        }
    }

    pub(super) fn call(function: &str, value: &str) -> Result<Value, String> {
        static REPL: OnceLock<Mutex<Option<Session>>> = OnceLock::new();
        let mut active = REPL.get_or_init(|| Mutex::new(None)).lock().unwrap();
        match function {
            "repl_start" => {
                if let Some(session) = active.as_mut() {
                    if matches!(session.child.try_wait(), Ok(None)) {
                        return Ok(session.snapshot());
                    }
                }
                *active = Some(Session::start(value)?);
                Ok(active.as_mut().unwrap().snapshot())
            }
            "repl_submit" => {
                let session = active.as_mut().ok_or("Start a REPL first.")?;
                session.submit(value)?;
                Ok(session.snapshot())
            }
            "repl_read" => {
                let session = active.as_mut().ok_or("Start a REPL first.")?;
                Ok(session.snapshot())
            }
            "repl_stop" => {
                *active = None;
                Ok(json!({"ok": true, "running": false, "text": ""}))
            }
            _ => Err("Invalid REPL action.".into()),
        }
    }

    #[cfg(test)]
    #[test]
    #[ignore = "set JGE_TEST_JECT to a real Ject executable"]
    fn real_ject_repl_keeps_state_and_executes_multiline() {
        let path = std::env::var("JGE_TEST_JECT").unwrap();
        let mut session = Session::start(&path).unwrap();
        session.submit("let offset = 40").unwrap();
        session.submit("fn add(n)\n    return offset + n\nend").unwrap();
        session.submit("print add(2)").unwrap();
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(3);
        loop {
            let snapshot = session.snapshot();
            if snapshot["text"].as_str().unwrap().contains("42\n") {
                break;
            }
            assert!(std::time::Instant::now() < deadline, "{snapshot}");
            thread::sleep(std::time::Duration::from_millis(15));
        }
    }
}

pub(crate) fn call(function: &str, value: &str) -> Result<serde_json::Value, String> {
    #[cfg(target_os = "linux")]
    return linux::call(function, value);
    #[cfg(not(target_os = "linux"))]
    {
        let _ = (function, value);
        Err("The embedded Ject REPL currently supports Linux only.".into())
    }
}
