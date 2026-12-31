//! FFmpeg as an external program (the one beside the converter, else `FFMPEG`, else `ffmpeg` from
//! `PATH`; docs/03): it decodes the VTex textures ([`crate::embedded`]) and encodes the sound
//! ([`crate::sound`]) and the cutscenes ([`crate::video`]), their masters and the game's files of
//! them, so no codec code enters the converter.

use std::collections::HashMap;
use std::io::{Read, Write};
use std::process::{Child, ChildStderr, ChildStdin, ChildStdout, Command, Output, Stdio};
use std::sync::{LazyLock, Mutex};

use anyhow::{Context, Result, anyhow, bail};

/// Active FFmpeg child processes tracked so the stdin-EOF watchdog can terminate every running
/// child before exiting when the parent game aborts conversion (#7050).
#[derive(Default)]
struct Registry {
    /// Set once parent abort begins; refuses further spawns.
    aborting: bool,
    /// Monotonic handle id for active children.
    next_id: u64,
    /// Currently running FFmpeg child handles.
    children: HashMap<u64, Child>,
}

impl Registry {
    /// Registers a freshly spawned child; kills it immediately and returns an error if aborting.
    fn register(&mut self, mut child: Child) -> Result<u64> {
        if self.aborting {
            let _ = child.kill();
            let _ = child.wait();
            bail!("FFmpeg aborted by parent");
        }
        let id = self.next_id;
        self.next_id += 1;
        self.children.insert(id, child);
        Ok(id)
    }

    /// Removes the child `id` once its pipes reach EOF so the caller can wait on its exit status.
    fn take(&mut self, id: u64) -> Option<Child> {
        self.children.remove(&id)
    }

    /// Marks the registry aborting and drains all tracked children to be terminated.
    fn drain_for_abort(&mut self) -> Vec<Child> {
        self.aborting = true;
        self.children.drain().map(|(_, child)| child).collect()
    }
}

/// Process-wide registry of active FFmpeg child handles.
static REGISTRY: LazyLock<Mutex<Registry>> = LazyLock::new(Mutex::default);

/// Terminates and reaps every child registered in `registry`, preventing further registrations.
fn abort_registry(registry: &Mutex<Registry>) {
    let children = registry
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .drain_for_abort();
    for mut child in children {
        let _ = child.kill();
        let _ = child.wait();
    }
}

/// Starts a background thread reading stdin to EOF; on EOF (parent exit, crash, or cancel) kills
/// all active FFmpeg children and exits the converter process cleanly (#7050).
pub fn watch_stdin_eof() {
    let _ = std::thread::Builder::new()
        .name("stdin-watchdog".into())
        .spawn(|| {
            let mut stdin = std::io::stdin();
            let mut buf = [0_u8; 64];
            loop {
                match stdin.read(&mut buf) {
                    Ok(0) | Err(_) => break,
                    Ok(_) => {}
                }
            }
            abort_registry(&REGISTRY);
            std::process::exit(130);
        });
}

/// RAII guard that terminates and removes a tracked child if its caller unwinds before waiting.
struct Registered<'a> {
    registry: &'a Mutex<Registry>,
    id: u64,
}

impl<'a> Registered<'a> {
    fn take(self) -> Option<Child> {
        let id = self.id;
        let registry = self.registry;
        std::mem::forget(self);
        registry
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .take(id)
    }
}

