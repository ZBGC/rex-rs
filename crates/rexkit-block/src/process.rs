//! Running other programs from a block.

use std::{
    env, io,
    path::PathBuf,
    process::{Command, Stdio},
    sync::{Mutex, PoisonError},
};

/// Whether Rex has to start background processes. On Windows it stops every process that a block's
/// program started once that program exits.
const REX_STARTS: bool = cfg!(windows);

/// Arguments of the processes for Rex to start after this event, or `None` if it can't.
static STARTS: Mutex<Option<Vec<Vec<String>>>> = Mutex::new(None);

/// Says that the block's Lua can start processes.
pub(crate) fn rex_can_start() {
    if REX_STARTS {
        let mut starts = STARTS.lock().unwrap_or_else(PoisonError::into_inner);
        starts.get_or_insert_with(Vec::new);
    }
}

/// Takes the processes for Rex to start.
pub(crate) fn take_starts() -> Vec<Vec<String>> {
    let mut starts = STARTS.lock().unwrap_or_else(PoisonError::into_inner);
    starts.as_mut().map(std::mem::take).unwrap_or_default()
}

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
/// In a block on Windows, Rex starts it right after the event, and this returns 0. If that fails,
/// [`RexBlock::on_call_failed`](crate::RexBlock::on_call_failed) gets the method `rexkit.start`.
///
/// [`Task`](crate::task::Task) does this too, and brings back the progress and the result.
///
/// Rex waits for the program that handles an event, and stops it after a few seconds. Do slow work
/// this way instead: have the background process write its result to a file, and read that in
/// [`RexBlock::on_tick`](crate::RexBlock::on_tick).
pub fn run_in_background(args: &[&str]) -> io::Result<u32> {
    if let Some(starts) = &mut *STARTS.lock().unwrap_or_else(PoisonError::into_inner) {
        starts.push(args.iter().map(ToString::to_string).collect());
        return Ok(0);
    }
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
        std::os::windows::process::CommandExt::creation_flags(
            &mut command,
            CREATE_NEW_PROCESS_GROUP | CREATE_NO_WINDOW,
        );
    }
    Ok(command.spawn()?.id())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rex_gets_each_process_to_start_once() {
        *STARTS.lock().unwrap() = Some(Vec::new());
        assert_eq!(run_in_background(&["refresh", "a b"]).unwrap(), 0);
        assert_eq!(take_starts(), [["refresh", "a b"]]);
        assert_eq!(take_starts().len(), 0);
        *STARTS.lock().unwrap() = None;
    }
}
