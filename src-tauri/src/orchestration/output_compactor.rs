use std::collections::HashMap;

/// How a tool writes its failures. Chosen from the gate's command.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LogProfile {
    Cargo,
    NodeTs,
    Godot,
    Generic,
}

impl LogProfile {
    pub fn detect(command: &str) -> Self {
        let command = command.to_lowercase();
        let has = |words: &[&str]| words.iter().any(|word| command.contains(word));
        if has(&["cargo"]) {
            return Self::Cargo;
        }
        if has(&["godot"]) {
            return Self::Godot;
        }
        if has(&[
            "pnpm", "npm", "yarn", "tsc", "vitest", "jest", "eslint", "node ",
        ]) {
            return Self::NodeTs;
        }
        Self::Generic
    }
}

#[derive(Debug, Clone)]
pub struct CompactOptions {
    pub profile: LogProfile,
    pub max_bytes: usize,
    pub tail_fallback_lines: usize,
}

impl CompactOptions {
    pub fn new(profile: LogProfile) -> Self {
        Self {
            profile,
            max_bytes: 8_192,
            tail_fallback_lines: 40,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompactedOutput {
    /// What goes to the agent's turn.
    pub summary: String,
    pub raw_bytes: usize,
    pub compacted_bytes: usize,
    pub truncated: bool,
}

/// Shrinks the output of a gate to what the agent needs to fix it: a line when it passed, the
/// failure blocks, without repeats, when it did not. The whole output stays in `full_log_path`.
pub fn compact_gate_output(
    exit_code: i32,
    duration_ms: u64,
    stdout: &str,
    stderr: &str,
    options: &CompactOptions,
    full_log_path: Option<&str>,
) -> CompactedOutput {
    let raw_bytes = stdout.len() + stderr.len();
    let text = clean(&format!("{stdout}\n{stderr}"));
    let lines: Vec<&str> = text.lines().collect();

    if exit_code == 0 {
        let mut summary = format!("PASS ({duration_ms}ms)");
        if let Some(line) = pass_summary(&lines, options.profile) {
            summary.push('\n');
            summary.push_str(&line);
        }
        return finish(summary, raw_bytes, false);
    }

    let blocks = failure_blocks(&lines, options);
    let body = render_blocks(&blocks);
    let header = format!("FAIL (exit code {exit_code}, {duration_ms}ms)");
    let footer = full_log_path
        .map(|path| format!("\nFull log: {path}"))
        .unwrap_or_default();
    let room = options
        .max_bytes
        .saturating_sub(header.len() + footer.len() + 1);
    let (body, truncated) = cut_at_line(&body, room);
    let mut summary = format!("{header}\n{body}");
    summary.push_str(&footer);
    finish(summary, raw_bytes, truncated)
}

fn finish(summary: String, raw_bytes: usize, truncated: bool) -> CompactedOutput {
    CompactedOutput {
        compacted_bytes: summary.len(),
        summary,
        raw_bytes,
        truncated,
    }
}

/// Removes color and cursor sequences, and keeps of each progress line only what was written last.
fn clean(text: &str) -> String {
    let text = strip_escapes(text).replace("\r\n", "\n");
    text.split('\n')
        .map(|line| {
            line.rsplit('\r')
                .find(|part| !part.is_empty())
                .unwrap_or("")
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn strip_escapes(text: &str) -> String {
    let mut clean = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    while let Some(character) = chars.next() {
        if character != '\u{1b}' {
            clean.push(character);
            continue;
        }
        match chars.next() {
            // CSI: parameters, then a final byte from `@` to `~`.
            Some('[') => {
                for next in chars.by_ref() {
                    if ('@'..='~').contains(&next) {
                        break;
                    }
                }
            }
            // OSC: up to the bell or the string terminator.
            Some(']') => {
                while let Some(next) = chars.next() {
                    if next == '\u{7}' || (next == '\u{1b}' && chars.next() == Some('\\')) {
                        break;
                    }
                }
            }
            _ => {}
        }
    }
    clean
}

fn pass_summary(lines: &[&str], profile: LogProfile) -> Option<String> {
    let is_summary = |line: &str| match profile {
        LogProfile::Cargo => line.starts_with("test result:"),
        LogProfile::NodeTs => {
            let line = line.trim_start();
            line.starts_with("Tests ") || line.starts_with("Test Files") || line.contains(" passed")
        }
        LogProfile::Godot => line.contains("passed") || line.contains("Tests:"),
        LogProfile::Generic => false,
    };
    if profile == LogProfile::Cargo {
        return sum_cargo_results(lines);
    }
    let found = lines.iter().rev().find(|line| is_summary(line));
    found
        .or_else(|| lines.iter().rev().find(|line| !line.trim().is_empty()))
        .map(|line| line.trim().to_owned())
}

/// `cargo test` prints one result per test binary; the gate cares about the total.
fn sum_cargo_results(lines: &[&str]) -> Option<String> {
    let (mut passed, mut failed, mut found) = (0_u64, 0_u64, false);
    for line in lines.iter().filter(|line| line.starts_with("test result:")) {
        found = true;
        passed += number_before(line, " passed");
        failed += number_before(line, " failed");
    }
    found.then(|| format!("{passed} passed, {failed} failed"))
}

fn number_before(line: &str, word: &str) -> u64 {
    let Some(end) = line.find(word) else {
        return 0;
    };
    let digits: String = line[..end]
        .chars()
        .rev()
        .take_while(|character| character.is_ascii_digit())
        .collect();
    digits
        .chars()
        .rev()
        .collect::<String>()
        .parse()
        .unwrap_or(0)
}

fn failure_blocks(lines: &[&str], options: &CompactOptions) -> Vec<String> {
    let blocks = match options.profile {
        LogProfile::Cargo => cargo_blocks(lines),
        LogProfile::NodeTs => node_blocks(lines),
        LogProfile::Godot => godot_blocks(lines),
        LogProfile::Generic => Vec::new(),
    };
    if !blocks.is_empty() {
        return blocks;
    }
    let blocks = generic_blocks(lines);
    if !blocks.is_empty() {
        return blocks;
    }
    let start = lines.len().saturating_sub(options.tail_fallback_lines);
    vec![lines[start..].join("\n").trim().to_owned()]
}

/// Compiler diagnostics run up to a blank line; test failures sit between `failures:` and the
/// final `test result:`, which carries the count.
fn cargo_blocks(lines: &[&str]) -> Vec<String> {
    let mut blocks = Vec::new();
    let mut index = 0;
    while index < lines.len() {
        let line = lines[index];
        let is_error = line.starts_with("error") && !line.starts_with("error: test failed");
        if is_error {
            let end = block_end(lines, index);
            blocks.push(lines[index..end].join("\n"));
            index = end;
            continue;
        }
        if line.starts_with("---- ") && line.ends_with(" stdout ----") {
            let end = panic_end(lines, index);
            blocks.push(lines[index..end].join("\n").trim_end().to_owned());
            index = end;
            continue;
        }
        if line.starts_with("test result: FAILED") || line.starts_with("error: test failed") {
            blocks.push(line.to_owned());
        }
        index += 1;
    }
    blocks
}

/// The output of a failed test, up to the next one or the list of failures.
fn panic_end(lines: &[&str], start: usize) -> usize {
    let after = lines[start + 1..]
        .iter()
        .position(|line| line.starts_with("---- ") || line.starts_with("failures:"));
    after.map_or(lines.len(), |offset| start + 1 + offset)
}

/// The first line of the next block, which starts at a blank line followed by a new header.
fn block_end(lines: &[&str], start: usize) -> usize {
    let mut end = start + 1;
    while end < lines.len() {
        let line = lines[end];
        let next_header = line.starts_with("---- ") || line.starts_with("failures:");
        if line.trim().is_empty()
            && lines
                .get(end + 1)
                .is_some_and(|next| !next.starts_with(' '))
        {
            break;
        }
        if next_header {
            break;
        }
        end += 1;
    }
    end
}

fn node_blocks(lines: &[&str]) -> Vec<String> {
    let starts = |line: &str| {
        let line = line.trim_start();
        line.contains("error TS")
            || line.starts_with("FAIL ")
            || line.starts_with("✖")
            || line.starts_with("×")
            || line.starts_with("AssertionError")
            || line.starts_with("Error:")
            || line.starts_with("TypeError:")
            || is_lint_error(line)
    };
    blocks_from_matches(lines, starts, 6)
}

fn is_lint_error(line: &str) -> bool {
    let mut parts = line.split_whitespace();
    let position = parts.next().unwrap_or("");
    parts.next() == Some("error")
        && position.split(':').count() == 2
        && position.split(':').all(|part| part.parse::<u32>().is_ok())
}

fn godot_blocks(lines: &[&str]) -> Vec<String> {
    let starts = |line: &str| {
        line.starts_with("SCRIPT ERROR")
            || line.starts_with("ERROR:")
            || line.starts_with("Parse Error")
            || line.contains("FAILED")
            || line.starts_with("Tests:")
    };
    blocks_from_matches(lines, starts, 3)
}

/// A matching line with the indented lines that explain it (stack frames, `at:` locations).
fn blocks_from_matches(lines: &[&str], starts: impl Fn(&str) -> bool, extra: usize) -> Vec<String> {
    let mut blocks = Vec::new();
    let mut index = 0;
    while index < lines.len() {
        if !starts(lines[index]) {
            index += 1;
            continue;
        }
        let mut end = index + 1;
        while end < lines.len()
            && end - index <= extra
            && lines[end].starts_with([' ', '\t'])
            && !starts(lines[end])
        {
            end += 1;
        }
        blocks.push(lines[index..end].join("\n"));
        index = end;
    }
    blocks
}

fn generic_blocks(lines: &[&str]) -> Vec<String> {
    const CONTEXT: usize = 3;
    let hits: Vec<usize> = lines
        .iter()
        .enumerate()
        .filter(|(_, line)| {
            let line = line.to_lowercase();
            ["error", "fail", "exception"]
                .iter()
                .any(|word| line.contains(word))
        })
        .map(|(index, _)| index)
        .collect();
    let mut blocks: Vec<(usize, usize)> = Vec::new();
    for hit in hits {
        let (start, end) = (
            hit.saturating_sub(CONTEXT),
            (hit + CONTEXT + 1).min(lines.len()),
        );
        match blocks.last_mut() {
            Some(last) if start <= last.1 => last.1 = end,
            _ => blocks.push((start, end)),
        }
    }
    blocks
        .into_iter()
        .map(|(start, end)| lines[start..end].join("\n"))
        .collect()
}

/// Identical blocks, as far as numbers and spacing go, are shown once with how many came.
fn render_blocks(blocks: &[String]) -> String {
    let mut order: Vec<String> = Vec::new();
    let mut seen: HashMap<String, (usize, usize)> = HashMap::new();
    for (index, block) in blocks.iter().enumerate() {
        // Line numbers change the width of the gutter, so spaces are not compared either.
        let key = normalize(block);
        let entry = seen.entry(key.clone()).or_insert_with(|| {
            order.push(key.clone());
            (index, 0)
        });
        entry.1 += 1;
    }
    order
        .iter()
        .map(|key| {
            let (index, count) = seen[key];
            match count {
                1 => blocks[index].clone(),
                count => format!("{}\n(+{} identical)", blocks[index], count - 1),
            }
        })
        .collect::<Vec<_>>()
        .join("\n\n")
}

fn normalize(block: &str) -> String {
    let mut key = String::with_capacity(block.len());
    for word in block.split_whitespace() {
        let mut after_digit = false;
        for character in word.chars() {
            let is_digit = character.is_ascii_digit();
            if !(is_digit && after_digit) {
                key.push(if is_digit { '#' } else { character });
            }
            after_digit = is_digit;
        }
        key.push(' ');
    }
    key
}

/// Cuts at the last whole line that fits, saying so.
fn cut_at_line(text: &str, room: usize) -> (String, bool) {
    if text.len() <= room {
        return (text.to_owned(), false);
    }
    const MARK: &str = "\n… (cut)";
    let mut end = room.saturating_sub(MARK.len()).min(text.len());
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    let kept = match text[..end].rfind('\n') {
        Some(line_end) => &text[..line_end],
        None => &text[..end],
    };
    (format!("{kept}{MARK}"), true)
}
