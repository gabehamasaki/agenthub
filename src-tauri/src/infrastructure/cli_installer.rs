use std::{
    env, fs, io,
    path::{Path, PathBuf},
    process::{Output, Stdio},
};

use tokio::{io::AsyncWriteExt, process::Command, sync::Mutex};

use super::{
    process::windowless,
    voice::{Download, fetch, unpack},
};
use crate::domain::agent::Provider;

const CLAUDE_PACKAGE: &str = "@agentclientprotocol/claude-agent-acp@0.117.1";
const ANTIGRAVITY_SCRIPT: &str = "https://antigravity.google/cli/install.sh";
const ANTIGRAVITY_WINDOWS: &str = "irm https://antigravity.google/cli/install.ps1 | iex";

const NODE_FOLDER: &str = if cfg!(windows) {
    "node-v26.15.0-win-x64"
} else {
    "node-v26.15.0-linux-x64"
};
const NODE: Download = if cfg!(windows) {
    Download {
        url: "https://nodejs.org/dist/v26.15.0/node-v26.15.0-win-x64.zip",
        file: "node.zip",
        bytes: 41_178_511,
    }
} else {
    Download {
        url: "https://nodejs.org/dist/v26.15.0/node-v26.15.0-linux-x64.tar.gz",
        file: "node.tar.gz",
        bytes: 63_894_106,
    }
};

#[derive(Debug, thiserror::Error)]
#[error("the installation failed: {0}")]
pub struct InstallError(String);

impl From<io::Error> for InstallError {
    fn from(error: io::Error) -> Self {
        Self(error.to_string())
    }
}

/// Installs the CLIs for the current user, so it never asks for an administrator.
pub struct CliInstaller {
    folder: PathBuf,
    /// Two installations at once would write over each other.
    running: Mutex<()>,
}

impl CliInstaller {
    pub fn new(folder: PathBuf) -> Self {
        Self {
            folder,
            running: Mutex::new(()),
        }
    }

    /// Where the installed programs end up.
    pub fn program_folders(&self) -> Vec<PathBuf> {
        let antigravity = if cfg!(windows) {
            env::var_os("LOCALAPPDATA").map(|data| Path::new(&data).join("agy").join("bin"))
        } else {
            env::var_os("HOME").map(|home| Path::new(&home).join(".local/bin"))
        };
        [self.folder.join("bin")]
            .into_iter()
            .chain(antigravity)
            .collect()
    }

    pub async fn install(&self, provider: Provider) -> Result<(), InstallError> {
        let _running = self.running.lock().await;
        match provider {
            Provider::Claude => self.install_claude().await,
            Provider::Antigravity => install_antigravity().await,
        }
    }

    /// The adapter needs a recent Node, so it gets its own, away from the user's projects.
    async fn install_claude(&self) -> Result<(), InstallError> {
        let folder = self.folder.clone();
        blocking(move || {
            // What is left of an interrupted installation cannot be trusted.
            if folder.exists() {
                fs::remove_dir_all(&folder)?;
            }
            fs::create_dir_all(&folder)?;
            fetch(&NODE, &folder, |_| {}).map_err(|error| InstallError(error.to_string()))?;
            unpack(NODE.file, &folder).map_err(|error| InstallError(error.to_string()))
        })
        .await?;

        let node_folder = self.folder.join(NODE_FOLDER);
        let (programs, modules) = if cfg!(windows) {
            (node_folder.clone(), node_folder.join("node_modules"))
        } else {
            (
                node_folder.join("bin"),
                node_folder.join("lib/node_modules"),
            )
        };
        let path = env::var_os("PATH").unwrap_or_default();
        let path = env::join_paths(
            [programs.clone()]
                .into_iter()
                .chain(env::split_paths(&path)),
        )
        .map_err(|error| InstallError(error.to_string()))?;
        let mut npm = Command::from(windowless(programs.join("node")));
        npm.arg(modules.join("npm/bin/npm-cli.js"))
            .args(["install", "--no-fund", "--no-audit", "--prefix"])
            .arg(&self.folder)
            .arg(CLAUDE_PACKAGE)
            // The scripts of the packages look for `node` there.
            .env("PATH", path)
            .stdin(Stdio::null());
        check(&npm.output().await?)?;
        self.write_launcher()
    }

    /// Written last: the app takes the CLI as installed once this file exists.
    fn write_launcher(&self) -> Result<(), InstallError> {
        let folder = self.folder.join("bin");
        fs::create_dir_all(&folder)?;
        let script = "node_modules/@agentclientprotocol/claude-agent-acp/dist/index.js";
        #[cfg(windows)]
        fs::write(
            folder.join("claude-agent-acp.cmd"),
            format!("@\"%~dp0..\\{NODE_FOLDER}\\node.exe\" \"%~dp0..\\{script}\" %*\r\n"),
        )?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;

            let launcher = folder.join("claude-agent-acp");
            let text = format!(
                "#!/bin/sh\ntools=\"$(dirname \"$0\")/..\"\nexec \"$tools/{NODE_FOLDER}/bin/node\" \"$tools/{script}\" \"$@\"\n"
            );
            fs::write(&launcher, text)?;
            fs::set_permissions(&launcher, fs::Permissions::from_mode(0o755))?;
        }
        Ok(())
    }
}

/// Runs Google's own installer, which checks what it downloads.
async fn install_antigravity() -> Result<(), InstallError> {
    if cfg!(windows) {
        let output = Command::from(windowless("powershell"))
            .args([
                "-NoProfile",
                "-NonInteractive",
                "-Command",
                ANTIGRAVITY_WINDOWS,
            ])
            .stdin(Stdio::null())
            .output()
            .await?;
        return check(&output);
    }
    let script = blocking(|| {
        ureq::get(ANTIGRAVITY_SCRIPT)
            .call()
            .and_then(|mut response| response.body_mut().read_to_string())
            .map_err(|error| InstallError(error.to_string()))
    })
    .await?;
    let mut bash = Command::new("bash")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    let mut input = bash.stdin.take().expect("bash was given a stdin");
    input.write_all(script.as_bytes()).await?;
    drop(input);
    check(&bash.wait_with_output().await?)
}

async fn blocking<T: Send + 'static>(
    work: impl FnOnce() -> Result<T, InstallError> + Send + 'static,
) -> Result<T, InstallError> {
    tokio::task::spawn_blocking(work)
        .await
        .map_err(|error| InstallError(error.to_string()))?
}

fn check(output: &Output) -> Result<(), InstallError> {
    if output.status.success() {
        return Ok(());
    }
    let errors = String::from_utf8_lossy(&output.stderr);
    Err(InstallError(errors.trim().to_owned()))
}
