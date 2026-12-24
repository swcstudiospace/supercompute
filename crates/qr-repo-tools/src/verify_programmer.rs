//! Port of `010_prompt-patterns/verify_programmer_transformation.jl`.
//!
//! The Julia script inspects a directory: it lists `*.programmer.md` and
//! any remaining `*.agent.md` files, checks programmer files for leftover
//! agent references, and checks README.md against four criteria. Here the
//! checks are the pure function [`verify_directory`], returning the typed
//! [`VerificationReport`] the script prints as its summary; the directory
//! is a parameter (the script used the working directory).

use std::path::Path;

/// README checks, in the script's order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReadmeChecks {
    pub etd_per_programmer: bool,
    pub programmer_protocol_templates: bool,
    pub programmer_file_references: bool,
    pub no_agent_md_references: bool,
}

impl ReadmeChecks {
    pub fn as_list(&self) -> Vec<(&'static str, bool)> {
        vec![
            ("ETD per programmer", self.etd_per_programmer),
            (
                "Programmer Protocol Templates",
                self.programmer_protocol_templates,
            ),
            (
                "Programmer file references",
                self.programmer_file_references,
            ),
            ("No .agent.md references", self.no_agent_md_references),
        ]
    }
}

/// The verification summary (Julia: the script's printed report).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VerificationReport {
    pub programmer_files: Vec<String>,
    pub agent_files_remaining: Vec<String>,
    pub content_issues: Vec<String>,
    /// `None` when README.md is absent (the Julia script reads it
    /// unconditionally and would error; this port reports the absence
    /// instead — noted here as the one deliberate robustness deviation).
    pub readme: Option<ReadmeChecks>,
}

impl VerificationReport {
    /// Julia's status line: READY when no agent files and no issues remain.
    pub fn status(&self) -> &'static str {
        if self.agent_files_remaining.is_empty() && self.content_issues.is_empty() {
            "READY"
        } else {
            "NEEDS ATTENTION"
        }
    }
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
pub fn verify_directory(dir: &Path) -> VerificationReport {
    let programmer_files = list_files_with_suffix(dir, ".programmer.md");
    let agent_files = list_files_with_suffix(dir, ".agent.md");

    let mut issues: Vec<String> = Vec::new();
    for file in &programmer_files {
        let content = std::fs::read_to_string(dir.join(file)).unwrap_or_default();
        if content.contains("programmer_protocol_version") {
            // Properly updated.
        } else if content.contains("agent_protocol_version") {
            issues.push(format!("{file}: Still contains 'agent_protocol_version'"));
        }
        if contains_programmer_system_prompt(&content) {
            // Properly updated.
        } else if contains_agent_system_prompt(&content) {
            issues.push(format!("{file}: Still contains '.agent' system prompts"));
        }
    }

    let readme = std::fs::read_to_string(dir.join("README.md"))
        .ok()
        .map(|content| ReadmeChecks {
            etd_per_programmer: content.contains("ETD-$500K%2B%20per%20programmer"),
            programmer_protocol_templates: content.contains("Programmer Protocol Templates"),
            programmer_file_references: content.contains(".programmer.md"),
            no_agent_md_references: !content.contains(".agent.md"),
        });

    VerificationReport {
        programmer_files,
        agent_files_remaining: agent_files,
        content_issues: issues,
        readme,
    }
}

/// Does the text contain `/\w+\.programmer\b` (the source's regex check)?
pub fn contains_programmer_system_prompt(content: &str) -> bool {
    contains_slash_word_dot(content, "programmer")
}

/// Does the text contain `/\w+\.agent\b`?
pub fn contains_agent_system_prompt(content: &str) -> bool {
    contains_slash_word_dot(content, "agent")
}

fn contains_slash_word_dot(content: &str, tail: &str) -> bool {
    let chars: Vec<char> = content.chars().collect();
    for i in 0..chars.len() {
        if chars[i] == '/' {
            let mut j = i + 1;
            let start = j;
            while j < chars.len() && crate::textutil::is_word_char(chars[j]) {
                j += 1;
            }
            if j > start && j < chars.len() && chars[j] == '.' {
                let after: String = chars[j + 1..].iter().collect();
                if after.starts_with(tail) {
                    let end = j + 1 + tail.len();
                    if end >= chars.len() || !crate::textutil::is_word_char(chars[end]) {
                        return true;
                    }
                }
            }
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn system_prompt_detection() {
        assert!(contains_programmer_system_prompt(
            "run /research.programmer now"
        ));
        assert!(contains_agent_system_prompt("run /research.agent now"));
        assert!(!contains_agent_system_prompt(
            "run /research.programmer now"
        ));
        assert!(!contains_agent_system_prompt("no prompts here"));
    }

    #[test]
    fn verify_directory_end_to_end() {
        let dir = std::env::temp_dir().join(format!("qr-repo-tools-verify-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join("alpha.programmer.md"),
            "programmer_protocol_version: 2\n/research.programmer\n",
        )
        .unwrap();
        std::fs::write(dir.join("beta.agent.md"), "leftover").unwrap();
        std::fs::write(
            dir.join("README.md"),
            "ETD-$500K%2B%20per%20programmer\nProgrammer Protocol Templates\nsee alpha.programmer.md\n",
        )
        .unwrap();

        let report = verify_directory(&dir);
        assert_eq!(report.programmer_files, vec!["alpha.programmer.md"]);
        assert_eq!(report.agent_files_remaining, vec!["beta.agent.md"]);
        assert!(report.content_issues.is_empty());
        let readme = report.readme.as_ref().unwrap();
        assert!(readme.etd_per_programmer);
        assert!(readme.no_agent_md_references);
        assert_eq!(report.status(), "NEEDS ATTENTION"); // agent file remains

        std::fs::remove_dir_all(&dir).ok();
    }
}