impl Drop for Registered<'_> {
    fn drop(&mut self) {
        if let Some(mut child) = self
            .registry
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .take(self.id)
        {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}

/// Spawns `cmd`, tracks it in `registry`, optionally feeds `input` to stdin, drains stdout/stderr
/// without holding the registry lock, and waits for its exit status.
fn run_tracked(
    registry: &Mutex<Registry>,
    mut cmd: Command,
    input: Option<&[u8]>,
    program: &str,
    what: &str,
) -> Result<Output> {
    cmd.stdin(if input.is_some() {
        Stdio::piped()
    } else {
        Stdio::null()
    })
    .stdout(Stdio::piped())
    .stderr(Stdio::piped());
    let mut child = cmd
        .spawn()
        .with_context(|| format!("cannot run `{program}` for {what} (set FFMPEG)"))?;
    let stdin: Option<ChildStdin> = child.stdin.take();
    let stdout: Option<ChildStdout> = child.stdout.take();
    let stderr: Option<ChildStderr> = child.stderr.take();
    let id = registry
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .register(child)?;
    let guard = Registered { registry, id };

    // Drain stdout and stderr concurrently with any stdin write so pipe buffers never deadlock
    // and the registry lock stays free for the stdin-EOF watchdog.
    let (stdout_res, stderr_res, written) = std::thread::scope(|scope| {
        let writer = input.map(|bytes| {
            scope.spawn(move || -> Result<()> {
                let mut stdin = stdin.context("FFmpeg's stdin")?;
                stdin.write_all(bytes).context("feeding FFmpeg")
            })
        });
        let err_reader = scope.spawn(move || -> std::io::Result<Vec<u8>> {
            let mut buf = Vec::new();
            if let Some(mut stderr) = stderr {
                stderr.read_to_end(&mut buf)?;
            }
            Ok(buf)
        });
        let mut out_buf = Vec::new();
        let out_res = match stdout {
            Some(mut stdout) => stdout.read_to_end(&mut out_buf).map(|_| out_buf),
            None => Ok(out_buf),
        };
        let err_res = err_reader.join();
        let write_res = writer.map(std::thread::ScopedJoinHandle::join);
        (out_res, err_res, write_res)
    });

    let Some(mut child) = guard.take() else {
        bail!("FFmpeg aborted on {what}");
    };
    let status = child.wait().context("waiting for FFmpeg")?;
    let stdout = stdout_res.context("reading FFmpeg stdout")?;
    let stderr = match stderr_res {
        Ok(res) => res.context("reading FFmpeg stderr")?,
        Err(_) => bail!("reading FFmpeg stderr: the reader thread panicked"),
    };
    let output = Output {
        status,
        stdout,
        stderr,
    };
    if !output.status.success() {
        return Err(failure(what, &output));
    }
    if let Some(written) = written {
        match written {
            Ok(result) => result?,
            Err(_) => bail!("feeding FFmpeg: the writer thread panicked"),
        }
    }
    Ok(output)
}

/// The program to run: the FFmpeg beside the converter, as a release carries it (#1497), else
/// `FFMPEG`, else `ffmpeg` from `PATH`.
fn program() -> String {
    let beside = std::env::current_exe().ok().and_then(|exe| {
        let path = exe.with_file_name(format!("ffmpeg{}", std::env::consts::EXE_SUFFIX));
        path.is_file().then(|| path.to_string_lossy().into_owned())
    });
    beside.unwrap_or_else(|| std::env::var("FFMPEG").unwrap_or_else(|_| "ffmpeg".to_owned()))
}

/// FFmpeg's command, without a console window of its own on Windows: run from a converter that
/// has no console, as the packaged game starts it, it would otherwise open one each time (#1495).
#[cfg(windows)]
fn command(program: &str) -> Command {
    use std::os::windows::process::CommandExt;
    /// `CREATE_NO_WINDOW` of `CreateProcess`.
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    let mut command = Command::new(program);
    command.creation_flags(CREATE_NO_WINDOW);
    command
}

#[cfg(not(windows))]
fn command(program: &str) -> Command {
    Command::new(program)
}

/// Runs FFmpeg with `args` (after `-v error`), `input` on its stdin, and returns its stdout.
/// `what` names the input in errors.
pub fn pipe(args: &[&str], input: &[u8], what: &str) -> Result<Vec<u8>> {
    let program = program();
    let mut cmd = command(&program);
    cmd.args(["-v", "error"]).args(args);
    let output = run_tracked(&REGISTRY, cmd, Some(input), &program, what)?;
    Ok(output.stdout)
}

/// Runs FFmpeg with `args` (after `-v error`), which name its input and output files.
pub fn run(args: &[&std::ffi::OsStr], what: &str) -> Result<()> {
    let program = program();
    let mut cmd = command(&program);
    cmd.args(["-v", "error"]).args(args);
    run_tracked(&REGISTRY, cmd, None, &program, what)?;
    Ok(())
}

/// The error of an FFmpeg run that did not succeed: its exit status, which alone tells a crash
/// or a process that could not start (an NTSTATUS such as `0xc0000142` on Windows), and its
/// message.
fn failure(what: &str, output: &Output) -> anyhow::Error {
    let status = output.status;
    match String::from_utf8_lossy(&output.stderr).trim() {
        "" => anyhow!("FFmpeg failed on {what} ({status}) without a message"),
        message => anyhow!("FFmpeg failed on {what} ({status}): {message}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(windows)]
    fn sleeper_command() -> Command {
        let mut cmd = command("ping");
        cmd.args(["-n", "30", "127.0.0.1"]);
        cmd
    }

    #[cfg(not(windows))]
    fn sleeper_command() -> Command {
        let mut cmd = command("sleep");
        cmd.arg("30");
        cmd
    }

    #[cfg(windows)]
    fn echo_command() -> Command {
        let mut cmd = command("cmd");
        cmd.args(["/C", "echo ok"]);
        cmd
    }

    #[cfg(not(windows))]
    fn echo_command() -> Command {
        let mut cmd = command("echo");
        cmd.arg("ok");
        cmd
    }

    #[test]
    fn registry_kills_active_children_and_blocks_new_spawns_on_abort() {
        let registry = Mutex::new(Registry::default());
        let child = sleeper_command()
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .unwrap();
        let id = registry.lock().unwrap().register(child).unwrap();
        assert_eq!(registry.lock().unwrap().children.len(), 1);
        abort_registry(&registry);
        assert!(registry.lock().unwrap().children.is_empty());
        assert!(registry.lock().unwrap().take(id).is_none());

        // Subsequent registrations after abort are immediately terminated and rejected.
        let second = sleeper_command()
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .unwrap();
        assert!(registry.lock().unwrap().register(second).is_err());
        assert!(registry.lock().unwrap().children.is_empty());
    }

    #[test]
    fn run_tracked_collects_output_and_unregisters_child() {
        let registry = Mutex::new(Registry::default());
        let output = run_tracked(&registry, echo_command(), None, "echo", "test").unwrap();
        assert!(
            String::from_utf8_lossy(&output.stdout).contains("ok"),
            "stdout was {:?}",
            String::from_utf8_lossy(&output.stdout)
        );
        assert!(registry.lock().unwrap().children.is_empty());
    }

    #[test]
    #[ignore = "needs FFmpeg"]
    fn a_failure_names_the_input_the_exit_status_and_the_message() {
        let args = ["-f", "bink", "-i", "pipe:0", "-f", "rawvideo", "pipe:1"];
        let err = pipe(&args, b"not a Bink file", "a test input")
            .unwrap_err()
            .to_string();
        let (status, message) = err
            .strip_prefix("FFmpeg failed on a test input (exit ")
            .and_then(|rest| rest.split_once("): "))
            .unwrap_or_else(|| panic!("{err}"));
        assert!(!status.is_empty() && !message.is_empty(), "{err}");
    }
}
