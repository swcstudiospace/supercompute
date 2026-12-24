//! Port of `010_prompt-patterns/update_readme.jl`.
//!
//! The Julia script reads README.md, applies a fixed series of literal and
//! regex replacements (agent → programmer paradigm), and writes it back.
//! Here the transformation is the pure function [`update_readme_content`];
//! [`update_readme_file`] is the thin file wrapper matching the script's
//! behaviour, and [`ReadmeUpdateStats`] carries the counts the script
//! prints.

use crate::textutil::{count_lines_containing, replace_word_pattern};

/// Line counts reported by the script (its "Agent references" figure is,
/// as in the source, counted on the *transformed* content — the script
/// computes `original_agent_count` after the replacements; that quirk is
/// preserved and noted).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReadmeUpdateStats {
    pub agent_reference_lines: usize,
    pub programmer_reference_lines: usize,
}

/// Apply every replacement from `update_readme.jl`, in the source's order.
pub fn update_readme_content(content: &str) -> String {
    let mut s = content.to_string();

    // Badge references
    s = s.replace(
        "ETD-$500K%2B%20per%20agent",
        "ETD-$500K%2B%20per%20programmer",
    );
    // Section headers
    s = s.replace("Agent Protocol Templates", "Programmer Protocol Templates");
    // Mermaid diagram references: (\w+)Agent\[(\w+)\.agent\.md\] → \1Programmer[\2.programmer.md]
    s = replace_mermaid_refs(&s);
    // File references in tables
    s = replace_word_pattern(&s, "[`{}.agent.md`]", "[`{}.programmer.md`]");
    s = replace_word_pattern(&s, "(./{}.agent.md)", "(./{}.programmer.md)");
    // Category descriptions (the source repeats the header replacement here)
    s = s.replace("Agent Protocol Templates", "Programmer Protocol Templates");
    s = s.replace(
        "autonomous agent implementations",
        "autonomous programmer implementations",
    );
    // Specific template descriptions
    s = s.replace("AI agents/systems", "AI programmers/systems");
    s = s.replace("Agentic System", "Programmer System");
    s = s.replace("agentic/human", "programmer/human");
    s = s.replace(
        "agentic and human workflows",
        "programmer and human workflows",
    );
    // Code examples
    s = s.replace("ResearchAgent", "ResearchProgrammer");
    s = s.replace("research.agent.md", "research.programmer.md");
    s = s.replace("protocol.agent.md", "protocol.programmer.md");
    // Template references in code blocks
    s = replace_word_pattern(&s, "'PROMPTS/{}.agent.md'", "'PROMPTS/{}.programmer.md'");
    s = replace_word_pattern(
        &s,
        "\"PROMPTS/{}.agent.md\"",
        "\"PROMPTS/{}.programmer.md\"",
    );
    // Quantum forest references
    s = s.replace("agent mode=\"academic\"", "programmer mode=\"academic\"");

    s
}

/// The mermaid pattern has two captures:
/// `(\w+)Agent\[(\w+)\.agent\.md\]` → `\1Programmer[\2.programmer.md]`.
fn replace_mermaid_refs(content: &str) -> String {
    let mut out = String::new();
    let mut rest = content;
    while let Some(agent_pos) = rest.find("Agent[") {
        // Capture 1: the word run immediately before "Agent[".
        let before = &rest[..agent_pos];
        let cap1_start = before
            .char_indices()
            .rev()
            .take_while(|(_, c)| crate::textutil::is_word_char(*c))
            .last()
            .map(|(i, _)| i)
            .unwrap_or(before.len());
        if cap1_start == before.len() {
            // No word char before "Agent[" — not a match; emit and move on.
            out.push_str(&rest[..agent_pos + 1]);
            rest = &rest[agent_pos + 1..];
            continue;
        }
        let after_bracket = &rest[agent_pos + "Agent[".len()..];
        // Capture 2: \w+ followed by ".agent.md]"
        let cap2_len = after_bracket
            .chars()
            .take_while(|c| crate::textutil::is_word_char(*c))
            .map(|c| c.len_utf8())
            .sum::<usize>();
        if cap2_len > 0 && after_bracket[cap2_len..].starts_with(".agent.md]") {
            out.push_str(&rest[..cap1_start]);
            out.push_str(&rest[cap1_start..agent_pos]);
            out.push_str("Programmer[");
            out.push_str(&after_bracket[..cap2_len]);
            out.push_str(".programmer.md]");
            rest = &after_bracket[cap2_len + ".agent.md]".len()..];
        } else {
            out.push_str(&rest[..agent_pos + 1]);
            rest = &rest[agent_pos + 1..];
        }
    }
    out.push_str(rest);
    out
}

/// The script body: read `path`, transform, write back, return the counts
/// the script prints.
pub fn update_readme_file(path: &std::path::Path) -> std::io::Result<ReadmeUpdateStats> {
    let content = std::fs::read_to_string(path)?;
    let updated = update_readme_content(&content);
    // Source quirk (preserved): the "original" agent count is computed on
    // the already-transformed content.
    let agent_lines = count_lines_containing(&updated, "agent");
    let programmer_lines = count_lines_containing(&updated, "programmer");
    std::fs::write(path, &updated)?;
    Ok(ReadmeUpdateStats {
        agent_reference_lines: agent_lines,
        programmer_reference_lines: programmer_lines,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn transforms_representative_readme() {
        let input = "# Agent Protocol Templates\n\
                     badge: ETD-$500K%2B%20per%20agent\n\
                     [`research.agent.md`](./research.agent.md)\n\
                     ResearchAgent[core.agent.md]\n\
                     AI agents/systems and agentic/human workflows\n";
        let out = update_readme_content(input);
        assert!(out.contains("Programmer Protocol Templates"));
        assert!(out.contains("ETD-$500K%2B%20per%20programmer"));
        assert!(out.contains("[`research.programmer.md`](./research.programmer.md)"));
        assert!(out.contains("ResearchProgrammer[core.programmer.md]"));
        assert!(out.contains("AI programmers/systems and programmer/human workflows"));
    }

    #[test]
    fn leaves_unrelated_content_alone() {
        let input = "The agent of change is documented elsewhere.\n";
        // "agent" as a plain word is not among this script's replacements.
        assert_eq!(update_readme_content(input), input);
    }
}
