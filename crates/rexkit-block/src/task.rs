//! Work that takes longer than one event, such as a download or a question to an agent.
//!
//! Rex waits for the program that handles an event, and stops it after a few seconds. A [`Task`]
//! runs in a process of its own instead. The block starts it, saves it with its state, and asks how
//! it is doing on each tick:
//!
//! ```no_run
//! use rexkit_block::task::{self, Task, TaskState};
//! use serde_json::{json, Value};
//!
//! // First thing in `main`. In the background process, this does the work and returns true.
//! let served = task::serve(|work, input, worker| match work {
//!     "count" => {
//!         for n in 0..input["to"].as_u64().unwrap_or(0) {
//!             if worker.stopped() {
//!                 return Err("stopped".to_owned());
//!             }
//!             worker.update(&json!({ "at": n })).map_err(|err| err.to_string())?;
//!             std::thread::sleep(std::time::Duration::from_secs(1));
//!         }
//!         Ok(json!("done"))
//!     }
//!     _ => Err(format!("unknown work: {work}")),
//! });
//! if served {
//!     return;
//! }
//!
//! // In an event, such as `on_key`. Keep the task in the state that the block saves.
//! let mut task = Task::start("count", &json!({ "to": 60 })).expect("started");
//!
//! // In `on_tick`.
//! match task.poll() {
//!     TaskState::Running(progress) => { /* show it */ }
//!     TaskState::Done(result) => { /* keep it, and drop the task */ }
//!     TaskState::Failed(error) => { /* show it, and drop the task */ }
//!     _ => {}
//! }
//! ```

use crate::process::{home_dir, run_in_background};
use serde::{de::DeserializeOwned, Deserialize, Serialize};
use serde_json::Value;
use std::{
    env, fs, io,
    panic::{catch_unwind, AssertUnwindSafe},
    path::{Path, PathBuf},
    sync::atomic::{AtomicU32, Ordering},
    thread,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

/// The first argument of a background process.
const COMMAND: &str = "rexkit-task";
/// How often a worker shows that it is alive, and how long it can be quiet, in milliseconds.
const BEAT: u64 = 1000;
const QUIET: u64 = 15_000;
/// Times that a block has to see the same old beat. A computer that wakes from sleep finds an old
/// beat too, just before the worker's next one.
const QUIET_POLLS: u32 = 3;
/// How long the files of a task that nobody asks about are kept.
const KEEP: u64 = 7 * 86_400_000;

/// Work in a background process. Save it with the block's state.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Task {
    id: String,
    #[serde(default)]
    beat: u64,
    #[serde(default)]
    quiet_polls: u32,
}

/// How a [`Task`] is doing.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum TaskState {
    /// It's running. This is the last thing that it gave [`Worker::update`], if any.
    Running(Option<Value>),
    /// It finished, with this result.
    Done(Value),
    /// It failed, or its process ended without a result.
    Failed(String),
}

#[derive(Serialize, Deserialize)]
struct Order {
    work: String,
    input: Value,
}

impl Task {
    /// Starts `work` in the background. The process gets it, and `input`, in [`serve`].
    pub fn start(work: &str, input: &impl Serialize) -> io::Result<Self> {
        let root = root()?;
        let task = Self::prepare(&root, work, input)?;
        if let Err(err) = run_in_background(&[COMMAND, &task.id]) {
            let _ = fs::remove_dir_all(root.join(&task.id));
            return Err(err);
        }
        Ok(task)
    }

    fn prepare(root: &Path, work: &str, input: &impl Serialize) -> io::Result<Self> {
        static COUNT: AtomicU32 = AtomicU32::new(0);
        let beat = now_ms();
        prune(root, beat);
        let n = COUNT.fetch_add(1, Ordering::Relaxed);
        let id = format!("{beat}-{}-{n}", std::process::id());
        let order = Order {
            work: work.to_owned(),
            input: serde_json::to_value(input)?,
        };
        let dir = root.join(&id);
        make_private(&dir)?;
        write(&dir.join("order"), &order)?;
        Ok(Self {
            id,
            beat,
            quiet_polls: 0,
        })
    }

