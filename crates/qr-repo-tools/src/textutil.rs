//! Hand-rolled replacements for the specific regex patterns the Julia
//! sources use. This crate is dependency-free (no `regex` crate), so each
//! helper implements exactly the pattern shape the source uses — `\w+`
//! captures (ASCII word characters: `[A-Za-z0-9_]`), `\b` boundaries and the
//! literal scaffolding around them. They are general within those shapes,
//! not hard-coded to the test fixtures.

/// Is `c` a Julia-regex `\w` character (ASCII word char)?
pub fn is_word_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

/// Count lines containing `needle` case-insensitively — the Julia idiom
/// `count(i -> occursin(needle, lowercase(i)), split(content, "\n"))`.
pub fn count_lines_containing(content: &str, needle: &str) -> usize {
    let needle = needle.to_lowercase();
    content
        .split('\n')
        .filter(|line| line.to_lowercase().contains(&needle))
        .count()
}

/// Replace every occurrence of `pattern` — a literal string containing
/// exactly one `\w+` capture slot written as `{}` — with `replacement`,
/// where `{}` in the replacement is the captured word. The capture is
/// greedy (maximal word run), matching regex `\w+` semantics, and must be
/// non-empty.
pub fn replace_word_pattern(content: &str, pattern: &str, replacement: &str) -> String {
    let (prefix, suffix) = pattern
        .split_once("{}")
        .expect("pattern must contain exactly one {} slot");
    let bytes: Vec<char> = content.chars().collect();
    let prefix_chars: Vec<char> = prefix.chars().collect();
    let suffix_chars: Vec<char> = suffix.chars().collect();
    let mut out = String::new();
    let mut i = 0usize;
    while i < bytes.len() {
        if matches_at(&bytes, i, &prefix_chars) {
            let cap_start = i + prefix_chars.len();
            let mut cap_end = cap_start;
            while cap_end < bytes.len() && is_word_char(bytes[cap_end]) {
                cap_end += 1;
            }
            // Greedy with backtracking like regex `\w+`: try the longest
            // capture first, then shorter, so a suffix starting with a
            // word char (e.g. "_agent_") can still match.
            let mut end_found: Option<usize> = None;
            if cap_end > cap_start {
                let mut cand = cap_end;
                while cand > cap_start {
                    if matches_at(&bytes, cand, &suffix_chars) {
                        end_found = Some(cand);
                        break;
                    }
                    cand -= 1;
                }
            }
            if let Some(end) = end_found {
                let captured: String = bytes[cap_start..end].iter().collect();
                out.push_str(&replacement.replace("{}", &captured));
                i = end + suffix_chars.len();
                continue;
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    out
}

fn matches_at(haystack: &[char], at: usize, needle: &[char]) -> bool {
    if at + needle.len() > haystack.len() {
        return false;
    }
    haystack[at..at + needle.len()] == *needle
}

/// Replace `(\w+)` immediately followed by the literal `tail` with
/// `replacement(capture)` — used for patterns like `(\w+)Agent\b` where a
/// word boundary must follow the tail.
pub fn replace_word_then_literal<F: Fn(&str) -> String>(
    content: &str,
    tail: &str,
    require_boundary_after: bool,
    replacement: F,
) -> String {
    let chars: Vec<char> = content.chars().collect();
    let tail_chars: Vec<char> = tail.chars().collect();
    let mut out = String::new();
    let mut i = 0usize;
    while i < chars.len() {
        if is_word_char(chars[i]) {
            let start = i;
            let mut end = i;
            while end < chars.len() && is_word_char(chars[end]) {
                end += 1;
            }
            let word: String = chars[start..end].iter().collect();
            // Try every split: capture is a prefix of this word run, then the
            // literal tail must follow (possibly consuming the rest of the run).
            let mut replaced = false;
            for split in (1..word.len()).rev() {
                let (capture, rest) = word.split_at(split);
                if rest == tail {
                    let after = end;
                    if !require_boundary_after || after >= chars.len() || !is_word_char(chars[after]) {
                        out.push_str(&replacement(capture));
                        replaced = true;
                    }
                    break;
                }
            }
            if !replaced {
                // Also handle tail extending beyond the word run (non-word chars).
                if matches_at(&chars, end, &tail_chars) && !tail.is_empty() && !is_word_char(tail_chars[0]) {
                    let after = end + tail_chars.len();
                    if !require_boundary_after || after >= chars.len() || !is_word_char(chars[after]) {
                        out.push_str(&replacement(&word));
                        i = after;
                        continue;
                    }
                }
                out.push_str(&word);
            }
            i = end;
            continue;
        }
        out.push(chars[i]);
        i += 1;
    }
    out
}

/// Replace a whole word (regex `\bWORD\b`, optionally case-insensitive)
/// using `replacement(matched_text)`.
pub fn replace_whole_word<F: Fn(&str) -> String>(
    content: &str,
    word: &str,
    case_insensitive: bool,
    replacement: F,
) -> String {
    let chars: Vec<char> = content.chars().collect();
    let mut out = String::new();
    let mut i = 0usize;
    while i < chars.len() {
        if is_word_char(chars[i]) {
            let start = i;
            let mut end = i;
            while end < chars.len() && is_word_char(chars[end]) {
                end += 1;
            }
            let run: String = chars[start..end].iter().collect();
            let is_match = if case_insensitive {
                run.to_lowercase() == word.to_lowercase()
            } else {
                run == word
            };
            if is_match {
                out.push_str(&replacement(&run));
            } else {
                out.push_str(&run);
            }
            i = end;
        } else {
            out.push(chars[i]);
            i += 1;
        }
    }
    out
}

/// Case-preserving agent→programmer mapping from
/// `update_to_programmer.jl`: all-uppercase → "PROGRAMMER", titlecase →
/// "Programmer", otherwise "programmer".
pub fn programmer_case(matched: &str) -> String {
    if matched.chars().all(|c| !c.is_alphabetic() || c.is_uppercase()) && matched.chars().any(|c| c.is_alphabetic()) {
        "PROGRAMMER".to_string()
    } else if matched
        .chars()
        .next()
        .map(|c| c.is_uppercase())
        .unwrap_or(false)
        && matched[matched.char_indices().nth(1).map(|(i, _)| i).unwrap_or(matched.len())..]
            .chars()
            .all(|c| !c.is_alphabetic() || c.is_lowercase())
    {
        "Programmer".to_string()
    } else {
        "programmer".to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn word_pattern_replacement() {
        assert_eq!(
            replace_word_pattern("see [`foo.agent.md`]", "[`{}.agent.md`]", "[`{}.programmer.md`]"),
            "see [`foo.programmer.md`]"
        );
        assert_eq!(
            replace_word_pattern("nothing here", "[`{}.agent.md`]", "[`{}.programmer.md`]"),
            "nothing here"
        );
    }

    #[test]
    fn whole_word_replacement() {
        assert_eq!(
            replace_whole_word("the agent and Agent AGENT agents", "agent", true, programmer_case),
            "the programmer and Programmer PROGRAMMER agents"
        );
    }

    #[test]
    fn word_then_literal() {
        assert_eq!(
            replace_word_then_literal("ResearchAgent and Agent", "Agent", true, |c| format!("{c}Programmer")),
            "ResearchProgrammer and Agent"
        );
    }

    #[test]
    fn line_counting() {
        assert_eq!(count_lines_containing("Agent one\nno match\nAGENT two", "agent"), 2);
    }
}
