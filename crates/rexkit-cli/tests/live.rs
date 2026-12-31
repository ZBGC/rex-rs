//! Runs `rexkit check` and `rexkit try` with real Rex.
//!
//! ```bash
//! REXKIT_LIVE=1 cargo test -p rexkit-cli --test live
//! ```
#![allow(clippy::unwrap_used)]

use std::{
    env, fs,
    path::Path,
    process::{Child, Command, Output, Stdio},
    thread::sleep,
    time::Duration,
};

/// The version of the kit in `src/rexkit.lua`.
const KIT_VERSION: u32 = 11;

fn rexkit(dir: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_rexkit"))
        .args(args)
        .current_dir(dir)
        // Keep the blocks installed on this machine out of it.
        .env("REX_CONFIG", dir.join("none/init.lua"))
        // What kit.plugin runs on Windows for pictures: this one, not an installed one.
        .env("REXKIT_BIN", env!("CARGO_BIN_EXE_rexkit"))
        .output()
        .unwrap()
}

#[test]
fn a_new_block_passes_and_a_broken_one_is_explained() {
    if env::var_os("REXKIT_LIVE").is_none() {
        eprintln!("skipped: set REXKIT_LIVE=1 to run against Rex");
        return;
    }
    let temp = env::temp_dir().join(format!("rexkit-cli-{}", std::process::id()));
    fs::create_dir_all(&temp).unwrap();
    assert!(rexkit(&temp, &["new", "one"]).status.success());
    let block = temp.join("one");
    assert!(block.join("AGENTS.md").exists());

    let checked = rexkit(&block, &["check"]);
    assert!(checked.status.success(), "{checked:?}");
    let tried = rexkit(&block, &["try", "space", "click:2,2"]);
    let screen = String::from_utf8_lossy(&tried.stdout);
    assert!(screen.contains("clicks: 2"), "{tried:?}");

    let path = block.join("block.lua");
    let source = fs::read_to_string(&path).unwrap();
    let place = source.replace(
        "if event.kind == \"press\" then click(self) end",
        "self.state = { clicks = event.x .. \"x\" .. event.y }",
    );
    fs::write(&path, place).unwrap();
    let tried = rexkit(&block, &["try", "click:3,24"]);
    let screen = String::from_utf8_lossy(&tried.stdout);
    assert!(screen.contains("clicks: 3x24"), "{tried:?}");

    for (from, to, expected) in [
        ("title = \"Click\",", "", "add title"),
        ("create = start,", "create = = start,", "correct the syntax"),
        ("start(self) --", "self.nope.x() --", "draw failed"),
    ] {
        assert!(source.contains(from), "{from}");
        fs::write(&path, source.replacen(from, to, 1)).unwrap();
        let checked = rexkit(&block, &["check"]);
        let errors = String::from_utf8_lossy(&checked.stderr);
        assert!(
            !checked.status.success() && errors.contains(expected),
            "{errors}"
        );
    }
    fs::remove_dir_all(temp).unwrap();
}

/// Tries everything in the kit, with the block `source`. It has to show all of `lines`.
fn try_kit(name: &str, source: &str, steps: &[&str], lines: &[&str]) {
    let temp = env::temp_dir().join(format!("rexkit-{name}-{}", std::process::id()));
    let block = temp.join("kit");
    fs::create_dir_all(&block).unwrap();
    fs::write(block.join("block.lua"), source).unwrap();
    let without = rexkit(&block, &["check"]);
    let error = String::from_utf8_lossy(&without.stderr).into_owned();
    assert!(error.contains("rexkit kit"), "{error}");
    assert!(rexkit(&block, &["kit"]).status.success());
    // With an older copy, all of this has to work with the kit that blocks share.
    let own = if name == "shared" { 1 } else { KIT_VERSION };
    let kit = fs::read_to_string(block.join("rexkit.lua")).unwrap();
    let (this, that) = (KIT_VERSION, own);
    let older = kit.replacen(
        &format!("version = {this} "),
        &format!("version = {that} "),
        1,
    );
    fs::write(block.join("rexkit.lua"), older).unwrap();

    let tried = rexkit(&block, &[&["try"], steps].concat());
    let screen = String::from_utf8_lossy(&tried.stdout).into_owned();
    let always = [
        "kit 11",
        "sound: computer computer off nil nil",
        "stream: one two",
        "again: same",
        "count: 1", // the same answer again isn't news
        "fails: ended -1 true",
        "ends: ended 3 true",
        "hello",
        "heard: block_created",
        "sent: 1 Ping true 0, asked: 42 nil it has no answer",
        "late: it took longer than 1 seconds",
        "failed: 4 no, canceled: never called false",
        // Two seconds of work, and three times what a block can hand over at once.
        "work: 3000006 0 nil, began",
        "image: nil true true this needs the whole path shown",
    ];
    // Rex can't open files in a block on Windows yet, so its own viewer has to. Pictures work.
    let files = if cfg!(windows) {
        [
            "file: viewer.file, viewer.file",
            "with: viewer.file of viewer.file",
            "inside: 4 2",
        ]
    } else {
        [
            "file: kit.block, viewer.file, directory /, yes.csv opened yes.csv 5x8",
            "with: viewer.file of kit.block, viewer.file",
            "inside: 4 2",
        ]
    };
    assert!(!screen.contains('\u{10EEEE}'), "{screen}");
    let says = String::from_utf8_lossy(&tried.stderr).into_owned();
    assert!(
        cfg!(windows) || says.contains("picture:block.png"),
        "{says}"
    );
    for line in always.iter().chain(lines).chain(&files) {
        assert!(screen.contains(line), "{line} isn't in:\n{tried:?}");
    }
    // Windows only lets go of the directory once the background work has stopped.
    let start = std::time::Instant::now();
    while let Err(err) = fs::remove_dir_all(&temp) {
        assert!(start.elapsed().as_secs() < 25, "still in use: {err}");
        std::thread::sleep(std::time::Duration::from_millis(500));
    }
}