    /// Asks how the task is doing. Its files are removed once it's done or has failed, so keep the
    /// result, and then drop the task.
    pub fn poll(&mut self) -> TaskState {
        root().map_or_else(
            |err| TaskState::Failed(err.to_string()),
            |root| self.poll_in(&root, now_ms()),
        )
    }

    fn poll_in(&mut self, root: &Path, now: u64) -> TaskState {
        let dir = root.join(&self.id);
        if let Some(result) = read::<Result<Value, String>>(&dir.join("result")) {
            let _ = fs::remove_dir_all(dir);
            return result.map_or_else(TaskState::Failed, TaskState::Done);
        }
        let beat = read(&dir.join("beat")).unwrap_or(self.beat);
        if beat == self.beat && now.saturating_sub(beat) > QUIET {
            self.quiet_polls += 1;
            if self.quiet_polls >= QUIET_POLLS {
                let _ = fs::remove_dir_all(dir);
                return TaskState::Failed("the background process ended".to_owned());
            }
        } else {
            self.quiet_polls = 0;
        }
        self.beat = beat;
        TaskState::Running(read(&dir.join("progress")))
    }

    /// Asks the task to stop. The work has to check [`Worker::stopped`], and what it returns then is
    /// the task's result.
    pub fn stop(&self) -> io::Result<()> {
        fs::write(root()?.join(&self.id).join("stop"), "")
    }
}

/// The background process's connection to its block.
#[derive(Debug, Clone)]
pub struct Worker {
    dir: PathBuf,
}

impl Worker {
    /// Shows the block how far the work is. The block reads only the latest update.
    pub fn update(&self, progress: &impl Serialize) -> io::Result<()> {
        write(&self.dir.join("progress"), progress)
    }

    /// Whether the block has asked the work to stop.
    pub fn stopped(&self) -> bool {
        self.dir.join("stop").exists()
    }
}

/// Does the work of a [`Task`] if this is a background process, and returns whether it was one.
///
/// Call this first in `main`, and return if it's true. `work` gets the name and input that
/// [`Task::start`] got.
pub fn serve(work: impl FnOnce(&str, Value, &Worker) -> Result<Value, String>) -> bool {
    let mut args = env::args().skip(1);
    if args.next().as_deref() != Some(COMMAND) {
        return false;
    }
    if let (Some(id), Ok(root)) = (args.next().filter(|id| valid_id(id)), root()) {
        // The block notices a process that ends without a result.
        let _ = serve_in(&root.join(id), work);
    }
    true
}

fn serve_in(
    dir: &Path,
    work: impl FnOnce(&str, Value, &Worker) -> Result<Value, String>,
) -> io::Result<()> {
    let order: Order = read(&dir.join("order")).ok_or(io::ErrorKind::NotFound)?;
    let beat = dir.join("beat");
    write(&beat, &now_ms())?;
    // This ends with the process, or when the block has removed the task's files.
    thread::spawn(move || {
        while write(&beat, &now_ms()).is_ok() {
            thread::sleep(Duration::from_millis(BEAT));
        }
    });
    let worker = Worker {
        dir: dir.to_owned(),
    };
    let result = catch_unwind(AssertUnwindSafe(|| work(&order.work, order.input, &worker)))
        .unwrap_or_else(|_| Err(format!("{} crashed", order.work)));
    write(&dir.join("result"), &result)
}

fn valid_id(id: &str) -> bool {
    !id.is_empty() && id.bytes().all(|b| b.is_ascii_digit() || b == b'-')
}

/// Where the files of tasks are kept.
fn root() -> io::Result<PathBuf> {
    let var = |name| {
        env::var_os(name)
            .filter(|v| !v.is_empty())
            .map(PathBuf::from)
    };
    let base = if cfg!(windows) {
        var("LOCALAPPDATA")
    } else {
        var("XDG_CACHE_HOME").or_else(|| home_dir().map(|home| home.join(".cache")))
    };
    base.map(|dir| dir.join("rexkit").join("tasks"))
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "can't find the cache directory"))
}

