//! `rexkit __internal picture-proxy`: what the Perl launcher in `rexkit.lua` does for pictures, on
//! Windows. `kit.plugin` starts it in place of `rex __internal lua-plugin`, which it runs as its
//! child with pipes of its own, so that it can add the pictures to the screens.
//!
//! The child's calls to the server go through it too: Rex lets only the process that it started see
//! sessions without attaching to them, and Windows has no `exec` to become the child.

#![allow(clippy::redundant_pub_crate)] // `unreachable_pub` asks for `pub(crate)`.

use crate::{sandbox::whole_path, screen::Screen, Result};
use filedescriptor::FileDescriptor;
use std::{
    env,
    ffi::OsStr,
    fs::{self, File, OpenOptions},
    io::{self, BufRead, BufReader, Write},
    os::windows::{
        fs::OpenOptionsExt,
        io::{AsRawHandle, IntoRawHandle, RawHandle},
    },
    path::{Path, PathBuf},
    process::{Command, Stdio},
    time::{Duration, SystemTime, UNIX_EPOCH},
};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::windows::named_pipe::{ClientOptions, NamedPipeServer, ServerOptions},
    sync::oneshot,
    time,
};
use winsafe::{guard::CloseHandleGuard, HPIPE, SECURITY_ATTRIBUTES};

const FOLDER: &str = "rexkit-pictures-";
const PIPE_BUSY: i32 = 231;
/// How long to wait for the plugin's end.
const PATIENCE: Duration = Duration::from_secs(5);

pub(crate) fn run(words: &[&str]) -> Result<()> {
    match words {
        ["--check", "--rex", rex] => println!("picture-proxy 1\n{}", check(rex)?.display()),
        ["--rex", rex, "--root", root, "--file", file] => {
            let runtime = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()?;
            std::process::exit(runtime.block_on(proxy(rex, root, file))?)
        }
        _ => return Err("this is what kit.plugin runs on Windows".into()),
    }
    Ok(())
}

/// Whether this `rex` can run a plugin as the proxy needs it, and where it is: a plugin has another
/// PATH than the configuration.
fn check(rex: &str) -> Result<PathBuf> {
    let program = whole_path(rex.as_ref());
    let help = Command::new(&program)
        .args(["__internal", "lua-plugin", "--help"])
        .output()?;
    let text = String::from_utf8_lossy(&help.stdout);
    let flags = ["--root ", "--file ", "--endpoint "];
    let can = program.is_absolute()
        && help.status.success()
        && flags.iter().all(|flag| text.contains(flag));
    can.then_some(program)
        .ok_or_else(|| "this Rex runs plugins in another way".into())
}

/// A handle that is known only by its value, such as one that Rex passed on. These traits are safe
/// to implement, and Windows rejects a value that isn't a handle.
struct Inherited(usize);

impl AsRawHandle for Inherited {
    fn as_raw_handle(&self) -> RawHandle {
        self.0 as RawHandle
    }
}

impl IntoRawHandle for Inherited {
    fn into_raw_handle(self) -> RawHandle {
        self.0 as RawHandle
    }
}

/// A copy of the handle that children don't inherit. Without that, a pipe would never end.
fn private(handle: usize) -> Result<File> {
    Ok(FileDescriptor::dup(&Inherited(handle))?.as_file()?)
}

/// A folder for the pictures, and its lock, which stays open while the proxy runs. Rex may stop a
/// proxy before it can clean up: a folder whose lock can be removed was left behind.
fn folder(temp: &Path, name: &str) -> io::Result<(PathBuf, File)> {
    for entry in fs::read_dir(temp).into_iter().flatten().flatten() {
        if entry.file_name().to_string_lossy().starts_with(FOLDER)
            && fs::remove_file(entry.path().join("lock")).is_ok()
        {
            let _ = fs::remove_dir_all(entry.path());
        }
    }
    let path = temp.join(format!("{FOLDER}{name}"));
    fs::create_dir(&path)?;
    let lock = OpenOptions::new()
        .write(true)
        .create_new(true)
        .share_mode(0)
        .open(path.join("lock"))?;
    Ok((path, lock))
}

/// The named pipe in a server address such as `npipe:////./pipe/name`.
fn server_pipe(address: &str) -> Option<String> {
    let (_, name) = address.strip_prefix("npipe:")?.split_once("/./pipe/")?;
    Some(format!(r"\\.\pipe\{name}"))
}

/// All that the proxy needs, and that can fail. It comes before Rex's first message is read, so
/// that the plugin can still run without the proxy.
struct Ready {
    server: String,
    folder: PathBuf,
    lock: File,
    screens: NamedPipeServer,
    calls: NamedPipeServer,
    from_rex: File,
    to_rex: File,
    to_child: File,
    from_child: File,
    /// What the child inherits.
    child_ends: [CloseHandleGuard<HPIPE>; 2],
}

