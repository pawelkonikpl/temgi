use std::fmt::Write;

use crate::domain::{Board, Comment, Criterion, Message, Sprint, Task, TaskContext, Thread};

/// Renders a task context as Markdown meant to be read by an LLM.
pub fn render_context(ctx: &TaskContext) -> String {
    let t = &ctx.task;
    let mut out = String::new();
    let _ = writeln!(out, "# {} {}\n", t.key, t.title);
    let _ = writeln!(out, "- Board: {}", t.board);
    let _ = writeln!(out, "- Status: {} ({})", t.status_name, t.status);
    if let Some(s) = &ctx.sprint {
        let _ = writeln!(
            out,
            "- Sprint: {} ({}, {} to {})",
            s.name, s.state, s.start_date, s.end_date
        );
    }
    let _ = writeln!(
        out,
        "- Assignee: {}",
        t.assignee.as_deref().unwrap_or("unassigned")
    );
    let _ = writeln!(out, "- Priority: {}", t.priority.label());
    let labels = if t.labels.is_empty() {
        "none".to_string()
    } else {
        t.labels.join(", ")
    };
    let _ = writeln!(out, "- Labels: {labels}");
    let _ = writeln!(out, "- Updated: {}\n", t.updated_at.to_rfc3339());
    if !t.description.trim().is_empty() {
        let _ = writeln!(out, "## Description\n\n{}\n", t.description.trim());
    }
    render_criteria(&mut out, &ctx.criteria);
    render_comments(&mut out, &ctx.comments);
    super::markdown_transcripts::render_pinned_transcripts(&mut out, &ctx.transcripts);
    out.push_str("## Pinned threads\n\n");
    if ctx.threads.is_empty() {
        out.push_str("No pinned threads.\n");
    }
    for thread in &ctx.threads {
        render_thread(&mut out, thread);
    }
    out
}

fn render_thread(out: &mut String, thread: &Thread) {
    let _ = writeln!(out, "### #{} (thread {})\n", thread.channel, thread.root.id);
    render_message(out, &thread.root, "");
    for reply in &thread.replies {
        render_message(out, reply, "  ");
    }
    out.push('\n');
}

fn render_message(out: &mut String, msg: &Message, indent: &str) {
    let time = msg.created_at.format("%Y-%m-%d %H:%M");
    let _ = writeln!(
        out,
        "{indent}- **{}** ({time}): {}",
        msg.author,
        msg.body.trim()
    );
}

/// Renders boards and their columns (`key` = valid status) as Markdown.
pub fn render_boards(boards: &[Board]) -> String {
    if boards.is_empty() {
        return "No boards.".into();
    }
    let mut out = String::new();
    for board in boards {
        let _ = writeln!(out, "## {} ({})", board.name, board.slug);
        if let Some(channel) = &board.channel {
            let _ = writeln!(out, "Channel: #{channel}");
        }
        for col in &board.columns {
            let _ = writeln!(out, "- `{}`: {}", col.key, col.name);
        }
        out.push('\n');
    }
    out
}

fn render_criteria(out: &mut String, criteria: &[Criterion]) {
    if criteria.is_empty() {
        return;
    }
    let done = criteria.iter().filter(|c| c.done).count();
    let _ = writeln!(
        out,
        "## Acceptance criteria ({done} of {} done)\n",
        criteria.len()
    );
    for c in criteria {
        let mark = if c.done { "x" } else { " " };
        let _ = writeln!(out, "- [{mark}] {}", c.text);
    }
    out.push('\n');
}

fn render_comments(out: &mut String, comments: &[Comment]) {
    if comments.is_empty() {
        return;
    }
    out.push_str("## Comments\n\n");
    for c in comments {
        let time = c.created_at.format("%Y-%m-%d %H:%M");
        let _ = writeln!(out, "- **{}** ({time}): {}", c.author, c.body.trim());
    }
    out.push('\n');
}

/// One line per sprint, in the order the repository returns them.
pub fn render_sprints(sprints: &[Sprint]) -> String {
    if sprints.is_empty() {
        return "No sprints.".into();
    }
    let lines: Vec<String> = sprints
        .iter()
        .map(|s| {
            format!(
                "- {} [{}] {} to {}, {} of {} tasks completed (id {})",
                s.name, s.state, s.start_date, s.end_date, s.completed_count, s.task_count, s.id
            )
        })
        .collect();
    lines.join("\n")
}

/// One line per task: `- TEM-3 [board / Column] Title (assignee) · High · #bug #ui`.
pub fn render_task_list(tasks: &[Task]) -> String {
    if tasks.is_empty() {
        return "No tasks.".into();
    }
    let lines: Vec<String> = tasks
        .iter()
        .map(|t| {
            let who = t.assignee.as_deref().unwrap_or("unassigned");
            let mut line = format!(
                "- {} [{} / {}] {} ({who}) · {}",
                t.key,
                t.board,
                t.status_name,
                t.title,
                t.priority.label()
            );
            for label in &t.labels {
                let _ = write!(line, " #{label}");
            }
            line
        })
        .collect();
    lines.join("\n")
}
