//! Markdown of huddle transcripts for LLMs (MCP and the task context).

use std::fmt::Write;

use crate::domain::Transcript;

/// The summary followed by every utterance as `- [10:02] Ala Nowak: text`.
pub fn render_transcript(t: &Transcript) -> String {
    let mut out = String::new();
    let _ = writeln!(
        out,
        "# Huddle transcript {} in #{}\n\n- Started: {} by {}\n- Status: {}\n",
        t.id,
        t.channel,
        t.started_at.to_rfc3339(),
        t.started_by,
        t.status
    );
    write_body(&mut out, t, "##");
    out
}

/// One line per transcript: id, channel, start, who started it and status.
pub fn render_transcript_list(list: &[Transcript]) -> String {
    if list.is_empty() {
        return "No transcripts.".into();
    }
    list.iter()
        .map(|t| {
            format!(
                "- {} #{} started {} by {} ({})",
                t.id,
                t.channel,
                t.started_at.format("%Y-%m-%d %H:%M"),
                t.started_by,
                t.status
            )
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// The pinned-transcripts section of a task context.
pub fn render_pinned_transcripts(out: &mut String, list: &[Transcript]) {
    if list.is_empty() {
        return;
    }
    out.push_str("## Huddle transcripts\n\n");
    for t in list {
        let _ = writeln!(
            out,
            "### #{} on {} (transcript {})\n",
            t.channel,
            t.started_at.format("%Y-%m-%d %H:%M"),
            t.id
        );
        write_body(out, t, "####");
    }
}

fn write_body(out: &mut String, t: &Transcript, level: &str) {
    match &t.summary {
        Some(summary) => {
            let _ = writeln!(out, "{level} Notes\n\n{}\n", summary.trim());
        }
        None => {
            let _ = writeln!(out, "{level} Notes\n\nNo summary.\n");
        }
    }
    let _ = writeln!(out, "{level} Full text\n");
    if t.segments.is_empty() {
        out.push_str("No speech was recorded.\n");
    }
    for s in &t.segments {
        let _ = writeln!(
            out,
            "- [{}] {}: {}",
            s.started_at.format("%H:%M"),
            s.author,
            s.text
        );
    }
    out.push('\n');
}
