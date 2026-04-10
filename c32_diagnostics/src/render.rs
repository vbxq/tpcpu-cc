use crate::color::ColorConfig;
use crate::diagnostic::{Diagnostic, Label};
use crate::severity::Severity;

pub fn render_diagnostic(diag: &Diagnostic, color: &ColorConfig) -> String {
    let mut out = String::new();
    render_header(&mut out, diag, color);

    let mut all_labels: Vec<&Label> = diag.labels.iter().collect();
    all_labels.sort_by_key(|l| (l.span.line, l.span.column));

    if let Some(primary) = diag.main_label() {
        if !primary.source.name.is_empty() {
            out.push_str(&format!(
                " {} {}:{}:{}\n",
                color.blue("-->"),
                primary.source.name,
                primary.span.line,
                primary.span.column,
            ));
        }
        let max_line = all_labels
            .iter()
            .filter(|l| l.source.name == primary.source.name)
            .map(|l| l.span.end_line)
            .max()
            .unwrap_or(primary.span.line);
        let gutter_width = max_line.to_string().len().max(1);
        render_labels_block(&mut out, &all_labels, gutter_width, diag.severity, color);
    }

    for note in &diag.notes {
        out.push_str(&format!(
            "   {} {}\n",
            color.blue("="),
            format!("{}: {}", color.bold("note"), note),
        ));
    }

    for help in &diag.helps {
        out.push_str(&format!(
            "   {} {}\n",
            color.blue("="),
            format!("{}: {}", color.severity(Severity::Help, "help"), help),
        ));
    }


    out
}

pub fn render_summary(diagnostics: &[Diagnostic]) -> String {
    let error_count = diagnostics.iter().filter(|d| d.severity == Severity::Error).count();
    let warning_count = diagnostics.iter().filter(|d| d.severity == Severity::Warning).count();

    let mut parts = Vec::new();
    if error_count > 0 {
        let noun = if error_count == 1 { "error" } else { "errors" };
        parts.push(format!("aborting due to {} previous {}", error_count, noun));
    }
    if warning_count > 0 {
        let noun = if warning_count == 1 { "warning" } else { "warnings" };
        parts.push(format!("{} {} emitted", warning_count, noun));
    }

    if parts.is_empty() {
        String::new()
    } else {
        format!("error: {}\n", parts.join("; "))
    }
}

fn render_header(out: &mut String, diag: &Diagnostic, color: &ColorConfig) {
    let severity_str = diag.severity.as_str();
    let header = if let Some(code) = &diag.code {
        format!(
            "{}{}{}",
            color.severity(diag.severity, severity_str),
            color.severity(diag.severity, &format!("[{}]", code)),
            color.bold(&format!(": {}", diag.message)),
        )
    } else {
        format!(
            "{}{}",
            color.severity(diag.severity, severity_str),
            color.bold(&format!(": {}", diag.message)),
        )
    };
    out.push_str(&header);
    out.push('\n');
}

fn render_labels_block(
    out: &mut String,
    labels: &[&Label],
    gutter_width: usize,
    diag_severity: Severity,
    color: &ColorConfig,
) {
    if labels.is_empty() {
        return;
    }

    let primary_source = labels
        .iter()
        .find(|l| l.is_primary)
        .or(labels.first())
        .map(|l| &l.source);

    let Some(source) = primary_source else {
        return;
    };

    if source.name.is_empty() {
        return;
    }

    let mut needed_lines: Vec<u32> = Vec::new();
    for label in labels {
        if label.source.name != source.name {
            continue;
        }
        for line in label.span.line..=label.span.end_line {
            if !needed_lines.contains(&line) {
                needed_lines.push(line);
            }
        }
    }
    needed_lines.sort();
    needed_lines.dedup();

    if needed_lines.is_empty() {
        return;
    }

    out.push_str(&format!("{} {}\n", " ".repeat(gutter_width), color.blue("|")));

    let mut last_line: Option<u32> = None;
    for &line_num in &needed_lines {
        if let Some(prev) = last_line {
            if line_num > prev + 1 {
                out.push_str(&format!("{}\n", color.blue("...")));
            }
        }

        let line_content = source.get_line(line_num);
        let line_str = format!("{:>width$}", line_num, width = gutter_width);
        out.push_str(&format!(
            "{} {} {}\n",
            color.blue(&line_str),
            color.blue("|"),
            line_content,
        ));

        let labels_on_line: Vec<&&Label> = labels
            .iter()
            .filter(|l| {
                l.source.name == source.name
                    && l.span.line <= line_num
                    && l.span.end_line >= line_num
            })
            .collect();

        if !labels_on_line.is_empty() {
            let mut annotations: Vec<(usize, usize, bool, Option<&str>)> = Vec::new();
            for label in &labels_on_line {
                let col_start = if label.span.line == line_num {
                    label.span.column.saturating_sub(1) as usize
                } else {
                    0
                };
                let col_end = if label.span.end_line == line_num {
                    label.span.end_col as usize
                } else {
                    line_content.len()
                };
                let len = col_end.saturating_sub(col_start).max(1);
                annotations.push((col_start, len, label.is_primary, label.message.as_deref()));
            }
            annotations.sort_by_key(|a| a.0);

            let mut underline = String::new();
            for (col_start, len, is_primary, message) in &annotations {
                let caret = if *is_primary { '^' } else { '-' };
                let carets = std::iter::repeat(caret).take(*len).collect::<String>();
                let padding = " ".repeat(*col_start);
                let line_prefix =
                    format!("{} {} ", " ".repeat(gutter_width), color.blue("|"));
                let msg_text = message.map(|m| m.trim()).unwrap_or("");

                if msg_text.is_empty() {
                    let caret_str = if *is_primary {
                        color.severity(diag_severity, &carets)
                    } else {
                        color.blue(&carets)
                    };
                    underline.push_str(&format!("{}{}{}\n", line_prefix, padding, caret_str));
                } else {
                    let caret_and_msg = format!("{} {}", carets, msg_text);
                    let rendered = if *is_primary {
                        color.severity(diag_severity, &caret_and_msg)
                    } else {
                        color.blue(&caret_and_msg)
                    };
                    underline.push_str(&format!("{}{}{}\n", line_prefix, padding, rendered));
                }
            }
            out.push_str(&underline);
        }

        last_line = Some(line_num);
    }
}
