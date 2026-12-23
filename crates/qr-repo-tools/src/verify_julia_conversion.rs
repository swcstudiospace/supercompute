//! Port of `010_template-patterns/verify_julia_conversion.jl`.
//!
//! The Julia script verifies a templates directory: lists `.jl` templates,
//! warns about any remaining `.py` files, scans `PROMPTS/*.md` for Python
//! leftovers inside Julia code blocks and stray "python" references, and
//! checks README.md for the project domain and paradigm wording. Here the
//! scan is [`verify_conversion`], returning the typed
//! [`ConversionReport`] behind the script's summary; the directory is a
//! parameter (the script used the working directory).

use std::path::Path;

/// The verification summary (Julia: the script's printed summary).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConversionReport {
    pub julia_templates: Vec<String>,
    pub python_files: Vec<String>,
    /// One entry per issue, in the script's message formats.
    pub prompt_issues: Vec<String>,
    pub prompt_files_checked: usize,
    pub readme_domain_ok: Option<bool>,
    pub readme_paradigm_ok: Option<bool>,
}

/// Extract the bodies of all ```` ```julia ```` fenced blocks (the source's
/// regex `r"```julia\n(.*?)```"s`).
pub fn extract_julia_blocks(content: &str) -> Vec<String> {
    let mut blocks = Vec::new();
    let mut rest = content;
    while let Some(start) = rest.find("```julia\n") {
        let body_start = start + "```julia\n".len();
        if let Some(end) = rest[body_start..].find("```") {
            blocks.push(rest[body_start..body_start + end].to_string());
            rest = &rest[body_start + end + 3..];
        } else {
            break;
        }
    }
    blocks
}

/// Check one prompt file's content for Python leftovers; returns issue
/// strings in the script's formats (without the leading markers).
pub fn check_prompt_content(file: &str, content: &str) -> Vec<String> {
    let mut issues = Vec::new();
    let lower = content.to_lowercase();
    if lower.contains("\"python\"") && !lower.contains("pythoncall") {
        issues.push(format!(
            "{file}: Contains 'python' reference (should be 'julia')"
        ));
    }
    if content.contains("```julia") {
        for block in extract_julia_blocks(content) {
            // Python-style colons at line end (regex `:\s*$` multiline).
            if block.lines().any(|l| l.trim_end().ends_with(':')) {
                issues.push(format!("{file}: Contains Python-style colons"));
            }
            if block.contains("= None") {
                issues.push(format!(
                    "{file}: Contains Python 'None' (should be 'nothing')"
                ));
            }
        }
    }
    issues
}

fn list_files_with_suffix(dir: &Path, suffix: &str) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(dir)
        .map(|rd| {
            rd.filter_map(|e| e.ok())
                .map(|e| e.file_name().to_string_lossy().into_owned())
                .filter(|n| n.ends_with(suffix))
                .collect()
        })
        .unwrap_or_default();
    names.sort();
    names
}

/// Run the script's verification over `dir`.
pub fn verify_conversion(dir: &Path) -> ConversionReport {
    let julia_templates = list_files_with_suffix(dir, ".jl");
    let python_files = list_files_with_suffix(dir, ".py");

    let mut prompt_issues = Vec::new();
    let mut prompt_files_checked = 0usize;
    let prompts_dir = dir.join("PROMPTS");
    if prompts_dir.is_dir() {
        for file in list_files_with_suffix(&prompts_dir, ".md") {
            prompt_files_checked += 1;
            let content =
                std::fs::read_to_string(prompts_dir.join(&file)).unwrap_or_default();
            prompt_issues.extend(check_prompt_content(&file, &content));
        }
    }

    let (readme_domain_ok, readme_paradigm_ok) =
        match std::fs::read_to_string(dir.join("README.md")) {
            Ok(content) => (
                Some(content.contains("supercomputeprogramming.org")),
                Some(
                    content.contains("Quantum Forest") || content.contains("Rainforest"),
                ),
            ),
            Err(_) => (None, None),
        };

    ConversionReport {
        julia_templates,
        python_files,
        prompt_issues,
        prompt_files_checked,
        readme_domain_ok,
        readme_paradigm_ok,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn block_extraction() {
        let content = "text\n```julia\nx = 1\n```\nmore\n```julia\ny = 2\n```\n";
        let blocks = extract_julia_blocks(content);
        assert_eq!(blocks, vec!["x = 1\n".to_string(), "y = 2\n".to_string()]);
    }

    #[test]
    fn prompt_checks_flag_python_leftovers() {
        let content = "```julia\nif x:\n    y = None\n```\n";
        let issues = check_prompt_content("a.md", content);
        assert_eq!(issues.len(), 2);
        // A "pythoncall" mention excuses the "python" reference check.
        let ok = "\"python\" via pythoncall\n```julia\nx = 1\n```\n";
        assert!(check_prompt_content("b.md", ok).is_empty());
    }

    #[test]
    fn verify_conversion_end_to_end() {
        let dir = std::env::temp_dir().join(format!(
            "qr-repo-tools-conversion-{}",
            std::process::id()
        ));
        std::fs::create_dir_all(dir.join("PROMPTS")).unwrap();
        std::fs::write(dir.join("engine.jl"), "module X end").unwrap();
        std::fs::write(dir.join("leftover.py"), "print(1)").unwrap();
        std::fs::write(dir.join("PROMPTS").join("p.md"), "```julia\nx = 1\n```\n").unwrap();
        std::fs::write(
            dir.join("README.md"),
            "See supercomputeprogramming.org — Quantum Forest paradigm.\n",
        )
        .unwrap();

        let report = verify_conversion(&dir);
        assert_eq!(report.julia_templates, vec!["engine.jl"]);
        assert_eq!(report.python_files, vec!["leftover.py"]);
        assert_eq!(report.prompt_files_checked, 1);
        assert!(report.prompt_issues.is_empty());
        assert_eq!(report.readme_domain_ok, Some(true));
        assert_eq!(report.readme_paradigm_ok, Some(true));

        std::fs::remove_dir_all(&dir).ok();
    }
}