/// Creates a directory that other users can't read, because the work may be private.
fn make_private(dir: &Path) -> io::Result<()> {
    let mut builder = fs::DirBuilder::new();
    builder.recursive(true);
    #[cfg(unix)]
    std::os::unix::fs::DirBuilderExt::mode(&mut builder, 0o700);
    builder.create(dir)
}

fn prune(root: &Path, now: u64) {
    for entry in fs::read_dir(root).into_iter().flatten().flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        let started = name.split('-').next().and_then(|ms| ms.parse().ok());
        if valid_id(&name) && started.is_some_and(|ms: u64| now.saturating_sub(ms) > KEEP) {
            let _ = fs::remove_dir_all(entry.path());
        }
    }
}

fn now_ms() -> u64 {
    let time = SystemTime::now().duration_since(UNIX_EPOCH);
    time.map_or(0, |time| {
        u64::try_from(time.as_millis()).unwrap_or(u64::MAX)
    })
}

fn read<T: DeserializeOwned>(path: &Path) -> Option<T> {
    serde_json::from_slice(&fs::read(path).ok()?).ok()
}

/// Replaces a file in one step, so that a reader never sees half of it.
fn write(path: &Path, value: &impl Serialize) -> io::Result<()> {
    let partial = path.with_extension("new");
    fs::write(&partial, serde_json::to_vec(value)?)?;
    fs::rename(partial, path)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn temp(name: &str) -> PathBuf {
        env::temp_dir().join(format!("rexkit-task-{}-{name}", std::process::id()))
    }

    #[test]
    fn a_task_reports_progress_and_then_its_result() {
        let root = temp("result");
        let mut task = Task::prepare(&root, "add", &json!([1, 2])).unwrap();
        let dir = root.join(&task.id);
        assert_eq!(task.poll_in(&root, now_ms()), TaskState::Running(None));
        let mut seen = task.clone();
        serve_in(&dir, |work, input, worker| {
            assert_eq!((work, input), ("add", json!([1, 2])));
            worker.update(&"half").unwrap();
            let state = seen.poll_in(&root, now_ms());
            assert_eq!(state, TaskState::Running(Some(json!("half"))));
            assert!(!worker.stopped());
            fs::write(dir.join("stop"), "").unwrap();
            assert!(worker.stopped());
            Ok(json!(3))
        })
        .unwrap();
        assert_eq!(task.poll_in(&root, now_ms()), TaskState::Done(json!(3)));
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn a_crash_is_a_failure() {
        let root = temp("crash");
        let mut task = Task::prepare(&root, "boom", &()).unwrap();
        serve_in(&root.join(&task.id), |_, _, _| panic!("on purpose")).unwrap();
        let state = task.poll_in(&root, now_ms());
        assert_eq!(state, TaskState::Failed("boom crashed".to_owned()));
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn a_lost_process_is_noticed_but_a_nap_is_not() {
        let root = temp("lost");
        let mut task = Task::prepare(&root, "x", &()).unwrap();
        let beat = root.join(&task.id).join("beat");
        let later = task.beat + 60_000;
        // After a nap, the block may look before the worker's next beat.
        assert_eq!(task.poll_in(&root, later), TaskState::Running(None));
        write(&beat, &later).unwrap();
        assert_eq!(task.poll_in(&root, later + 1), TaskState::Running(None));
        for _ in 1..QUIET_POLLS {
            let state = task.poll_in(&root, later + QUIET + 1);
            assert_eq!(state, TaskState::Running(None));
        }
        let state = task.poll_in(&root, later + QUIET + 1);
        assert!(matches!(state, TaskState::Failed(_)));
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn old_tasks_are_pruned_and_other_files_stay() {
        let root = temp("prune");
        for name in ["1-2-3", "notes"] {
            fs::create_dir_all(root.join(name)).unwrap();
        }
        prune(&root, KEEP + 10);
        assert!(!root.join("1-2-3").exists() && root.join("notes").exists());
        assert!(valid_id("1-2-3") && !valid_id("../x") && !valid_id(""));
        let _ = fs::remove_dir_all(root);
    }
}
