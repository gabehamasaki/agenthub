use std::{
    io::Read,
    path::Path,
    process::{Child, ExitStatus, Stdio},
    thread,
    time::{Duration, Instant},
};

use super::process::windowless;
use crate::application::ports::{GodotOutput, GodotRun, GodotRunner};

/// Runs `godot --version`, which is how the app knows the path is a working Godot.
pub fn godot_version(executable: &Path) -> Result<String, String> {
    let output = windowless(executable)
        .arg("--version")
        .output()
        .map_err(|error| error.to_string())?;
    if !output.status.success() {
        return Err(format!("`--version` exited with {}", output.status));
    }
    let version = String::from_utf8_lossy(&output.stdout).trim().to_owned();
    if version.is_empty() {
        return Err("`--version` printed nothing".into());
    }
    Ok(version)
}

/// Godot prints to both streams and a full pipe would block it, so each is read on its own thread.
pub struct GodotProcess;

impl GodotRunner for GodotProcess {
    fn run(&self, run: &GodotRun) -> Result<GodotOutput, String> {
        let started = Instant::now();
        let mut child = windowless(&run.executable)
            .args(["--headless", "--path"])
            .arg(&run.project_directory)
            .arg(&run.scene)
            .args(["--quit-after", &run.frames.to_string()])
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|error| format!("could not start Godot: {error}"))?;
        let readers = [
            read_in_background(child.stdout.take()),
            read_in_background(child.stderr.take()),
        ];

        let (status, timed_out) = wait_or_kill(&mut child, run.timeout)?;
        let log = readers
            .into_iter()
            .map(|reader| reader.join().unwrap_or_default())
            .collect::<Vec<_>>()
            .join("\n");
        Ok(GodotOutput {
            exit_code: status.and_then(|status| status.code()),
            timed_out,
            took: started.elapsed(),
            log,
        })
    }
}

fn read_in_background(pipe: Option<impl Read + Send + 'static>) -> thread::JoinHandle<String> {
    thread::spawn(move || {
        let mut bytes = Vec::new();
        if let Some(mut pipe) = pipe {
            let _ = pipe.read_to_end(&mut bytes);
        }
        String::from_utf8_lossy(&bytes).into_owned()
    })
}

fn wait_or_kill(
    child: &mut Child,
    timeout: Duration,
) -> Result<(Option<ExitStatus>, bool), String> {
    let deadline = Instant::now() + timeout;
    loop {
        if let Some(status) = child.try_wait().map_err(|error| error.to_string())? {
            return Ok((Some(status), false));
        }
        if Instant::now() >= deadline {
            let _ = child.kill();
            let _ = child.wait();
            return Ok((None, true));
        }
        thread::sleep(Duration::from_millis(50));
    }
}