#[test]
fn the_lua_kit_keeps_blocks_live() {
    if env::var_os("REXKIT_LIVE").is_none() {
        eprintln!("skipped: set REXKIT_LIVE=1 to run against Rex");
        return;
    }
    let steps = ["wait:6", "w", "k", "o", "wait:7", "s", "f", "i", "wait:2"];
    try_kit("alone", include_str!("kit.lua"), &steps, &["shared: false"]);
}

#[test]
fn the_runtime_keeps_blocks_live_and_follows_agents() {
    if env::var_os("REXKIT_LIVE").is_none() {
        eprintln!("skipped: set REXKIT_LIVE=1 to run against Rex");
        return;
    }
    let source = include_str!("kit.lua")
        .replace("AGENTS = false", "AGENTS = true")
        .replace(
            "  title = \"Kit\",",
            "  title = \"Kit\",\n  requires_runtime = true,",
        );
    // A Windows shell has no `printf` to report a status with.
    if cfg!(windows) {
        let steps = ["wait:6", "w", "k", "o", "wait:7", "s", "f", "i", "wait:2"];
        return try_kit("shared", &source, &steps, &["shared: true"]);
    }
    let steps = [
        "wait:6", "w", "k", "a", "o", "wait:7", "s", "r", "f", "i", "wait:2",
    ];
    let lines = [
        "shared: true, reply: it waits for an answer",
        "agent: fake blocked Ok?",
    ];
    try_kit("shared", &source, &steps, &lines);
}

#[test]
fn the_lua_kit_draws_canvases_and_plays_clips() {
    if env::var_os("REXKIT_LIVE").is_none() {
        eprintln!("skipped: set REXKIT_LIVE=1 to run against Rex");
        return;
    }
    let block = env::temp_dir().join(format!("rexkit-graphics-{}", std::process::id()));
    let block = block.join("graphics");
    fs::create_dir_all(&block).unwrap();
    let tests = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests");
    let mut source = include_str!("graphics.lua").to_owned();
    for (name, file) in [("CLIP_GIF", "clip.gif"), ("CLIP_MP4", "clip.mp4")] {
        let path = tests.join(file).to_str().unwrap().replace('\\', "/");
        source = source.replace(name, &path);
    }
    fs::write(block.join("block.lua"), source).unwrap();
    fs::write(block.join("rexkit.lua"), include_str!("../src/rexkit.lua")).unwrap();
    let file = block.join("shown.png");
    let picture = format!("picture:{}", file.display());
    let mut steps = vec![
        "try",
        "wait:3",
        "f12",
        "wait:2",
        "click:3,2",
        "click:15,2",
        "f12",
        "wait:1",
        "f12",
    ];
    if cfg!(target_os = "macos") {
        steps.extend(["size:60,20", &picture]);
    }
    let tried = rexkit(&block, &steps);
    let screen = String::from_utf8_lossy(&tried.stdout).into_owned();
    // Elsewhere, this needs programs that may not be there, and Windows can't show pictures at all.
    let lines: &[&str] = if cfg!(target_os = "macos") {
        &[
            "canvas: 20 5",
            "size: 160 tall",
            "letters: true",
            "clicked: 116, missed: 1",
            "clip 1: 12 3",
            "clip 2: 12 3",
            "frames: 0 10 12 true",
            "missing: an error",
            "behind: true",
            "backs: #102030 nil nil nil",
        ]
    } else {
        &["canvas: ", "size: 160 tall", "clip 1: "]
    };
    for line in lines {
        assert!(screen.contains(line), "{line} isn't in:\n{tried:?}");
    }
    #[cfg(target_os = "macos")]
    {
        let shown = image::open(&file).unwrap().to_rgb8();
        assert_eq!(shown.dimensions(), (60 * 14, 20 * 28), "{tried:?}");
        assert_eq!(shown[(140, 120)].0, [0x22; 3], "the canvas");
        assert_eq!(shown[(700, 540)].0, [0; 3], "the background");
        // The first letter of "canvas:", in the seventh row.
        let letters = (0..28).flat_map(|y| (0..14).map(move |x| (x, 6 * 28 + y)));
        assert!(letters.into_iter().any(|at| shown[at].0[0] > 150), "text");
    }
    fs::remove_dir_all(block.parent().unwrap()).unwrap();
}

