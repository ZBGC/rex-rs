//! `rexkit test` and `rexkit preview`: a block's own tests, which are files with the steps of `rexkit try`.

#![allow(clippy::redundant_pub_crate)] // `unreachable_pub` asks for `pub(crate)`.
#![allow(clippy::similar_names)] // A test has text.

use crate::{check::Problem, readable, sandbox::Block, Result, Trial};
use serde_json::{json, Value};
use std::{
    fmt::Write as _,
    fs,
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicUsize, Ordering},
        Mutex,
    },
    thread::{self, sleep},
    time::Duration,
};

const DIR: &str = "tests";
/// How many tests run at the same time.
const AT_ONCE: usize = 4;
const HELP: &str = "\
there are no tests here. Make a file such as tests/click.txt, with a step on each line:

  click:2,2
  see:clicks: 1
  look:clicked

See: https://github.com/ZBGC/rexkit/blob/main/docs/testing.md";

/// One line of a test.
#[derive(Debug, PartialEq, Eq)]
enum Line<'a> {
    See(&'a str),
    Miss(&'a str),
    Live(&'a str, &'a str),
    Look(&'a str),
    Press(&'a str),
    Answer(&'a str),
    Step(&'a str),
}

struct Test {
    name: String,
    options: Option<Value>,
    source: String,
}

impl Test {
    fn read(path: &Path) -> Result<Self> {
        let source = fs::read_to_string(path)?;
        let options = source
            .lines()
            .find_map(|line| line.trim().strip_prefix("options:"))
            .map(serde_json::from_str)
            .transpose()
            .map_err(|err| format!("{}: options: {err}", path.display()))?;
        let name = path.file_stem().unwrap_or_default().to_string_lossy();
        Ok(Self {
            name: name.into_owned(),
            options,
            source,
        })
    }

    /// The lines that do something, with their numbers.
    fn lines(&self) -> Result<Vec<(usize, Line<'_>)>> {
        self.source
            .lines()
            .map(str::trim)
            .zip(1..)
            .filter(|(line, _)| {
                !line.is_empty() && !line.starts_with("# ") && !line.starts_with("options:")
            })
            .map(|(line, number)| Ok((number, parse(line)?)))
            .collect()
    }
}

fn parse(line: &str) -> Result<Line<'_>> {
    Ok(match line.split_once(':') {
        Some(("see", text)) => Line::See(text.trim()),
        Some(("miss", text)) => Line::Miss(text.trim()),
        Some(("live", rest)) => {
            let (key, data) = rest
                .split_once(':')
                .ok_or("write live data as live:KEY:TEXT")?;
            Line::Live(key, data)
        }
        Some(("press", text)) if !text.trim().is_empty() => Line::Press(text.trim()),
        Some(("answer", text)) => Line::Answer(text),
        Some(("look", name)) if !name.is_empty() && !name.contains(['/', '\\', '.']) => {
            Line::Look(name)
        }
        Some(("look", _)) => return Err("name the picture, such as look:start".into()),
        _ => Line::Step(line),
    })
}

/// The tests in this directory, or those that are named.
fn find(names: &[&str]) -> Result<Vec<Test>> {
    let mut paths: Vec<PathBuf> = fs::read_dir(DIR)
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|kind| kind == "txt"))
        .collect();
    paths.sort();
    let tests: Vec<Test> = paths
        .iter()
        .map(|path| Test::read(path))
        .collect::<Result<_>>()?;
    if let Some(name) = names
        .iter()
        .find(|name| !tests.iter().any(|test| test.name == **name))
    {
        return Err(format!("there is no {DIR}/{name}.txt").into());
    }
    Ok(tests
        .into_iter()
        .filter(|test| names.is_empty() || names.contains(&test.name.as_str()))
        .collect())
}

/// Hands a sample to the block's `on_live`: JSON, a file beside the test with `@`, or text.
fn sample(block: &Block<'_>, key: &str, data: &str) -> Result<()> {
    let data = match data.strip_prefix('@') {
        Some(file) => fs::read_to_string(Path::new(DIR).join(file))
            .map_err(|err| format!("{DIR}/{file}: {err}"))?,
        None => data.replace("\\n", "\n"),
    };
    let data = match serde_json::from_str::<Value>(&data) {
        Ok(fields @ Value::Object(_)) => fields,
        _ => json!({ "text": data, "code": 0 }),
    };
    block
        .method(
            "rexkit_sample",
            &json!({ "key": key, "data": data.to_string() }),
        )
        .map_err(|err| {
            let err = err.to_string();
            if err.contains("rexkit_sample") {
                "live data needs a block made with kit.block, and version 9 or later of its kit. Update it with: rexkit kit".to_owned()
            } else {
                err
            }
        })?;
    Ok(())
}

/// Calls what `kit.block` has only in a test.
fn call(block: &Block<'_>, method: &str, text: &str) -> Result<()> {
    block
        .method(method, &json!({ "text": text }))
        .map(drop)
        .map_err(|err| {
            let err = err.to_string();
            if err.contains(method) {
                "this needs a block made with kit.block, and version 10 or later of its kit. Update it with: rexkit kit".into()
            } else {
                err.into()
            }
        })
}

/// Presses the part that says `text`, once it's there.
fn press(block: &Block<'_>, text: &str) -> Result<()> {
    wait_for(block, text, true)?;
    call(block, "rexkit_press", text)
}

/// What the block shows as text, also what its parts say that are drawn as a picture.
fn shown(block: &Block<'_>) -> Result<String> {
    let mut text = readable(&block.screen()?);
    if let Ok(reply) = block.method("block_text", &json!({})) {
        if let Some(more) = reply["text"].as_str() {
            text = format!("{}\n{more}", text.trim_end());
        }
    }
    Ok(text)
}

/// Whether `text` shows up, or stays away, within a few seconds.
fn wait_for(block: &Block<'_>, text: &str, wanted: bool) -> Result<()> {
    let mut last = String::new();
    for turn in 0..20 {
        // Nobody looks at it, so it draws only for a key.
        block.step("f12")?;
        sleep(Duration::from_millis(if turn == 0 { 50 } else { 150 }));
        last = shown(block)?;
        if last.contains(text) == wanted {
            return Ok(());
        }
    }
    let problem = if wanted {
        "the block doesn't show"
    } else {
        "the block still shows"
    };
    Err(format!("{problem} \"{text}\". It shows:\n\n{}\n", last.trim()).into())
}

/// Compares the block with the picture from before.
#[cfg(unix)]
fn look(block: &Block<'_>, name: &str, accept: bool) -> Result<Option<String>> {
    let dir = Path::new(DIR).join("pictures").join(std::env::consts::OS);
    let (old, new) = (
        dir.join(format!("{name}.png")),
        dir.join(format!("{name}.new.png")),
    );
    fs::create_dir_all(&dir)?;
    block.save_picture(&new)?;
    if !old.exists() || accept {
        let word = if old.exists() { "updated" } else { "new" };
        fs::rename(&new, &old)?;
        return Ok(Some(format!("{word} picture {}", old.display())));
    }
    if let Some(problem) = crate::picture::difference(&old, &new)? {
        return Err(format!(
            "{problem}\n  before: {}\n  now:    {}\nIf that's right, run: rexkit test --accept",
            old.display(),
            new.display()
        )
        .into());
    }
    fs::remove_file(new)?;
    Ok(None)
}

#[cfg(not(unix))]
#[allow(clippy::unnecessary_wraps)]
fn look(_: &Block<'_>, name: &str, _: bool) -> Result<Option<String>> {
    Ok(Some(format!(
        "left out look:{name}, which needs macOS or Linux"
    )))
}

/// Runs one test, and returns what there is to say about its pictures.
fn run_one(test: &Test, accept: bool) -> Result<Vec<String>> {
    let lines = test.lines()?;
    let trial = Trial::start_test()?;
    let mut notes = Vec::new();
    let screen = if let Some(block) = trial.open(test.options.as_ref())? {
        for (number, line) in lines {
            let done = match line {
                Line::See(text) => wait_for(&block, text, true),
                Line::Miss(text) => wait_for(&block, text, false),
                Line::Live(key, data) => sample(&block, key, data),
                Line::Look(name) => look(&block, name, accept).map(|note| notes.extend(note)),
                Line::Press(text) => press(&block, text),
                Line::Answer(text) => call(&block, "rexkit_answer", text),
                Line::Step(step) => block.step(step),
            };
            if let Err(err) = done {
                // The log often says why.
                let mut text = format!("{DIR}/{}.txt:{number}: {err}", test.name);
                for problem in trial.finish(&block.screen()?) {
                    let _ = write!(text, "\n{problem}");
                }
                return Err(text.into());
            }
        }
        block.screen()?
    } else {
        String::new()
    };
    let problems: Vec<Problem> = trial.finish(&screen);
    if problems.iter().any(|problem| problem.error) {
        let text: Vec<String> = problems.iter().map(ToString::to_string).collect();
        return Err(text.join("\n").into());
    }
    Ok(notes)
}

/// Runs the tests in `tests`.
pub(crate) fn test(words: &[&str]) -> Result<()> {
    let accept = words.contains(&"--accept");
    let names: Vec<&str> = words
        .iter()
        .copied()
        .filter(|word| *word != "--accept")
        .collect();
    if let Some(option) = names.iter().find(|name| name.starts_with('-')) {
        return Err(
            format!("unknown option {option}. Usage: rexkit test [--accept] [NAME...]").into(),
        );
    }
    let tests = find(&names)?;
    if tests.is_empty() {
        return Err(HELP.into());
    }
    // Each has a Rex of its own, and mostly waits, so several can run at once.
    let results: Mutex<Vec<_>> = Mutex::new(tests.iter().map(|_| None).collect());
    let next = AtomicUsize::new(0);
    thread::scope(|scope| {
        for _ in 0..AT_ONCE.min(tests.len()) {
            scope.spawn(|| loop {
                let at = next.fetch_add(1, Ordering::Relaxed);
                let Some(test) = tests.get(at) else { break };
                let result = run_one(test, accept).map_err(|err| err.to_string());
                if let Ok(mut results) = results.lock() {
                    results[at] = Some(result);
                }
            });
        }
    });
    let results = results.into_inner().unwrap_or_default();
    let mut failed = 0;
    for (test, result) in tests.iter().zip(results) {
        match result.unwrap_or_else(|| Err("the test didn't run".to_owned())) {
            Ok(notes) => {
                println!("ok      {}", test.name);
                for note in notes {
                    println!("        {note}");
                }
            }
            Err(err) => {
                failed += 1;
                println!("FAILED  {}\n{err}\n", test.name);
            }
        }
    }
    if failed > 0 {
        return Err(format!("{failed} of {} tests failed.", tests.len()).into());
    }
    println!("All {} passed.", tests.len());
    Ok(())
}

/// The sizes in a preview: a pane, and a phone.
#[cfg(unix)]
const SIZES: [(&str, &str); 2] = [("Pane", "size:110,34"), ("Phone", "size:50,40")];

/// Makes a page with what the block looks like at the end of each test.
#[cfg(unix)]
pub(crate) fn preview() -> Result<()> {
    let out = Path::new(".rexkit/preview");
    let mut tests = find(&[])?;
    if tests.is_empty() {
        tests.push(Test {
            name: "start".to_owned(),
            options: None,
            source: String::new(),
        });
    }
    fs::create_dir_all(out)?;
    fs::write(out.join(".gitignore"), "*\n")?;
    let mut page = String::from(
        "<!doctype html><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width\"><title>Preview</title>\
         <style>body{font:15px system-ui;background:#0e1117;color:#e4e4ec;margin:2rem}h2{font-weight:600}\
         section{display:flex;flex-wrap:wrap;gap:1.5rem;align-items:flex-start}figure{margin:0}\
         figcaption{color:#a0a4ae;margin-bottom:.4rem}img{max-width:min(100%,900px);max-height:640px;border-radius:10px;border:1px solid #ffffff1a}</style>",
    );
    for test in &tests {
        let _ = write!(page, "<h2>{}</h2><section>", test.name);
        for (title, size) in SIZES {
            let trial = Trial::start_test()?;
            if let Some(block) = trial.open(test.options.as_ref())? {
                block.step(size)?;
                for (_, line) in test.lines()? {
                    match line {
                        Line::Live(key, data) => sample(&block, key, data)?,
                        Line::Press(text) => press(&block, text)?,
                        Line::Answer(text) => call(&block, "rexkit_answer", text)?,
                        // The last size counts, which is this one.
                        Line::Step(step) if !step.starts_with("size:") => block.step(step)?,
                        _ => {}
                    }
                }
                let file = format!("{}-{}.png", test.name, title.to_lowercase());
                block.save_picture(&out.join(&file))?;
                let _ = write!(
                    page,
                    "<figure><figcaption>{title}</figcaption><img src=\"{file}\" alt=\"{} on a {title}\"></figure>",
                    test.name
                );
            }
            crate::report(&trial.finish(""))?;
        }
        page.push_str("</section>");
    }
    let index = out.join("index.html");
    fs::write(&index, page)?;
    println!("Open {}", fs::canonicalize(index)?.display());
    Ok(())
}

#[cfg(not(unix))]
pub(crate) fn preview() -> Result<()> {
    Err("a preview needs macOS or Linux".into())
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod check {
    use super::*;

    #[test]
    fn reads_the_lines_of_a_test() {
        let test = Test {
            name: "one".into(),
            options: None,
            source:
                "# Opens it\noptions:{}\n\nsee: clicks: 1\nlive:log:a:b\nspace\n#\nlook:start\n\
                 press:Save\nanswer:\n"
                    .into(),
        };
        let lines: Vec<Line<'_>> = test.lines().unwrap().into_iter().map(|one| one.1).collect();
        let expected = [
            Line::See("clicks: 1"),
            Line::Live("log", "a:b"),
            Line::Step("space"),
            Line::Step("#"),
            Line::Look("start"),
            Line::Press("Save"),
            Line::Answer(""),
        ];
        assert_eq!(lines, expected);
        assert!(parse("look:../a").is_err());
        assert!(parse("live:log").is_err());
    }
}
