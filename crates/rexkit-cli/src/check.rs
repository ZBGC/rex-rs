//! Explains why a block doesn't load or work, from what Rex reports in its log.

#![allow(clippy::redundant_pub_crate)] // `unreachable_pub` asks for `pub(crate)`.

use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Problem {
    pub(crate) error: bool,
    pub(crate) message: String,
    pub(crate) fix: Option<&'static str>,
}

impl Problem {
    pub(crate) fn new(error: bool, message: impl Into<String>) -> Self {
        let message = message.into();
        let fix = FIXES
            .iter()
            .find(|(part, _)| message.contains(part))
            .map(|(_, fix)| *fix);
        Self {
            error,
            message,
            fix,
        }
    }
}

impl fmt::Display for Problem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let kind = if self.error { "error" } else { "warning" };
        write!(f, "{kind}: {}", self.message)?;
        if let Some(fix) = self.fix {
            write!(f, "\n  fix: {fix}")?;
        }
        Ok(())
    }
}

/// Part of a message from Rex 1.1.0-preview.4, and what to do about it.
const FIXES: &[(&str, &str)] = &[
    (
        "does not parse",
        "correct the syntax at that line and column. Rex runs Lua 5.1",
    ),
    (
        "needs a title",
        "add title = \"...\" to the method, or remove its keys",
    ),
    (
        "needs another name",
        "rename the method. Rex already gives every block that draws one with this name",
    ),
    (
        "must be a creator name",
        "use a name with at least three parts, such as local.my-block.block",
    ),
    (
        "already offers a creator",
        "change the part of the block's name before its last dot, which each plugin needs to itself",
    ),
    (
        "offers no block creators",
        "call rex.block_type{ ... } when the file loads",
    ),
    (
        "cannot be found",
        "check the module name in rex.plugin, and that the file is beside init.lua",
    ),
    (
        "draw cannot run a command or wait",
        "do that work in self:after(0, fn) or self:every(seconds, fn), keep the result in \
         self.cache, and draw from there",
    ),
    (
        "never receives this event",
        "remove it. Blocks get key, and on.mouse, on.paste and on.focus. Typed text is in \
         event.text of key",
    ),
    (
        "is not supported by this version",
        "check the spelling, or remove it",
    ),
    (
        "has no terminal",
        "add draw = function(self, frame) ... end, so the block has something to show",
    ),
    (
        "failed to start worker",
        "check that the program exists. Plugins only search the system's folders, so use its \
         full path",
    ),
    (
        "syntax error",
        "look at that place, and just before it. Rex's Lua is an older one: for example, it has no \
         //, so write math.floor(a / b)",
    ),
    (
        "worker failed",
        "the program stopped before it answered. Run its tests, and look for a panic above",
    ),
];

/// Finds the problems in a server's log.
pub(crate) fn problems(log: &str) -> Vec<Problem> {
    let mut found: Vec<Problem> = Vec::new();
    let mut lines = log.lines().peekable();
    while let Some(line) = lines.next() {
        if !line.contains("plugin=") {
            continue;
        }
        let message = field(line, "msg");
        let error = field(line, "error");
        let problem = if line.contains("failed to start") {
            // This only repeats the reason that was logged before it, if there was one.
            if found.iter().any(|problem| problem.error) {
                continue;
            }
            // A long reason is in the lines below, after `error=` and with a bar before each.
            let mut below = Vec::new();
            while let Some(next) = lines.next_if(|next| next.starts_with("  ")) {
                below.extend(next.trim_start().strip_prefix('│').map(str::trim));
            }
            let error = error.or_else(|| (!below.is_empty()).then(|| below.join("\n")));
            Problem::new(true, error.unwrap_or_else(|| line.to_owned()))
        } else if line.contains("leaving out a plugin's block creator") {
            Problem::new(true, error.unwrap_or_else(|| line.to_owned()))
        } else if line.contains("level=WARN") || line.contains("level=ERROR") {
            let severe = !line.contains("severity=warning");
            let message = match (message, error) {
                (Some(message), Some(error)) => {
                    let message = message.trim_start_matches("luablock: ");
                    let error = error.split("\nstack traceback").next().unwrap_or("");
                    format!("{message}: {error}")
                }
                (Some(message), None) => {
                    let place = field(line, "source").map(|place| format!("{place}: "));
                    place.unwrap_or_default() + &message
                }
                _ => continue,
            };
            Problem::new(severe, message)
        } else {
            continue;
        };
        if !found.contains(&problem) {
            found.push(problem);
        }
    }
    found
}