impl Ready {
    fn new(server: &OsStr, unique: &str, screens: &str, calls: &str) -> Result<Self> {
        let (read, write) = env::var("REX_PLUGIN_PIPES")
            .ok()
            .and_then(|value| {
                let (read, write) = value.split_once(',')?;
                Some((read.parse().ok()?, write.parse().ok()?))
            })
            .ok_or("Rex passed on no pipes")?;
        let listen = |name| ServerOptions::new().first_pipe_instance(true).create(name);
        let (folder, lock) = folder(&env::temp_dir(), unique)?;
        let mut inherit = SECURITY_ATTRIBUTES::default();
        inherit.set_bInheritHandle(true);
        let (child_reads, down) = HPIPE::CreatePipe(Some(&inherit), 0)?;
        let (up, child_writes) = HPIPE::CreatePipe(Some(&inherit), 0)?;
        let ready = Self {
            server: server
                .to_str()
                .and_then(server_pipe)
                .ok_or("REX_SERVER is no named pipe")?,
            folder,
            lock,
            screens: listen(screens)?,
            calls: listen(calls)?,
            from_rex: private(read)?,
            to_rex: private(write)?,
            to_child: private(down.ptr() as usize)?,
            from_child: private(up.ptr() as usize)?,
            child_ends: [child_reads, child_writes],
        };
        // Close Rex's own handles, so that the child doesn't get them.
        for handle in [read, write] {
            drop(FileDescriptor::new(Inherited(handle)));
        }
        Ok(ready)
    }
}

/// Passes one connection on to Rex. With a folder of pictures, it is one for the screen of a
/// block, and the pictures are added to what the block draws.
async fn relay(plugin: NamedPipeServer, real: String, pictures: Option<PathBuf>) -> io::Result<()> {
    let (mut from_plugin, mut to_plugin) = tokio::io::split(plugin);
    let mut part = vec![0; 16 * 1024];
    // Rex's pipe is only opened once the plugin has written. Others on this computer may connect to
    // ours to read, as Windows lets them, but they can't write, so they never get anything.
    let mut length = from_plugin.read(&mut part).await?;
    if length == 0 {
        return Ok(());
    }
    let mut tries = 0;
    let rex = loop {
        match ClientOptions::new().open(&real) {
            // Rex makes the next instance right after each connection, so this is soon over.
            Err(err) if err.raw_os_error() == Some(PIPE_BUSY) && tries < 100 => tries += 1,
            opened => break opened?,
        }
        time::sleep(Duration::from_millis(20)).await;
    };
    let (mut from_rex, mut to_rex) = tokio::io::split(rex);
    let up = async {
        let mut screen = pictures.map(Screen::new);
        while length > 0 {
            match &mut screen {
                Some(screen) => to_rex.write_all(&screen.push(&part[..length])).await?,
                None => to_rex.write_all(&part[..length]).await?,
            }
            length = from_plugin.read(&mut part).await?;
        }
        if let Some(screen) = screen {
            to_rex.write_all(&screen.held).await?;
        }
        io::Result::Ok(())
    };
    // Named pipes can't be closed for one direction only, so the first end closes both.
    tokio::select! {
        ended = up => ended,
        ended = tokio::io::copy(&mut from_rex, &mut to_plugin) => ended.map(drop),
    }
}

/// Takes the plugin's connections to our pipe `name`, and passes them on to the pipe `real`.
async fn serve(
    mut server: NamedPipeServer,
    name: String,
    real: String,
    pictures: Option<PathBuf>,
) -> io::Result<()> {
    loop {
        server.connect().await?;
        let next = ServerOptions::new().create(&name)?;
        let plugin = std::mem::replace(&mut server, next);
        tokio::spawn(relay(plugin, real.clone(), pictures.clone()));
    }
}

