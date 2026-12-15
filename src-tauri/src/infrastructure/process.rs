use std::{ffi::OsStr, process::Command};

/// Windows opens a console window for each program that the app starts, since the app has none.
#[cfg(windows)]
pub(crate) fn windowless(program: impl AsRef<OsStr>) -> Command {
    use std::os::windows::process::CommandExt;

    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    let mut command = Command::new(program);
    command.creation_flags(CREATE_NO_WINDOW);
    command
}

#[cfg(not(windows))]
pub(crate) fn windowless(program: impl AsRef<OsStr>) -> Command {
    Command::new(program)
}
