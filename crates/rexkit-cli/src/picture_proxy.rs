//! `rexkit __internal picture-proxy`: pictures in blocks on Windows. `kit.plugin` starts it in
//! place of `rex __internal lua-plugin`, which it runs as its child. It does what the Perl launcher
//! of `rexkit.lua` does for pictures on macOS and Linux.
//!
//! Rex gives a plugin two pipe handles, and says in its first message which named pipe the screens
//! go to. The proxy gives the child handles of its own and a named pipe of its own, so that it can
//! add the pictures to the screens. Everything else goes through as it is.
//!
//! The child's connections to the server go through the proxy too. Rex knows a plugin by its
//! process, and lets only that one see sessions without attaching to them. The Perl launcher
//! becomes the plugin with `exec`, which Windows doesn't have.

#![allow(clippy::redundant_pub_crate)] // `unreachable_pub` asks for `pub(crate)`.

use crate::screen::Screen;
use filedescriptor::FileDescriptor;
use std::{
    env,
    ffi::OsStr,
    fs::{self, File, OpenOptions},
    io::{self, Read, Write},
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
use winsafe::{HPIPE, SECURITY_ATTRIBUTES};

/// What `kit.plugin` expects from `--check`, before the path of `rex`.
const PROTOCOL: &str = "picture-proxy 1";
/// The names of the temporary folders start with this.
const FOLDER: &str = "rexkit-pictures-";
/// With `REXKIT_PROXY_LOG` set to a file, the proxy writes there what it does, and each screen that
/// it gives Rex.
const LOG: &str = "REXKIT_PROXY_LOG";
/// `ERROR_PIPE_BUSY`: all instances of a named pipe are taken.
const BUSY: i32 = 231;
/// How long the plugin has to end once Rex is gone.
const PATIENCE: Duration = Duration::from_secs(5);

pub(crate) fn run(words: &[&str]) -> crate::Result<()> {
    match words {
        ["--check", "--rex", rex] => {
            println!("{PROTOCOL}\n{}", check(rex)?.display());
            Ok(())
        }
        ["--rex", rex, "--root", root, "--file", file] => {
            let code = proxy(rex, root, file)?;
            std::process::exit(code)
        }
        _ => Err("this is what kit.plugin runs on Windows".into()),
    }
}

/// Whether this `rex` can run a plugin as the proxy needs it, and where it is.
fn check(rex: &str) -> crate::Result<PathBuf> {
    let program = whole_path(rex).ok_or_else(|| format!("can't find {rex}"))?;
    let help = Command::new(&program)
        .args(["__internal", "lua-plugin", "--help"])
        .output()?;
    let text = String::from_utf8_lossy(&help.stdout);
    let needed = ["--root ", "--file ", "--endpoint "];
    if help.status.success() && needed.iter().all(|flag| text.contains(flag)) {
        Ok(program)
    } else {
        Err("this Rex runs plugins in another way".into())
    }
}

/// A plugin has another PATH than the configuration, so `kit.plugin` needs the whole path.
fn whole_path(program: &str) -> Option<PathBuf> {
    let path = Path::new(program);
    if path.is_absolute() {
        return path.is_file().then(|| path.to_owned());
    }
    env::split_paths(&env::var_os("PATH")?)
        .map(|dir| dir.join(program))
        .find(|found| found.is_absolute() && found.is_file())
}

/// A handle that is known only by its value, such as one that Rex passed on. The std traits that
/// `filedescriptor` asks for are safe to implement, and Windows rejects a value that isn't a
/// handle.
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

/// A copy of the handle that children don't inherit, as a file.
fn private(handle: usize) -> crate::Result<File> {
    Ok(FileDescriptor::dup(&Inherited(handle))?.as_file()?)
}

/// Closes a handle that this process owns, so that no child gets it.
fn close(handle: usize) {
    drop(FileDescriptor::new(Inherited(handle)));
}

/// The pipes that Rex passed on, from the value of `REX_PLUGIN_PIPES`.
fn handles(value: &str) -> Option<(usize, usize)> {
    let (read, write) = value.split_once(',')?;
    Some((read.parse().ok()?, write.parse().ok()?))
}

/// Rex's side of the plugin, and the child's.
struct Pipes {
    from_rex: File,
    to_rex: File,
    to_child: File,
    from_child: File,
    /// What the child inherits. Closed here once it runs.
    childs: [winsafe::guard::CloseHandleGuard<HPIPE>; 2],
}

impl Pipes {
    fn new(rex: (usize, usize)) -> crate::Result<Self> {
        let mut inherit = SECURITY_ATTRIBUTES::default();
        inherit.set_bInheritHandle(true);
        let (child_reads, down) = HPIPE::CreatePipe(Some(&inherit), 0)?;
        let (up, child_writes) = HPIPE::CreatePipe(Some(&inherit), 0)?;
        // Our ends are replaced with copies that the child doesn't get. Otherwise a pipe would
        // never end.
        let to_child = private(down.ptr() as usize)?;
        let from_child = private(up.ptr() as usize)?;
        Ok(Self {
            from_rex: private(rex.0)?,
            to_rex: private(rex.1)?,
            to_child,
            from_child,
            childs: [child_reads, child_writes],
        })
    }
}

/// The temporary folder for the pictures. It has a file that stays locked while the proxy runs, so
/// that a later one knows whether it was left behind.
struct Folder {
    path: PathBuf,
    lock: Option<File>,
}

impl Folder {
    fn create(temp: &Path, name: &str) -> io::Result<Self> {
        remove_left_behind(temp);
        let path = temp.join(format!("{FOLDER}{name}"));
        fs::create_dir(&path)?;
        let mut folder = Self { path, lock: None };
        folder.lock = Some(
            OpenOptions::new()
                .write(true)
                .create_new(true)
                .share_mode(0)
                .open(folder.path.join("lock"))?,
        );
        Ok(folder)
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        self.lock = None;
        let _ = fs::remove_dir_all(&self.path);
    }
}

/// Rex may stop a proxy before it can clean up.
fn remove_left_behind(temp: &Path) {
    let entries = fs::read_dir(temp).into_iter().flatten().flatten();
    for entry in entries {
        let name = entry.file_name();
        // Only one whose lock can be removed, which means that nobody holds it.
        if name.to_string_lossy().starts_with(FOLDER)
            && fs::remove_file(entry.path().join("lock")).is_ok()
        {
            let _ = fs::remove_dir_all(entry.path());
        }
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

/// Reads up to the end of the first line.
fn first_line(from: &mut impl Read) -> io::Result<Vec<u8>> {
    let (mut data, mut part) = (Vec::new(), [0; 4096]);
    while !data.contains(&b'\n') {
        let read = from.read(&mut part)?;
        if read == 0 {
            break;
        }
        data.extend_from_slice(&part[..read]);
    }
    Ok(data)
}

/// Copies from one synchronous pipe to another until one of them ends. These block in a thread of
/// their own, so that nothing has to look again and again. It hands back the pipe that it wrote to,
/// which is closed only once that is dropped.
fn copy(mut from: File, mut to: File, ended: oneshot::Sender<File>) {
    let mut part = [0; 16 * 1024];
    while let Ok(read @ 1..) = from.read(&mut part) {
        if to.write_all(&part[..read]).is_err() {
            break;
        }
    }
    let _ = ended.send(to);
}

#[derive(Clone)]
struct Log(Option<std::sync::Arc<File>>);

impl Log {
    fn open() -> Self {
        let file = env::var_os(LOG)
            .and_then(|path| OpenOptions::new().create(true).append(true).open(path).ok());
        Self(file.map(std::sync::Arc::new))
    }

    fn write(&self, what: &str, data: &[u8]) {
        if let Some(file) = &self.0 {
            let head = format!("\n== {what}: {} bytes\n", data.len());
            let _ = (&**file).write_all(&[head.as_bytes(), data].concat());
        }
    }
}

/// Opens Rex's data pipe.
async fn connect(endpoint: &str) -> io::Result<tokio::net::windows::named_pipe::NamedPipeClient> {
    // Rex makes the next instance right after each connection, so this is soon over.
    let mut tries = 0;
    loop {
        match ClientOptions::new().open(endpoint) {
            Err(err) if err.raw_os_error() == Some(BUSY) && tries < 100 => {
                tries += 1;
                time::sleep(Duration::from_millis(20)).await;
            }
            opened => return opened,
        }
    }
}

/// Passes one connection on to Rex. With a folder of pictures, it is one for the screen of a
/// block, and the pictures are added to what the block draws.
async fn relay(
    plugin: NamedPipeServer,
    real: String,
    pictures: Option<PathBuf>,
    log: Log,
) -> io::Result<()> {
    let (mut from_plugin, mut to_plugin) = tokio::io::split(plugin);
    let mut part = vec![0; 16 * 1024];
    // Rex's pipe is only opened once the plugin has written. Others on this computer may connect to
    // ours to read, because that is how Windows makes named pipes, but they can't write, so they
    // never get anything.
    let mut length = from_plugin.read(&mut part).await?;
    if length == 0 {
        return Ok(());
    }
    let (mut from_rex, mut to_rex) = tokio::io::split(connect(&real).await?);
    let up = async {
        let mut screen = pictures.map(Screen::new);
        while length > 0 {
            if let Some(screen) = &mut screen {
                let out = screen.push(&part[..length]);
                if !out.is_empty() {
                    log.write("to Rex", &out);
                    to_rex.write_all(&out).await?;
                }
            } else {
                to_rex.write_all(&part[..length]).await?;
            }
            length = from_plugin.read(&mut part).await?;
        }
        if let Some(screen) = &mut screen {
            to_rex.write_all(&screen.finish()).await?;
        }
        io::Result::Ok(())
    };
    let down = tokio::io::copy(&mut from_rex, &mut to_plugin);
    // Named pipes can't be closed for one direction only, so the first end closes both.
    tokio::select! {
        ended = up => ended,
        ended = down => ended.map(drop),
    }
}

/// A named pipe of our own, that stands for one of Rex's.
struct Door {
    server: NamedPipeServer,
    name: String,
}

impl Door {
    /// Has to be called inside the runtime.
    fn open(name: String) -> io::Result<Self> {
        let server = ServerOptions::new()
            .first_pipe_instance(true)
            .create(&name)?;
        Ok(Self { server, name })
    }

    /// Takes the plugin's connections, and passes them on to the pipe `real`.
    async fn serve(mut self, real: String, pictures: Option<PathBuf>, log: Log) -> io::Result<()> {
        loop {
            self.server.connect().await?;
            let next = ServerOptions::new().create(&self.name)?;
            let connected = std::mem::replace(&mut self.server, next);
            let (real, pictures, log) = (real.clone(), pictures.clone(), log.clone());
            tokio::spawn(async move {
                if let Err(err) = relay(connected, real, pictures, log.clone()).await {
                    log.write("connection", err.to_string().as_bytes());
                }
            });
        }
    }
}

/// The named pipe in a server address such as `npipe:////./pipe/name`.
fn server_pipe(address: &str) -> Option<String> {
    let (_, name) = address.strip_prefix("npipe:")?.split_once("/./pipe/")?;
    (!name.is_empty()).then(|| format!(r"\\.\pipe\{name}"))
}

fn lua_plugin(rex: &str, root: &str, file: &str, server: &OsStr) -> Command {
    let mut command = Command::new(rex);
    command.args(["__internal", "lua-plugin"]);
    for (flag, value) in [
        ("--root=", OsStr::new(root)),
        ("--file=", OsStr::new(file)),
        ("--endpoint=", server),
    ] {
        let mut argument = std::ffi::OsString::from(flag);
        argument.push(value);
        command.arg(argument);
    }
    command
}

/// The plugin as Rex runs it, with the handles that Rex passed on: it loads, without pictures.
fn without_pictures(mut command: Command) -> crate::Result<i32> {
    Ok(command.status()?.code().unwrap_or(1))
}

fn proxy(rex: &str, root: &str, file: &str) -> crate::Result<i32> {
    let log = Log::open();
    let server = env::var_os("REX_SERVER").unwrap_or_default();
    let command = lua_plugin(rex, root, file, &server);
    let Some(theirs) = env::var("REX_PLUGIN_PIPES")
        .ok()
        .and_then(|value| handles(&value))
    else {
        return without_pictures(command);
    };
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let unique = format!("{}-{nanos:x}", std::process::id());
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?;
    // Everything that can fail comes before the first message is read, so that the plugin can
    // still run without the proxy.
    let ready = || -> crate::Result<_> {
        let folder = Folder::create(&env::temp_dir(), &unique)?;
        let _inside = runtime.enter();
        let screens = Door::open(format!(r"\\.\pipe\rexkit-{unique}"))?;
        let calls = Door::open(format!(r"\\.\pipe\rexkit-server-{unique}"))?;
        Ok((folder, screens, calls, Pipes::new(theirs)?))
    };
    let (folder, screens, calls, pipes) = match ready() {
        Ok(ready) => ready,
        Err(err) => {
            eprintln!("rexkit can't show pictures: {err}");
            return without_pictures(command);
        }
    };
    close(theirs.0);
    close(theirs.1);
    let real = server.to_str().and_then(server_pipe);
    runtime.block_on(async {
        // REX_SERVER stays as it is, for the programs that the block starts.
        let (command, calls) = match real {
            Some(real) => {
                let ours = format!("npipe://{}", calls.name.replace('\\', "/"));
                let serving = tokio::spawn(calls.serve(real, None, log.clone()));
                let command = lua_plugin(rex, root, file, OsStr::new(&ours));
                (command, Some(serving))
            }
            None => (command, None),
        };
        let code = relay_plugin(command, pipes, screens, folder, log).await;
        if let Some(calls) = calls {
            calls.abort();
        }
        code
    })
}

async fn relay_plugin(
    mut command: Command,
    pipes: Pipes,
    screens: Door,
    folder: Folder,
    log: Log,
) -> crate::Result<i32> {
    let Pipes {
        mut from_rex,
        to_rex,
        mut to_child,
        from_child,
        childs,
    } = pipes;
    let mut hello = first_line(&mut from_rex)?;
    let serving = redirect(&hello, &screens.name).map(|(new, real)| {
        hello = new;
        command.env("REXKIT_IMAGES", &folder.path);
        tokio::spawn(screens.serve(real, Some(folder.path.clone()), log.clone()))
    });
    let numbers = format!("{},{}", childs[0].ptr() as usize, childs[1].ptr() as usize);
    command
        .env("REX_PLUGIN_PIPES", numbers)
        .stdin(Stdio::null());
    let mut child = tokio::process::Command::from(command)
        .kill_on_drop(true)
        .spawn()?;
    drop(childs);
    log.write(
        "started the plugin",
        child.id().unwrap_or(0).to_string().as_bytes(),
    );

    let (rex_gone, mut without_rex) = oneshot::channel();
    let (all_given, given) = oneshot::channel();
    std::thread::spawn(move || {
        if to_child.write_all(&hello).is_ok() {
            copy(from_rex, to_child, rex_gone);
        }
    });
    std::thread::spawn(move || copy(from_child, to_rex, all_given));

    let status = tokio::select! {
        status = child.wait() => status?,
        to_child = &mut without_rex => {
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
    // Before Rex hears that the plugin is gone, because it may then stop this at once.
    log.write("the plugin ended", status.to_string().as_bytes());
    drop(folder);
    // The plugin's goodbye may still be on its way. Rex's pipe stays open until this returns.
    let _to_rex = time::timeout(PATIENCE, given).await;
    if let Some(serving) = serving {
        serving.abort();
    }
    Ok(status.code().unwrap_or(1))
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_handles() {
        assert_eq!(handles("12,344"), Some((12, 344)));
        assert_eq!(handles("12"), None);
        assert_eq!(handles("a,b"), None);
    }

    #[test]
    fn redirects_the_data_endpoint_and_nothing_else() {
        let hello = br#"{"name":"a","data_endpoint":"\\\\.\\pipe\\rex-data","x":1}
next"#;
        let (new, real) = redirect(hello, r"\\.\pipe\ours").unwrap();
        assert_eq!(real, r"\\.\pipe\rex-data");
        assert_eq!(
            String::from_utf8(new).unwrap(),
            "{\"name\":\"a\",\"data_endpoint\":\"\\\\\\\\.\\\\pipe\\\\ours\",\"x\":1}\nnext"
        );
        assert!(redirect(br#"{"data_endpoint":"/tmp/s"}"#, "x").is_none());
        assert!(redirect(br#"{"type":"hello"}"#, "x").is_none());
    }

    #[test]
    fn finds_the_pipe_in_a_server_address() {
        let pipe = server_pipe("npipe:////./pipe/rex-S-1").unwrap();
        assert_eq!(pipe, r"\\.\pipe\rex-S-1");
        assert_eq!(server_pipe("unix:///tmp/s"), None);
        assert_eq!(server_pipe("npipe:////./pipe/"), None);
    }

    #[test]
    fn removes_only_folders_that_nobody_holds() {
        let temp = env::temp_dir().join(format!("rexkit proxy test {}", std::process::id()));
        fs::create_dir_all(&temp).unwrap();
        let held = Folder::create(&temp, "held").unwrap();
        let left = temp.join(format!("{FOLDER}left"));
        fs::create_dir(&left).unwrap();
        fs::write(left.join("lock"), "").unwrap();
        fs::write(left.join("123"), "").unwrap();
        let next = Folder::create(&temp, "next").unwrap();
        assert!(!left.exists());
        assert!(held.path.join("lock").exists());
        let path = next.path.clone();
        drop(next);
        assert!(!path.exists());
        drop(held);
        fs::remove_dir_all(temp).unwrap();
    }
}
