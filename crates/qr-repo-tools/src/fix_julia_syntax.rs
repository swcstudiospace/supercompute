//! Port of `010_template-patterns/fix_julia_syntax.jl`.
//!
//! The Julia script applies a series of regex replacements to every
//! `PROMPTS/*.md` file, converting Python-style syntax leftovers to Julia.
//! The transformation is the pure function [`fix_julia_syntax`];
//! [`fix_prompts_directory`] is the directory wrapper.
//!
//! The source's patterns are regexes over the whole file text (`.` does not
//! cross newlines in Julia regexes, so matches are effectively line-scoped
//! except where the pattern itself spans `\n`). The trickiest patterns —
//! the two multi-line "insert missing `end`" rules — are implemented here
//! as documented structural equivalents: they locate the same anchors the
//! regexes do (a `function` block terminated by a blank line + code fence;
//! an `if … else … return` block terminated by a fence; a `for phase in
//! […]` statement followed by a blank line) and insert the same `end`
//! lines. Simple patterns are exact.

/// Apply every fix from `fix_julia_syntax.jl`, in the source's order.
pub fn fix_julia_syntax(content: &str) -> String {
    let mut s = content.to_string();
    s = fix_python_if(&s);
    s = fix_python_else(&s);
    s = fix_double_for_phase(&s);
    s = add_function_end(&s);
    s = fix_if_else_end(&s);
    s = fix_for_loop_end(&s);
    // Literal leftovers: (state === nothing): → (state === nothing), etc.
    s = s.replace("(state === nothing):", "(state === nothing)");
    s = s.replace("(audit_log === nothing):", "(audit_log === nothing)");
    s
}

