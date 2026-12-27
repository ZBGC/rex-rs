//! Running other programs from a block.

use std::{
    env, io,
    path::PathBuf,
    process::{Command, Stdio},
};

/// Finds a program on `PATH`, or in the usual places for command-line tools. Rex may have been
/// opened from the Dock, without the shell's `PATH`.
pub fn find_program(name: &str) -> Option<PathBuf> {
    let path = env::var_os("PATH").unwrap_or_default();
    let home = home_dir().unwrap_or_default();
    let file = format!("{name}{}", env::consts::EXE_SUFFIX);
    env::split_paths(&path)
        .chain([
            home.join(".local/bin"),
            home.join(".cargo/bin"),
            "/opt/homebrew/bin".into(),
            "/usr/local/bin".into(),
        ])
        .map(|dir| dir.join(&file))
        .find(|file| file.is_file())
}

/// The user's home directory.
pub fn home_dir() -> Option<PathBuf> {
    let var = if cfg!(windows) { "USERPROFILE" } else { "HOME" };
    env::var_os(var).filter(|v| !v.is_empty()).map(Into::into)
}

/// Starts this program again with `args`, in the background, and returns its process ID.
///
/// [`Task`](crate::task::Task) does this too, and brings back the progress and the result.
///
/// Rex waits for the program that handles an event, and stops it after a few seconds. Do slow work
/// this way instead: have the background process write its result to a file, and read that in
/// [`RexBlock::on_tick`](crate::RexBlock::on_tick).
pub fn run_in_background(args: &[&str]) -> io::Result<u32> {
    let mut command = Command::new(env::current_exe()?);
    command
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    // When this process exits, Rex stops the rest of its process group.
    #[cfg(unix)]
    std::os::unix::process::CommandExt::process_group(&mut command, 0);
    #[cfg(windows)]
    {
        const CREATE_NEW_PROCESS_GROUP: u32 = 0x200;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        const CREATE_BREAKAWAY_FROM_JOB: u32 = 0x0100_0000;
        let flags = CREATE_NEW_PROCESS_GROUP | CREATE_NO_WINDOW;
        // Rex may stop everything in this process's job when it exits. Windows refuses to start a
        // process outside a job that doesn't allow it.
        std::os::windows::process::CommandExt::creation_flags(
            &mut command,
            flags | CREATE_BREAKAWAY_FROM_JOB,
        );
        if let Ok(child) = command.spawn() {
            return Ok(child.id());
        }
        std::os::windows::process::CommandExt::creation_flags(&mut command, flags);
    }
    Ok(command.spawn()?.id())
}
