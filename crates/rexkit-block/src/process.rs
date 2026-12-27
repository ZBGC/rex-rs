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
    let program = env::current_exe()?;
    #[cfg(windows)]
    if let Some(id) = windows::start(&program, args) {
        return Ok(id);
    }
    let mut command = Command::new(program);
    command
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    // When this process exits, Rex stops the rest of its process group.
    #[cfg(unix)]
    std::os::unix::process::CommandExt::process_group(&mut command, 0);
    Ok(command.spawn()?.id())
}

/// When a block's program exits, Rex on Windows stops every process that it started, even one that
/// asks to leave its job. So this asks Windows' management service to start the process instead.
#[cfg(windows)]
mod windows {
    use std::{
        env,
        os::windows::process::CommandExt,
        path::Path,
        process::{Command, Stdio},
    };

    const CREATE_NO_WINDOW: u32 = 0x0800_0000;

    /// The service would use its own environment and directory, so this passes on ours.
    const SCRIPT: &str = r#"
$line = $env:REXKIT_COMMAND
Remove-Item Env:REXKIT_COMMAND
$vars = [string[]](Get-ChildItem Env: | ForEach-Object { "$($_.Name)=$($_.Value)" })
$start = New-CimInstance -ClientOnly Win32_ProcessStartup -Property @{ ShowWindow = [uint16]0; EnvironmentVariables = $vars }
$made = Invoke-CimMethod Win32_Process Create @{ CommandLine = $line; CurrentDirectory = (Get-Location).Path; ProcessStartupInformation = $start }
if ($made.ReturnValue -ne 0) { exit 1 }
$made.ProcessId
"#;

    pub(super) fn start(program: &Path, args: &[&str]) -> Option<u32> {
        let mut line = quote(program.to_str()?);
        for arg in args {
            line.push(' ');
            line += &quote(arg);
        }
        let root = env::var_os("SystemRoot")?;
        let shell = Path::new(&root).join(r"System32\WindowsPowerShell\v1.0\powershell.exe");
        let output = Command::new(shell)
            .args(["-NoProfile", "-NonInteractive", "-Command", SCRIPT])
            .env("REXKIT_COMMAND", line)
            .stdin(Stdio::null())
            .creation_flags(CREATE_NO_WINDOW)
            .output()
            .ok()?;
        if !output.status.success() {
            return None;
        }
        String::from_utf8_lossy(&output.stdout).trim().parse().ok()
    }

    /// Quotes an argument the way that Windows programs read their command line.
    fn quote(arg: &str) -> String {
        let mut quoted = "\"".to_owned();
        let mut slashes = 0;
        for c in arg.chars() {
            if c == '"' {
                // Backslashes count as escapes only before a quote.
                quoted.push_str(&"\\".repeat(slashes + 1));
            }
            slashes = if c == '\\' { slashes + 1 } else { 0 };
            quoted.push(c);
        }
        quoted.push_str(&"\\".repeat(slashes));
        quoted.push('"');
        quoted
    }

    #[cfg(test)]
    mod tests {
        use super::quote;

        #[test]
        fn quotes_like_windows() {
            assert_eq!(quote(r"C:\a b"), r#""C:\a b""#);
            assert_eq!(quote(r"C:\a\"), r#""C:\a\\""#);
            assert_eq!(quote(r#"a\"b"#), r#""a\\\"b""#);
        }
    }
}