/// Puts `pipe` in place of the data endpoint in Rex's first message. Returns the message and the
/// endpoint that was there.
fn redirect(hello: &[u8], pipe: &str) -> Option<(Vec<u8>, String)> {
    const KEY: &str = "\"data_endpoint\":";
    let text = std::str::from_utf8(hello).ok()?;
    let start = text.find(KEY)? + KEY.len();
    let mut values = serde_json::Deserializer::from_str(&text[start..]).into_iter::<String>();
    let real = values.next()?.ok()?;
    let end = start + values.byte_offset();
    real.starts_with(r"\\.\pipe\").then_some(())?;
    let ours = serde_json::to_string(pipe).ok()?;
    let new = [&text[..start], &ours, &text[end..]].concat();
    Some((new.into_bytes(), real))
}

fn lua_plugin(rex: &str, root: &str, file: &str, server: &OsStr) -> Command {
    let mut endpoint = std::ffi::OsString::from("--endpoint=");
    endpoint.push(server);
    let mut command = Command::new(rex);
    command
        .args(["__internal", "lua-plugin"])
        .arg(format!("--root={root}"))
        .arg(format!("--file={file}"))
        .arg(endpoint);
    command
}

/// Runs the plugin until it or Rex is gone, and returns its exit code.
async fn proxy(rex: &str, root: &str, file: &str) -> Result<i32> {
    let server = env::var_os("REX_SERVER").unwrap_or_default();
    let nanos = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
    let unique = format!("{}-{nanos:x}", std::process::id());
    let screens = format!(r"\\.\pipe\rexkit-{unique}");
    let calls = format!(r"\\.\pipe\rexkit-server-{unique}");
    let ready = match Ready::new(&server, &unique, &screens, &calls) {
        Ok(ready) => ready,
        Err(err) => {
            eprintln!("rexkit can't show pictures: {err}");
            let status = lua_plugin(rex, root, file, &server).status()?;
            return Ok(status.code().unwrap_or(1));
        }
    };
    // REX_SERVER stays as it is, for the programs that the block starts.
    let ours = format!("npipe:////./pipe/rexkit-server-{unique}");
    let mut command = lua_plugin(rex, root, file, ours.as_ref());
    tokio::spawn(serve(ready.calls, calls, ready.server, None));

    let mut from_rex = BufReader::new(ready.from_rex);
    let mut hello = Vec::new();
    from_rex.read_until(b'\n', &mut hello)?;
    if let Some((new, real)) = redirect(&hello, &screens) {
        hello = new;
        command.env("REXKIT_IMAGES", &ready.folder);
        let pictures = Some(ready.folder.clone());
        tokio::spawn(serve(ready.screens, screens, real, pictures));
    }
    let [input, output] = &ready.child_ends;
    let pipes = format!("{},{}", input.ptr() as usize, output.ptr() as usize);
    command.env("REX_PLUGIN_PIPES", pipes).stdin(Stdio::null());
    let mut child = tokio::process::Command::from(command).spawn()?;
    drop(ready.child_ends);

    // Each pipe gets a thread that blocks, so that nothing has to look again and again. Both hand
    // back the pipe that they wrote to, which stays open until that is dropped.
    let (rex_gone, without_rex) = oneshot::channel();
    let (all_given, given) = oneshot::channel();
    let (mut to_child, mut from_child, mut to_rex) =
        (ready.to_child, ready.from_child, ready.to_rex);
    std::thread::spawn(move || {
        let _ = to_child
            .write_all(&hello)
            .and_then(|()| io::copy(&mut from_rex, &mut to_child));
        let _ = rex_gone.send(to_child);
    });
    std::thread::spawn(move || {
        let _ = io::copy(&mut from_child, &mut to_rex);
        let _ = all_given.send(to_rex);
    });

    let status = tokio::select! {
        status = child.wait() => status?,
        to_child = without_rex => {
            // Closing its pipe from Rex tells it to stop.
            drop(to_child);
            if let Ok(status) = time::timeout(PATIENCE, child.wait()).await {
                status?
            } else {
                child.kill().await?;
                child.wait().await?
            }
        }
    };
    // Clean up before Rex hears that the plugin is gone, because it may then stop this at once.
    drop(ready.lock);
    let _ = fs::remove_dir_all(&ready.folder);
    // The plugin's goodbye may still be on its way.
    let _to_rex = time::timeout(PATIENCE, given).await;
    Ok(status.code().unwrap_or(1))
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn redirects_only_a_named_data_pipe() {
        let hello = br#"{"data_endpoint":"\\\\.\\pipe\\rex","x":1}"#;
        let (new, real) = redirect(hello, r"\\.\pipe\ours").unwrap();
        assert_eq!(real, r"\\.\pipe\rex");
        assert_eq!(new, br#"{"data_endpoint":"\\\\.\\pipe\\ours","x":1}"#);
        assert!(redirect(br#"{"data_endpoint":"/tmp/s"}"#, "x").is_none());
        assert!(redirect(br#"{"type":"hello"}"#, "x").is_none());

        assert_eq!(server_pipe("npipe:////./pipe/a").unwrap(), r"\\.\pipe\a");
        assert_eq!(server_pipe("unix:///tmp/s"), None);
    }

    #[test]
    fn removes_only_folders_that_nobody_holds() {
        let temp = env::temp_dir().join(format!("rexkit proxy test {}", std::process::id()));
        fs::create_dir_all(&temp).unwrap();
        let (held, ours) = folder(&temp, "held").unwrap();
        let (left, lock) = folder(&temp, "left").unwrap();
        fs::write(left.join("123"), "").unwrap();
        drop(lock);
        folder(&temp, "next").unwrap();
        assert!(!left.exists() && held.join("lock").exists());
        drop(ours);
        fs::remove_dir_all(temp).unwrap();
    }
}