#[test]
fn the_lua_kit_shows_pictures_that_a_program_draws() {
    if env::var_os("REXKIT_LIVE").is_none() || cfg!(windows) {
        eprintln!("skipped: set REXKIT_LIVE=1 to run against Rex, and not on Windows");
        return;
    }
    let temp = env::temp_dir().join(format!("rexkit-stream-{}", std::process::id()));
    let block = temp.join("stream");
    fs::create_dir_all(&block).unwrap();
    for (name, color) in [("red", [255, 0, 0]), ("blue", [0, 0, 255])] {
        let picture = image::RgbImage::from_pixel(140, 140, image::Rgb(color));
        picture.save(temp.join(name).with_extension("png")).unwrap();
    }
    let source = include_str!("stream.lua").replace("FOLDER", temp.to_str().unwrap());
    fs::write(block.join("block.lua"), source).unwrap();
    fs::write(block.join("rexkit.lua"), include_str!("../src/rexkit.lua")).unwrap();
    let shot = |name: &str| format!("picture:{}", temp.join(name).display());
    let (first, second) = (shot("first.png"), shot("second.png"));
    let steps = [
        "try", "wait:1", "r", "wait:1", &first, "b", "wait:1", &second, "m", "wait:4", "h",
        "wait:5", "f12",
    ];
    let tried = rexkit(&block, &steps);
    let screen = String::from_utf8_lossy(&tried.stdout).into_owned();
    for line in ["none: nil loading", "shown: 10 5", "came: 16", "left: 0"] {
        assert!(screen.contains(line), "{line} isn't in:\n{tried:?}");
    }
    #[cfg(target_os = "macos")]
    for (name, color) in [("first.png", [255, 0, 0]), ("second.png", [0, 0, 255])] {
        let shown = image::open(temp.join(name)).unwrap().to_rgb8();
        assert_eq!(shown[(70, 5 * 28 + 70)].0, color, "{name}: {tried:?}");
    }
    fs::remove_dir_all(temp).unwrap();
}

#[test]
fn a_block_uses_its_own_kit_if_the_shared_one_is_older_or_broken() {
    if env::var_os("REXKIT_LIVE").is_none() {
        eprintln!("skipped: set REXKIT_LIVE=1 to run against Rex");
        return;
    }
    let kit = include_str!("../src/rexkit.lua");
    let version = |number: u32| {
        let this = format!("version = {KIT_VERSION} ");
        kit.replacen(&this, &format!("version = {number} "), 1)
    };
    let cases = [
        ("later", version(99), 99),
        ("older", version(2), KIT_VERSION),
        ("broken", version(99) + "\nthis isn't Lua", KIT_VERSION),
        (
            "failing",
            version(99).replacen("local BEAT", "error('no')\nlocal BEAT", 1),
            KIT_VERSION,
        ),
    ];
    for (name, shared, expected) in cases {
        let config = env::temp_dir().join(format!("rexkit-share-{name}-{}", std::process::id()));
        for (path, text) in [
            ("init.lua", "require('mine.rexkit').plugin{ name = 'mine', module = 'mine.block' }".to_owned()),
            ("rexkit/rexkit.lua", shared),
            ("mine/rexkit.lua", kit.to_owned()),
            (
                "mine/block.lua",
                format!(
                    "local kit = require('mine.rexkit')\n\
                     if kit.version ~= {expected} then error('it has ' .. kit.version) end\n\
                     kit.block{{ name = 'a.b.c', title = 't', description = 'd',\n\
                     drags = function() end, draw = function(_, frame) frame:print(1, 1, 'x') end }}"
                ),
            ),
        ] {
            fs::create_dir_all(config.join(path).parent().unwrap()).unwrap();
            fs::write(config.join(path), text).unwrap();
        }
        let checked = rexkit(
            &config,
            &["check", "--config", config.to_str().unwrap(), "a.b.c"],
        );
        assert!(checked.status.success(), "{name}: {checked:?}");
        fs::remove_dir_all(config).unwrap();
    }
}

#[test]
fn checks_any_plugin() {
    if env::var_os("REXKIT_LIVE").is_none() {
        eprintln!("skipped: set REXKIT_LIVE=1 to run against Rex");
        return;
    }
    // A plugin with its own init.lua.
    let config = env::temp_dir().join(format!("rexkit-own-{}", std::process::id()));
    fs::create_dir_all(config.join("mine")).unwrap();
    fs::write(
        config.join("init.lua"),
        "rex.plugin{ name = \"mine\", module = \"mine.pane\" }",
    )
    .unwrap();
    let pane = "rex.block_type{ name = \"a.b.pane\", title = \"t\", description = \"d\", \
                draw = function(self, frame) frame:print(1, 1, \"x\") end }";
    fs::write(config.join("mine/pane.lua"), pane).unwrap();
    let dir = config.to_str().unwrap();
    let checked = rexkit(&config, &["check", "--config", dir, "a.b.pane"]);
    assert!(checked.status.success(), "{checked:?}");
    let options = ["check", "--config", dir, "--options", "{}", "a.b.pane"];
    assert!(rexkit(&config, &options).status.success());
    assert!(
        rexkit(&config, &["check", "--config", dir, "--load", "a.b.pane"])
            .status
            .success()
    );
    let missing = rexkit(&config, &["check", "--config", dir, "a.b.other"]);
    assert!(!missing.status.success(), "{missing:?}");
    fs::remove_dir_all(config).unwrap();
}

