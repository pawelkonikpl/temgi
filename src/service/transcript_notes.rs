//! The chat message posted when a transcript is finished.

use crate::domain::Transcript;

/// Author shown on the posted notes.
pub const NOTES_AUTHOR: &str = "Huddle notes";
/// Room left for the header and footer under the chat's 4000-character limit.
const MAX_SUMMARY_CHARS: usize = 3500;

/// `Huddle transcript · 12 min · Ala Nowak, Bartek W.` + summary + how to read the whole text.
pub fn channel_note(t: &Transcript) -> String {
    let minutes = t
        .ended_at
        .map(|end| ((end - t.started_at).num_seconds().max(0) + 59) / 60)
        .unwrap_or(0)
        .max(1);
    let header = format!(
        "Huddle transcript · {minutes} min · {}",
        t.speakers().join(", ")
    );
    let summary = match &t.summary {
        Some(s) => truncate(s, MAX_SUMMARY_CHARS),
        None => {
            "The summary could not be written (is Ollama running?). The full text is saved.".into()
        }
    };
    format!("{header}\n\n{summary}\n\nTranscript {}", t.id)
}

fn truncate(text: &str, max: usize) -> String {
    if text.chars().count() <= max {
        return text.to_string();
    }
    let cut: String = text.chars().take(max).collect();
    format!("{cut}…")
}