/// Reads `name=value` or `name="value"` from a line of the log.
fn field(line: &str, name: &str) -> Option<String> {
    let start = line.find(&format!(" {name}="))? + name.len() + 2;
    let rest = &line[start..];
    if !rest.starts_with('"') {
        return Some(rest.split(' ').next().unwrap_or("").to_owned());
    }
    let mut escaped = false;
    let end = rest[1..].find(|c| {
        let end = c == '"' && !escaped;
        escaped = c == '\\' && !escaped;
        end
    })?;
    // The server is written in Go, whose quoting JSON mostly shares.
    let quoted = &rest[..end + 2];
    Some(serde_json::from_str(quoted).unwrap_or_else(|_| quoted.to_owned()))
}

/// The name of another plugin's block in `sources`, as pairs of a plugin and its Lua, that has the
/// same prefix as `flavor`.
pub(crate) fn clash<'a>(
    flavor: &str,
    sources: &'a [(String, String)],
) -> Option<(&'a str, &'a str)> {
    let prefix = flavor.rsplit_once('.')?.0;
    sources.iter().find_map(|(plugin, source)| {
        let other = crate::lua_flavor(source)?;
        (other.rsplit_once('.')?.0 == prefix).then_some((plugin.as_str(), other))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    // Shortened from the log of Rex 1.1.0-preview.4.
    #[test]
    fn explains_what_rex_logs() {
        let log = r#"2026/12/27 INFO  plugin is up component=server plugin=a
2026/12/27 INFO  level=WARN msg="rex.block_type: block type \"t.a.x\": methods.go: keys describe an action, so the method needs a title too" source=a/block.lua:1 severity=error component=server plugin=a stream=stderr
2026/12/27 WARN  the plugin failed to start plugin=a error="the plugin refused to start: the plugin offers no block creators"
2026/12/27 INFO  level=WARN msg="luablock: callback failed" block_type=t.a.x error="a/block.lua:1: boom\nstack traceback:\n\tx" plugin=a stream=stderr
2026/12/27 INFO  level=WARN msg="rex.block_type: field \"drawing\" is not supported by this version of Rex and was ignored" source=a/block.lua:1 severity=warning plugin=a
"#;
        let found = problems(log);
        assert_eq!(found.len(), 3, "{found:?}");
        assert!(found[0]
            .message
            .starts_with("a/block.lua:1: rex.block_type"));
        assert!(found[0].fix.is_some_and(|fix| fix.contains("title")));
        assert_eq!(found[1].message, "callback failed: a/block.lua:1: boom");
        assert!(!found[2].error);
    }

    #[test]
    fn finds_a_reason_on_the_lines_below() {
        let log = "2026/12/28 WARN  the plugin failed to start component=server plugin=a\n  error=\n  \
                   │ the plugin refused to start: a/block.lua line:26(column:64) near '/':   syntax \
                   error\n2026/12/28 INFO  done plugin=a\n";
        let found = problems(log);
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(found[0].message.contains("line:26"), "{found:?}");
        assert!(found[0].fix.is_some_and(|fix| fix.contains("math.floor")));
    }

    #[test]
    fn finds_a_plugin_with_the_same_prefix() {
        let source = |name: &str| format!("rex.block_type{{\n  name = \"{name}\",\n}}");
        let others = [
            ("one".to_owned(), source("a.b.x")),
            ("two".to_owned(), source("a.c.x")),
        ];
        assert_eq!(clash("a.c.y", &others), Some(("two", "a.c.x")));
        assert_eq!(clash("a.d.y", &others), None);
    }
}