/// Draws the names in `NAMES` that Rex doesn't have.
const PROBE: &str = r#"
local function check(self, frame)
  local field, view = rex.tui.field{ text = "" }, rex.tui.text_view{ text = "" }
  local things = {
    rex = rex, Block = self, Timer = self:after(9, function() end), Frame = frame,
    List = frame:list{ items = { "a" } }, Field = field, TextView = view, Process = self.cache.process,
  }
  local missing = {}
  for name in NAMES:gmatch("%S+") do
    local at = things
    for part in name:gmatch("[^.:]+") do
      local ok, value = pcall(function() return at[part] end)
      at = ok and value or nil
      if not at then missing[#missing + 1] = name break end
    end
  end
  return #missing == 0 and "nothing is missing" or table.concat(missing, " ")
end
rex.block_type{
  name = "local.probe.block", title = "Probe", description = "Probe.",
  create = function(self) self.cache.process = rex.exec.start(PROGRAM) end,
  draw = function(self, frame)
    self.cache.result = self.cache.result or check(self, frame)
    frame:print(1, 3, self.cache.result)
  end,
}
"#;

#[test]
fn rex_has_every_function_in_the_hints() {
    if env::var_os("REXKIT_LIVE").is_none() {
        eprintln!("skipped: set REXKIT_LIVE=1 to run against Rex");
        return;
    }
    let names: Vec<&str> = include_str!("../src/hints.lua")
        .lines()
        .filter_map(|line| line.strip_prefix("function ")?.split('(').next())
        // The kit has its own test, and only the configuration can load plugins.
        .filter(|name| {
            !name.starts_with("kit.") && !name.starts_with("Canvas:") && *name != "rex.plugin"
        })
        .collect();
    assert!(names.len() > 60, "{names:?}");
    let block = env::temp_dir().join(format!("rexkit-probe-{}", std::process::id()));
    fs::create_dir_all(&block).unwrap();
    let program = if cfg!(windows) {
        "{ 'cmd', '/c', 'exit' }"
    } else {
        "{ 'true' }"
    };
    let names = names.join(" ");
    let source = format!("local NAMES, PROGRAM = {names:?}, {program}\n{PROBE}");
    fs::write(block.join("block.lua"), source).unwrap();
    let tried = rexkit(&block, &["try"]);
    let screen = String::from_utf8_lossy(&tried.stdout);
    assert!(screen.contains("nothing is missing"), "{tried:?}");
    fs::remove_dir_all(block).unwrap();
}

/// The tests of the block in `parts.lua`, by name.
const PARTS: [(&str, &str); 5] = [
    (
        "parts",
        "see:Kit   (fine)   <One> | Two\nsee:Ring: 42% (a note)\nsee:Stat: 1,204\nsee:Bar: ###------- 3 of 10\n\
         see:Chart: now 2, lowest 1, highest 2.5\nsee:in: now 1000, lowest 3, highest 1000\nsee:- b  bb\n\
         see:Name | Size\nsee:x.txt | 2 KB\nsee:No rows\nsee:[ ] Switch\nsee:Input: _\nsee:Drawn\nsee:80 by 24\n\
         see:[ Count ]   (Never)   count 0 of version 3\nsize:50,60\nsee:50 by 60\nlook:phone\nlook:phone\n",
    ),
    (
        "keys",
        "# The tabs, and then the button.\ntab\nright\nsee:One | <Two>\nright\ntab\nenter\nspace\nsee:count 2 of\n\
         down\ndown\nsee:> b  bb\nend\nsee:> c\nup\nsee:> b\nshift+tab\ntab\ntab\nenter\nsee:opened b\n\
         tab\nenter\nsee:[x] Switch\ntab\nenter\ntext:hey\nenter\nsee:Input: hey_\n",
    ),
    (
        "samples",
        "see:load nil\nlive:load:three: 3\\nlines\nsee:load three: 3\nlive:load:{\"error\":\"no luck\"}\nsee:load no luck\n\
         live:load:@load.tsv\nsee:load from a file\nmiss:real\n",
    ),
    (
        "settings",
        "see:loud false, every 5, by name, told nil\n,\nsee:Kit settings   [ Done ]\nsee:<Name> | Date\n\
         tab\ntab\nenter\nsee:[x] Loud\ntab\ntab\nenter\nsee:6 s   (+)\ntab\nright\nsee:Name | <Date>\n\
         tab\nenter\ntext:/tmp\nenter\nsee:Folder: /tmp_\nesc\nsee:loud true, every 6, by date, told date\n",
    ),
    (
        "saved",
        "o\nsee:count 40 of version 3\ns\nsee:count 7 of version 3\n",
    ),
];

#[test]
fn a_block_has_parts_settings_saved_data_and_tests() {
    if env::var_os("REXKIT_LIVE").is_none() {
        eprintln!("skipped: set REXKIT_LIVE=1 to run against Rex");
        return;
    }
    let temp = env::temp_dir().join(format!("rexkit-parts-{}", std::process::id()));
    let block = temp.join("kit");
    fs::create_dir_all(block.join("tests")).unwrap();
    fs::write(block.join("block.lua"), include_str!("parts.lua")).unwrap();
    assert!(rexkit(&block, &["kit"]).status.success());
    for (name, steps) in PARTS {
        fs::write(block.join(format!("tests/{name}.txt")), steps).unwrap();
    }
    fs::write(block.join("tests/load.tsv"), "from a file").unwrap();
    let tested = rexkit(&block, &["test"]);
    let says = String::from_utf8_lossy(&tested.stdout).into_owned();
    assert!(
        tested.status.success() && says.contains("All 5 passed."),
        "{says}{}",
        String::from_utf8_lossy(&tested.stderr)
    );

    // What fails has to say so. The picture is of a block that has changed since.
    let source = include_str!("parts.lua").replace("\"1,204\"", "\"9,999\"");
    fs::write(block.join("block.lua"), source).unwrap();
    fs::write(block.join("tests/parts.txt"), "size:50,60\nlook:phone\n").unwrap();
    fs::write(
        block.join("tests/saved.txt"),
        "see:count 0\nsee:nothing like it\n",
    )
    .unwrap();
    // Data that can't be read stays, and nothing touches it.
    let broken =
        "b\nsee:can't read its saved data\nsee:bad luck\nmiss:Count\ntab\nenter\nsee:bad luck\n";
    fs::write(block.join("tests/broken.txt"), broken).unwrap();
    let failed = rexkit(&block, &["test", "parts", "saved", "broken"]);
    let says = String::from_utf8_lossy(&failed.stdout).into_owned();
    assert!(
        !failed.status.success() && says.contains("tests/saved.txt:2: the block doesn't show"),
        "{says}"
    );
    assert!(
        says.contains("RexKit can't upgrade the saved data"),
        "{says}"
    );
    assert!(!says.contains("tests/broken.txt:"), "{says}");
    if cfg!(unix) {
        assert!(says.contains("it looks different"), "{says}");
        let accepted = rexkit(&block, &["test", "--accept", "parts"]);
        assert!(accepted.status.success(), "{accepted:?}");
        assert!(rexkit(&block, &["test", "parts"]).status.success());
        for name in ["saved", "keys", "samples", "settings", "broken"] {
            fs::remove_file(block.join(format!("tests/{name}.txt"))).unwrap();
        }
        assert!(rexkit(&block, &["preview"]).status.success());
        let made = block.join(".rexkit/preview");
        for file in ["index.html", "parts-pane.png", "parts-phone.png"] {
            assert!(made.join(file).exists(), "{file}");
        }
    }
    fs::remove_dir_all(temp).unwrap();
}

/// A block that reads from this computer, from another one, and from one that isn't there.
#[cfg(unix)]
const HOSTS: &str = r#"
local kit = require("block_kit.rexkit")
kit.block{
  name = "local.kit.block", title = "Kit", description = "Hosts.",
  create = function() rex.call("hosts.put", { host = { label = "studio", endpoints = { "ENDPOINT" } } }) end,
  live = {
    all = { command = { "/bin/sh", "-c", "echo $WHO $((40 + 2))" }, env = { WHO = "me" }, every = 1, host = true },
    gone = { command = { "true" }, every = 1, host = "gone" },
    wrong = { command = { "true" }, host = "studio" },
  },
  on_live = function(self, key, data)
    self.cache[key .. (data.host or "")] = data.error or data.text .. data.code
    self:redraw()
  end,
  draw = function(self, frame)
    for i, key in ipairs{ "all", "allstudio", "gonegone", "wrongstudio" } do
      frame:print(1, i, key .. ": " .. tostring(self.cache[key]))
    end
  end,
}"#;

#[cfg(unix)]
#[test]
fn a_block_reads_from_other_computers() {
    if env::var_os("REXKIT_LIVE").is_none() {
        eprintln!("skipped: set REXKIT_LIVE=1 to run against Rex");
        return;
    }
    // The name of a socket has to be short.
    let temp = std::path::PathBuf::from(format!("/tmp/rexkit-host-{}", std::process::id()));
    let block = temp.join("kit");
    fs::create_dir_all(&block).unwrap();
    fs::write(temp.join("init.lua"), "").unwrap();
    let endpoint = format!("unix://{}/s", temp.display());
    let rex = env::var_os("REX_BIN").unwrap_or_else(|| "rex".into());
    let server = Command::new(&rex)
        .args(["server", "run", "--restore=false", "--listen", &endpoint])
        .arg("--state-dir")
        .arg(temp.join("state"))
        .arg("--config")
        .arg(temp.join("init.lua"))
        .env("REX_SERVER", &endpoint)
        .env_remove("REX_BLOCK")
        .env_remove("REX_SESSION")
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let _server = Server(server, temp);
    let layout = r#"{"initial_windows":[{"layout":{"block":{"flavor":"com.superlogical.terminal.shell"}}}]}"#;
    let opened = (0..50).any(|_| {
        sleep(Duration::from_millis(100));
        Command::new(&rex)
            .args(["--autostart=false", "-S", &endpoint])
            .args(["api", "call", "session.create", layout])
            .env_remove("REX_BLOCK")
            .env_remove("REX_SESSION")
            .output()
            .unwrap()
            .status
            .success()
    });
    assert!(opened, "the other Rex didn't start");
    fs::write(
        block.join("block.lua"),
        HOSTS.replace("ENDPOINT", &endpoint),
    )
    .unwrap();
    assert!(rexkit(&block, &["kit"]).status.success());
    let tried = rexkit(&block, &["try", "wait:12", "f12"]);
    let screen = String::from_utf8_lossy(&tried.stdout).into_owned();
    for line in [
        "all: me 42",
        "allstudio: me 420",
        "gonegone: gone: no host has this name",
        "wrongstudio: can't start background work: a source with `host` needs",
    ] {
        assert!(screen.contains(line), "{line}: {tried:?}");
    }
}

/// Stops the server and removes its files, also when the test fails.
struct Server(Child, std::path::PathBuf);

impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
        let _ = fs::remove_dir_all(&self.1);
    }
}

