//! Port of `010_prompt-patterns/update_to_programmer.jl`.
//!
//! The Julia script rewrites every `*.programmer.md` file in a directory,
//! applying an ordered series of literal and regex replacements that move
//! agent terminology to the programmer paradigm. Here the transformation is
//! the pure function [`transform_to_programmer`]; [`transform_directory`]
//! is the file-iterating wrapper, and [`FileTransformStats`] carries the
//! per-file counts the script prints.

use crate::textutil::{
    count_lines_containing, programmer_case, replace_whole_word, replace_word_pattern,
    replace_word_then_literal,
};

/// Per-file counts from the script's report lines.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FileTransformStats {
    pub agent_reference_lines_before: usize,
    pub programmer_reference_lines_after: usize,
}

/// Apply every replacement from `update_to_programmer.jl`, in the source's
/// order. Order matters: the specific patterns run before the general
/// case-preserving `\bagent\b` sweep, exactly as in the source.
pub fn transform_to_programmer(content: &str) -> String {
    let mut s = content.to_string();

    // Protocol version
    s = s.replace("agent_protocol_version", "programmer_protocol_version");
    // System prompts and headers: /(\w+)\.agent\b → /\1.programmer
    s = replace_word_pattern(&s, "/{}.agent", "/{}.programmer");
    // Instructions sections: "You are an /(\w+)\.agent" → "You are a /\1.programmer"
    s = replace_word_pattern(&s, "You are an /{}.agent", "You are a /{}.programmer");
    // Function names: (\w+)_agent_ → \1_programmer_ ; agent_(\w+) → programmer_\1
    s = replace_word_pattern(&s, "{}_agent_", "{}_programmer_");
    s = replace_word_pattern(&s, "agent_{}", "programmer_{}");
    // File references
    s = replace_word_pattern(&s, "{}.agent.md", "{}.programmer.md");
    s = replace_word_pattern(&s, "{}.agent.system", "{}.programmer.system");
    // Schema fields and context
    s = s.replace("Agent Field", "Programmer Field");
    s = s.replace("agent fields", "programmer fields");
    s = s.replace("Agentic System", "Programmer System");
    s = s.replace("agentic", "programmer-based");
    // Tool and workflow descriptions
    s = s.replace("agent/system", "programmer/system");
    s = s.replace("agents/systems", "programmers/systems");
    s = s.replace("AI agents", "AI programmers");
    s = s.replace("AI agent", "AI programmer");
    // Case-preserving whole-word sweep: \bagent\b (case-insensitive)
    s = replace_whole_word(&s, "agent", true, programmer_case);
    // (\w+)Agent\b → \1Programmer
    s = replace_word_then_literal(&s, "Agent", true, |capture| format!("{capture}Programmer"));

    s
}

/// Transform one file's content and report the script's counts.
pub fn transform_file_content(content: &str) -> (String, FileTransformStats) {
    let before = count_lines_containing(content, "agent");
    let updated = transform_to_programmer(content);
    let after = count_lines_containing(&updated, "programmer");
    (
        updated,
        FileTransformStats {
            agent_reference_lines_before: before,
            programmer_reference_lines_after: after,
        },
    )
}

/// The script body: transform every `*.programmer.md` file directly inside
/// `dir`, returning per-file stats in directory order.
pub fn transform_directory(
    dir: &std::path::Path,
) -> std::io::Result<Vec<(String, FileTransformStats)>> {
    let mut results = Vec::new();
    let mut entries: Vec<_> = std::fs::read_dir(dir)?
        .filter_map(|e| e.ok())
        .filter(|e| e.file_name().to_string_lossy().ends_with(".programmer.md"))
        .collect();
    entries.sort_by_key(|e| e.file_name());
    for entry in entries {
        let path = entry.path();
        let content = std::fs::read_to_string(&path)?;
        let (updated, stats) = transform_file_content(&content);
        std::fs::write(&path, updated)?;
        results.push((entry.file_name().to_string_lossy().into_owned(), stats));
    }
    Ok(results)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ordered_replacements() {
        let input = "agent_protocol_version: 2\n\
                     You are an /research.agent for this task.\n\
                     Call research_agent_run and agent_helper now.\n\
                     See guide.agent.md and guide.agent.system.\n\
                     The Agent Field and agent fields of the Agentic System.\n\
                     An agent works; the Agent leads; AGENT mode.\n\
                     ResearchAgent executes.\n";
        let out = transform_to_programmer(input);
        assert!(out.contains("programmer_protocol_version: 2"));
        // The /(\w+)\.agent rule runs before the "You are an" rule in the
        // source too, so the article is left as "an" — preserved faithfully.
        assert!(out.contains("You are an /research.programmer"));
        assert!(out.contains("research_programmer_run"));
        assert!(out.contains("programmer_helper"));
        assert!(out.contains("guide.programmer.md"));
        assert!(out.contains("guide.programmer.system"));
        assert!(out.contains("The Programmer Field and programmer fields"));
        assert!(out.contains("Programmer System"));
        assert!(out.contains("An programmer works; the Programmer leads; PROGRAMMER mode."));
        assert!(out.contains("ResearchProgrammer executes."));
    }

    #[test]
    fn stats_count_lines() {
        let (_, stats) = transform_file_content("agent line\nplain\n");
        assert_eq!(stats.agent_reference_lines_before, 1);
        assert_eq!(stats.programmer_reference_lines_after, 1);
    }
}