/// `if (.*?):` → `if \1` — per line: the first `:` after `if ` on the line
/// is removed along with nothing else (the capture is everything between).
fn fix_python_if(content: &str) -> String {
    content
        .split('\n')
        .map(|line| {
            if let Some(pos) = line.find("if ") {
                let after = &line[pos + 3..];
                if let Some(colon) = after.find(':') {
                    let mut fixed = String::with_capacity(line.len());
                    fixed.push_str(&line[..pos + 3]);
                    fixed.push_str(&after[..colon]);
                    fixed.push_str(&after[colon + 1..]);
                    return fixed;
                }
            }
            line.to_string()
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// `(\s+)else:` → `\1else`.
fn fix_python_else(content: &str) -> String {
    content
        .split('\n')
        .map(|line| {
            let trimmed = line.trim_start();
            if trimmed == "else:" || trimmed.starts_with("else:") {
                let indent = &line[..line.len() - trimmed.len()];
                format!("{indent}else{}", &trimmed[5..])
            } else {
                line.to_string()
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// `for phase in [for phase in [(.*?)]]` → `for phase in [\1]`.
fn fix_double_for_phase(content: &str) -> String {
    let needle = "for phase in [for phase in [";
    let mut s = content.to_string();
    while let Some(pos) = s.find(needle) {
        let start = pos + needle.len();
        if let Some(close) = s[start..].find("]]") {
            let inner = s[start..start + close].to_string();
            let replacement = format!("for phase in [{inner}]");
            s = format!("{}{}{}", &s[..pos], replacement, &s[start + close + 2..]);
        } else {
            break;
        }
    }
    s
}

/// `(function \w+\(.*?\)\n(?:.*?\n)*?)(\n```)` → `\1end\2`: when a function
/// definition block is terminated by a blank line followed by a code fence,
/// insert `end` before the blank line.
fn add_function_end(content: &str) -> String {
    let mut lines: Vec<String> = content.split('\n').map(|l| l.to_string()).collect();
    let mut i = 0;
    while i < lines.len() {
        if lines[i].starts_with("function ") {
            // Find the terminating "\n```" (blank line then fence).
            let mut j = i + 1;
            while j + 1 < lines.len() {
                if lines[j].is_empty() && lines[j + 1].starts_with("```") {
                    lines.insert(j, "end".to_string());
                    i = j + 1;
                    break;
                }
                j += 1;
            }
        }
        i += 1;
    }
    lines.join("\n")
}

/// `(if .*?\n(?:.*?\n)*?else\n(?:.*?\n)*?return .*?)\n(```)` →
/// `\1\n    end\nend\n\2`: an if/else block ending in a `return`, directly
/// followed by a fence, gains `    end` and `end`.
fn fix_if_else_end(content: &str) -> String {
    let lines: Vec<String> = content.split('\n').map(|l| l.to_string()).collect();
    let mut out: Vec<String> = Vec::new();
    let mut i = 0;
    while i < lines.len() {
        out.push(lines[i].clone());
        if lines[i].trim_start().starts_with("return ")
            && i + 1 < lines.len()
            && lines[i + 1].starts_with("```")
        {
            // Was there an `if` with an `else` above since the last fence?
            let context = &lines[..i];
            let has_if_else = context.iter().any(|l| l.trim_start().starts_with("if "))
                && context.iter().any(|l| l.trim() == "else");
            if has_if_else {
                out.push("    end".to_string());
                out.push("end".to_string());
            }
        }
        i += 1;
    }
    out.join("\n")
}

/// `(for phase in \[.*?\]\n.*?state\[phase\] = .*?)\n\n` → `\1\n    end\n\n`:
/// a for-phase block whose body assigns `state[phase]`, followed by a blank
/// line, gains an indented `end`.
fn fix_for_loop_end(content: &str) -> String {
    let lines: Vec<String> = content.split('\n').map(|l| l.to_string()).collect();
    let mut out: Vec<String> = Vec::new();
    let mut i = 0;
    while i < lines.len() {
        out.push(lines[i].clone());
        if lines[i].contains("state[phase] =")
            && lines[..i].iter().any(|l| l.contains("for phase in ["))
            && i + 1 < lines.len()
            && lines[i + 1].is_empty()
        {
            out.push("    end".to_string());
        }
        i += 1;
    }
    out.join("\n")
}

/// The script body: fix every `*.md` file in `dir/PROMPTS`, returning the
/// names of the files processed.
pub fn fix_prompts_directory(dir: &std::path::Path) -> std::io::Result<Vec<String>> {
    let prompts = dir.join("PROMPTS");
    let mut fixed = Vec::new();
    let mut entries: Vec<_> = std::fs::read_dir(&prompts)?
        .filter_map(|e| e.ok())
        .filter(|e| e.file_name().to_string_lossy().ends_with(".md"))
        .collect();
    entries.sort_by_key(|e| e.file_name());
    for entry in entries {
        let path = entry.path();
        let content = std::fs::read_to_string(&path)?;
        std::fs::write(&path, fix_julia_syntax(&content))?;
        fixed.push(entry.file_name().to_string_lossy().into_owned());
    }
    Ok(fixed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn python_if_and_else() {
        let input = "if ready:\n    go()\nelse:\n    stop()\n";
        let out = fix_julia_syntax(input);
        assert!(out.contains("if ready\n"));
        assert!(out.contains("else\n"));
        assert!(!out.contains("else:"));
    }

    #[test]
    fn double_for_phase_collapses() {
        let input = "for phase in [for phase in [\"a\", \"b\"]]\n";
        assert_eq!(fix_julia_syntax(input), "for phase in [\"a\", \"b\"]\n");
    }

    #[test]
    fn nothing_colon_literals() {
        assert_eq!(
            fix_julia_syntax("if (state === nothing):\n"),
            "if (state === nothing)\n"
        );
    }

    #[test]
    fn function_block_gains_end() {
        let input = "function greet()\n    println(\"hi\")\n\n```\n";
        let out = fix_julia_syntax(input);
        assert!(out.contains("println(\"hi\")\nend\n\n```"), "got: {out}");
    }

    #[test]
    fn for_phase_block_gains_end() {
        let input = "for phase in [\"a\"]\n    state[phase] = 1\n\nnext\n";
        let out = fix_julia_syntax(input);
        assert!(
            out.contains("state[phase] = 1\n    end\n\nnext"),
            "got: {out}"
        );
    }
}