#[test]
fn a_packed_block_can_be_added() {
    if env::var_os("REXKIT_LIVE").is_none() {
        eprintln!("skipped: set REXKIT_LIVE=1 to run against Rex");
        return;
    }
    let base = if cfg!(windows) {
        env::temp_dir()
    } else {
        "/tmp".into()
    };
    let temp = base.join(format!("rexkit-add-{}", std::process::id()));
    let endpoint = if cfg!(windows) {
        format!("npipe:////./pipe/rexkit-add-{}", std::process::id())
    } else {
        format!("unix://{}/s", temp.display())
    };
    let config = temp.join("config/init.lua");
    fs::create_dir_all(temp.join("config")).unwrap();
    fs::write(&config, "").unwrap();
    let rex = || Command::new(env::var_os("REX_BIN").unwrap_or_else(|| "rex".into()));
    let server = rex()
        .args(["server", "run", "--restore=false", "--listen", &endpoint])
        .arg("--state-dir")
        .arg(temp.join("state"))
        .arg("--config")
        .arg(&config)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let _server = Server(server, temp.clone());
    // Everything stays in the temporary directory, and away from the user's Rex.
    let rexkit = |dir: &Path, args: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_rexkit"))
            .args(args)
            .current_dir(dir)
            .env("REX_CONFIG", &config)
            .env("REX_SERVER", &endpoint)
            .env("XDG_DATA_HOME", temp.join("data"))
            .env("LOCALAPPDATA", temp.join("data"))
            .env_remove("REX_BLOCK")
            .env_remove("REX_SESSION")
            .output()
            .unwrap()
    };
    for _ in 0..100 {
        let types = rex()
            .args(["block", "types"])
            .env("REX_SERVER", &endpoint)
            .output()
            .unwrap();
        if types.status.success() {
            break;
        }
        sleep(Duration::from_millis(100));
    }

    assert!(rexkit(&temp, &["new", "one", "--lua"]).status.success());
    let block = temp.join("one");
    let packed = rexkit(&block, &["pack"]);
    assert!(packed.status.success(), "{packed:?}");
    let listed = Command::new("tar")
        .args(["-tzf", "one-any.tar.gz"])
        .current_dir(block.join("dist"))
        .output()
        .unwrap();
    let files = String::from_utf8_lossy(&listed.stdout);
    let files: Vec<_> = files.lines().collect();
    assert_eq!(files, ["block.lua", "rexkit.lua", "init.lua"]);
    let added = rexkit(&temp, &["add", "one/dist", "one"]);
    assert!(added.status.success(), "{added:?}");
    let shown = String::from_utf8_lossy(&added.stdout);
    assert!(shown.contains("rex block new local.one.block"), "{shown}");

    let archive = block.join("dist/one-any.tar.gz");
    fs::write(&archive, "changed").unwrap();
    let added = rexkit(&temp, &["add", "one/dist", "one"]);
    let errors = String::from_utf8_lossy(&added.stderr);
    assert!(errors.contains("doesn't match its checksum"), "{errors}");
    let added = rexkit(&temp, &["add", "one/dist", "two"]);
    let errors = String::from_utf8_lossy(&added.stderr);
    assert!(errors.contains("has no download for"), "{errors}");
}

#[cfg(unix)]
#[test]
fn a_shell_works_as_usual_on_a_wallpaper() {
    if env::var_os("REXKIT_LIVE").is_none() {
        eprintln!("skipped: set REXKIT_LIVE=1 to run against Rex");
        return;
    }
    let temp = Path::new("/tmp").join(format!("rexkit-wall-{}", std::process::id()));
    fs::create_dir_all(temp.join("tmp")).unwrap();
    fs::write(temp.join("init.lua"), "").unwrap();
    let endpoint = format!("unix://{}/s", temp.display());
    let command = || {
        let mut command = Command::new(env::var_os("REX_BIN").unwrap_or_else(|| "rex".into()));
        command
            .env("REX_SERVER", &endpoint)
            .env("TMPDIR", temp.join("tmp"))
            .env_remove("REX_BLOCK")
            .env_remove("REX_SESSION")
            .stdin(Stdio::null());
        command
    };
    let server = command()
        .args(["server", "run", "--restore=false", "--listen", &endpoint])
        .arg("--state-dir")
        .arg(temp.join("state"))
        .arg("--config")
        .arg(temp.join("init.lua"))
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let _server = Server(server, temp.clone());
    let rex = |args: &[&str]| {
        let output = command().args(args).output().unwrap();
        String::from_utf8_lossy(&output.stdout).into_owned()
    };
    let until = |what: &str, done: &dyn Fn() -> bool| {
        for _ in 0..100 {
            if done() {
                return;
            }
            sleep(Duration::from_millis(100));
        }
        panic!("not in time: {what}");
    };
    until("server", &|| {
        command()
            .args(["new", "wall"])
            .output()
            .unwrap()
            .status
            .success()
    });
    let picture = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/wallpaper.png");
    let run = [
        "window",
        "new",
        "-s",
        "wall",
        "picture",
        "--shell=none",
        "--",
        env!("CARGO_BIN_EXE_rexkit"),
        "wallpaper",
        picture.to_str().unwrap(),
        "--",
        "/bin/sh",
    ];
    rex(&run);
    let block = || {
        let blocks = rex(&["block", "list", "-s", "wall"]);
        let line = blocks
            .lines()
            .find(|line| line.starts_with('2'))
            .unwrap_or("");
        line.split_whitespace().nth(1).unwrap_or("").to_owned()
    };
    until("block", &|| !block().is_empty());
    let block = block();
    let screen = || rex(&["capture", "-b", &block]);
    let has_picture = || {
        let all = rex(&[
            "api",
            "call",
            "server.diagnostics",
            r#"{"include":["terminals"]}"#,
        ]);
        // Rex 1.1.0-preview.4 can't tell yet.
        !all.contains('{')
            || all.split("\"image_bytes\":").skip(1).any(|rest| {
                rest.trim_start()
                    .starts_with(|c: char| ('1'..='9').contains(&c))
            })
    };
    let enter = |line: &str| {
        rex(&["send", "-b", &block, line]);
        rex(&["send-key", "-b", &block, "enter"]);
    };
    until("picture", &has_picture);
    // The typed line has `$`, so this is only in the answer.
    enter("[ -t 0 ] && echo terminal $((40 + 2))");
    until("answer", &|| screen().contains("terminal 42"));
    enter("clear; seq 300; echo done $((1 + 1))");
    until("scrolled", &|| screen().contains("done 2"));
    until("picture after clearing", &has_picture);
    enter("exit");
    until("its files are gone", &|| {
        fs::read_dir(temp.join("tmp")).is_ok_and(|files| {
            !files
                .filter_map(std::result::Result::ok)
                .any(|file| file.file_name().to_string_lossy().contains("wallpaper"))
        })
    });
}

/// The tests of the block in `more.lua`, by name. What isn't wide or tall enough goes on below, so they
/// give it the size of a tall pane.
const MORE: [(&str, &str); 7] = [
    (
        "menus",
        "see:[ File v ]   [ Choose v ]   [ Dialog ]   a row   in a row\ntab\nenter\nsee:- Open  o\nsee:- Gone (off)\n\
         # Not on the line, and not on the one that is off.\ndown\ndown\nsee:> Delete\nenter\nsee:said: menu 4\nmiss:Gone\n\
         tab\nsee:(A color you like)\nenter\ntext:g\nsee:> Green\nenter\nsee:[ Green v ]\nsee:said: color 2,Green\n\
         press:Green\npress:Blue\nsee:[ Blue v ]\npress:File\npress:Open\nsee:said: menu 1\n",
    ),
    (
        "dialogs",
        "press:Dialog\nsee:== Sure? ==\nsee:This deletes 3 files.\nesc\nmiss:Sure?\npress:Dialog\nsee:Sure?\n\
         # What is below doesn't get the keys.\nenter\nsee:said: removed\nmiss:Sure?\n\
         press:Dialog\ntab\ntab\nspace\nmiss:Sure?\n",
    ),
    (
        "sliders and lists",
        "see:Volume: ====o------ 40 %\ntab\ntab\ntab\ntab\nright\nsee:45 %\nhome\nsee:Volume: o---------- 0 %\nend\nsee:said: done 100\n\
         tab\ndown\nsee:> a\nalt+down\nsee:said: moved 1,2\nalt+down\nsee:said: moved 2,3\nsee:> a\n\
         shift+f10\nsee:- Copy\ndown\nenter\nsee:said: row 1,Copy\n",
    ),
    (
        "typing",
        "see:| type here\nx\nsee:said: pressed x\npress:Notes\ntext:hix\nsee:| hix_\nenter\ntext:there\nctrl+enter\nsee:said: submit hix\n\
         left\nbackspace\nsee:| the_e\npaste:XY\nsee:| theXY_e\nup\nend\nsee:| hix_\nctrl+u\nsee:| _\ntext:a bc d\nalt+left\nalt+left\n\
         see:| a _bc d\nctrl+k\nsee:| a _\nesc\nx\nsee:said: pressed x\n",
    ),
    (
        "markdown",
        "see:Hello\nsee:Some bold, it and a*b, a_b_c, a link (https://a.b).\nsee:- one\nsee:[x] two\nsee:> said\nsee:    local x = 1\n\
         see:a | b\nsee:1 | 2\nsee:---\npress:a link\nsee:said: link https://a.b\n",
    ),
    (
        "talking",
        "ctrl+p\nanswer:Red\nsee:said: asked r\nctrl+p\nanswer:Blue\nsee:said: asked Blue\nctrl+p\nanswer:\nsee:said: asked nil,cancelled\n\
         ctrl+l\nanswer:hello there\nsee:said: heard hello there\nctrl+s\nsee:said: spoke\n",
    ),
    (
        "mouse",
        "see:Drop here\ndrag:8,11,8,17\nsee:said: moved 1,3\nright:8,11\nsee:- Copy\nsee:> b\npress:Remove\nsee:said: row 2,Remove\n\
         drag:8,18,45,18\nsee:said: dropped ticket 7\ndrag:24,8,50,8\nsee:said: done 85\nclick:8,11\nsee:> b\n",
    ),
];

/// In a program that says what it gets, and ends.
const SHELL_TEST: &str = "see:green ready\npress:Shell\nsee:(ctrl+] to leave)\ntext:ab\nenter\nsee:got ab\npaste:cd\nenter\n\
     see:got cd\nctrl+]\nmiss:to leave\npress:Shell\ntext:bye\nenter\nsee:It ended with 3\nsee:said: exit 3\n";

#[test]
fn parts_open_and_are_typed_in_and_dragged() {
    if env::var_os("REXKIT_LIVE").is_none() {
        eprintln!("skipped: set REXKIT_LIVE=1 to run against Rex");
        return;
    }
    let temp = env::temp_dir().join(format!("rexkit-more-{}", std::process::id()));
    let block = temp.join("kit");
    fs::create_dir_all(block.join("tests")).unwrap();
    let shell = if cfg!(windows) {
        "nil"
    } else {
        "{ '/bin/sh', '-c', [[printf '\\033[32mgreen\\033[0m ready\\n'; \
         while read -r a; do [ \"$a\" = bye ] && exit 3; echo \"got $a\"; done]] }"
    };
    let source = include_str!("more.lua");
    fs::write(
        block.join("block.lua"),
        format!("local SHELL = {shell}\n{source}"),
    )
    .unwrap();
    assert!(rexkit(&block, &["kit"]).status.success());
    for (name, steps) in MORE {
        // Without pictures, each line is one row, so the mouse has other places to go.
        if name != "mouse" || cfg!(unix) {
            let steps = format!("size:60,70\n{steps}");
            fs::write(block.join(format!("tests/{name}.txt")), steps).unwrap();
        }
    }
    if cfg!(unix) {
        let steps = format!("size:60,70\n{SHELL_TEST}");
        fs::write(block.join("tests/terminal.txt"), steps).unwrap();
    } else {
        // `Drag me` onto `Drop here`, and the first row of the list to the third.
        let steps = "size:60,70\nsee:Drop here\ndrag:3,4,3,6\nsee:said: moved 1,3\ndrag:4,7,4,8\nsee:said: dropped ticket 7\n\
                     right:3,4\nsee:- Copy\nsee:> b\n";
        fs::write(block.join("tests/lines.txt"), steps).unwrap();
    }
    let tested = rexkit(&block, &["test"]);
    let says = String::from_utf8_lossy(&tested.stdout).into_owned();
    assert!(
        tested.status.success(),
        "{says}{}",
        String::from_utf8_lossy(&tested.stderr)
    );
    fs::remove_dir_all(temp).unwrap();
}

#[test]
fn dev_keeps_the_last_version_that_works() {
    if env::var_os("REXKIT_LIVE").is_none() {
        eprintln!("skipped: set REXKIT_LIVE=1 to run against Rex");
        return;
    }
    let base = if cfg!(windows) {
        env::temp_dir()
    } else {
        "/tmp".into()
    };
    let temp = base.join(format!("rexkit-dev-{}", std::process::id()));
    let endpoint = if cfg!(windows) {
        format!("npipe:////./pipe/rexkit-dev-{}", std::process::id())
    } else {
        format!("unix://{}/s", temp.display())
    };
    let config = temp.join("config/init.lua");
    fs::create_dir_all(temp.join("config")).unwrap();
    fs::write(&config, "").unwrap();
    let command = |program: &std::ffi::OsStr| {
        let mut command = Command::new(program);
        command
            .env("REX_CONFIG", &config)
            .env("REX_SERVER", &endpoint)
            .env_remove("REX_BLOCK")
            .env_remove("REX_SESSION")
            .stdin(Stdio::null());
        command
    };
    let program = env::var_os("REX_BIN").unwrap_or_else(|| "rex".into());
    let server = command(&program)
        .args(["server", "run", "--restore=false", "--listen", &endpoint])
        .arg("--state-dir")
        .arg(temp.join("state"))
        .arg("--config")
        .arg(&config)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let _server = Server(server, temp.clone());
    let layout = r#"{"initial_windows":[{"layout":{"block":{"flavor":"com.superlogical.terminal.shell"}}}]}"#;
    let until = |what: &str, done: &dyn Fn() -> bool| {
        for _ in 0..200 {
            if done() {
                return;
            }
            sleep(Duration::from_millis(100));
        }
        panic!("not in time: {what}");
    };
    until("server", &|| {
        let made = command(&program)
            .args(["--autostart=false", "api", "call", "session.create", layout])
            .output();
        made.unwrap().status.success()
    });
    assert!(rexkit(&temp, &["new", "one"]).status.success());
    let block = temp.join("one");
    let said = temp.join("said");
    let out = fs::File::create(&said).unwrap();
    let dev = command(env!("CARGO_BIN_EXE_rexkit").as_ref())
        .args(["dev", "--test"])
        .current_dir(&block)
        .stdout(out.try_clone().unwrap())
        .stderr(out)
        .spawn()
        .unwrap();
    // Before the server, whose directory it's in.
    let _dev = Server(dev, temp.join("none"));
    let says = |text: &str| fs::read_to_string(&said).unwrap().contains(text);
    until("opened", &|| says("All 1 passed."));

    let path = block.join("block.lua");
    let installed = temp.join("config/block_one/block.lua");
    let source = fs::read_to_string(&path).unwrap();
    assert_eq!(fs::read_to_string(&installed).unwrap(), source);
    fs::write(
        &path,
        source.replacen("create = start,", "create = = start,", 1),
    )
    .unwrap();
    until("kept", &|| says("Kept the last version that works."));
    assert!(says("correct the syntax"));
    assert_eq!(fs::read_to_string(&installed).unwrap(), source);

    let better = source.replacen("title = \"", "title = \"Better ", 1);
    fs::write(&path, &better).unwrap();
    until("reloaded", &|| says("Reloaded."));
    assert_eq!(fs::read_to_string(&installed).unwrap(), better);
}

#[test]
fn a_block_asks_and_listens() {
    if env::var_os("REXKIT_LIVE").is_none() {
        eprintln!("skipped: set REXKIT_LIVE=1 to run against Rex");
        return;
    }
    let temp = env::temp_dir().join(format!("rexkit-talk-{}", std::process::id()));
    let block = temp.join("kit");
    fs::create_dir_all(&block).unwrap();
    let file = block.join("said.wav");
    if cfg!(target_os = "macos") {
        let made = Command::new("/usr/bin/say")
            .args(["--data-format=LEI16@16000", "-o"])
            .args([file.as_os_str(), "Good morning".as_ref()])
            .status();
        assert!(made.unwrap().success());
    } else {
        fs::write(&file, "").unwrap();
    }
    let source = include_str!("talk.lua");
    fs::write(
        block.join("block.lua"),
        format!("local FILE = {:?}\n{source}", file.to_str().unwrap()),
    )
    .unwrap();
    assert!(rexkit(&block, &["kit"]).status.success());
    // The first time, macOS has to build the program that listens.
    let wait = if cfg!(target_os = "macos") {
        "wait:14"
    } else {
        "wait:6"
    };
    let tried = rexkit(&block, &["try", "s", "a", "l", wait, "f12"]);
    let screen = String::from_utf8_lossy(&tried.stdout).into_owned();
    let heard = if cfg!(target_os = "macos") {
        "heard: Good morning"
    } else if cfg!(windows) {
        "heard: nil listening doesn't work on Windows yet"
    } else {
        "heard: Hello from said.wav in en-US nil"
    };
    for line in [
        "say: computer true",
        "spoke: nil",
        "asked: nil no_client",
        "typed: nil no_client",
        heard,
    ] {
        assert!(screen.contains(line), "{line} isn't in:\n{tried:?}");
    }
    fs::remove_dir_all(temp).unwrap();
}
