use pulldown_cmark::{Event, Options, Parser, Tag, TagEnd};
use regex::{NoExpand, Regex, RegexBuilder};
use std::ops::Range;

#[derive(Default)]
pub struct FindOptions {
    pub case_sensitive: bool,
    pub whole_word: bool,
    pub regex: bool,
}

impl FindOptions {
    pub fn compile(&self, query: &str) -> Result<Option<Regex>, regex::Error> {
        if query.is_empty() {
            return Ok(None);
        }
        let pattern = if self.regex {
            query.to_owned()
        } else {
            regex::escape(query)
        };
        let pattern = if self.whole_word {
            format!(r"\b(?:{pattern})\b")
        } else {
            pattern
        };
        RegexBuilder::new(&pattern)
            .case_insensitive(!self.case_sensitive)
            .size_limit(2 * 1024 * 1024)
            .build()
            .map(Some)
    }

    pub fn replace(
        &self,
        regex: &Regex,
        content: &str,
        target: Option<Range<usize>>,
        replacement: &str,
    ) -> Option<String> {
        if let Some(target) = target {
            let captures = regex.captures_at(content, target.start)?;
            if captures.get(0)?.range() != target {
                return None;
            }
            let mut result = content[..target.start].to_owned();
            if self.regex {
                captures.expand(replacement, &mut result);
            } else {
                result.push_str(replacement);
            }
            result.push_str(&content[target.end..]);
            Some(result)
        } else {
            let result = if self.regex {
                regex.replace_all(content, replacement)
            } else {
                regex.replace_all(content, NoExpand(replacement))
            };
            Some(result.into_owned())
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Heading {
    pub range: Range<usize>,
    pub level: usize,
    pub title: String,
}

pub fn headings(source: &str) -> Vec<Heading> {
    let mut headings = Vec::new();
    let mut active = None::<Heading>;
    for (event, range) in
        Parser::new_ext(source, Options::ENABLE_HEADING_ATTRIBUTES).into_offset_iter()
    {
        match event {
            Event::Start(Tag::Heading { level, .. }) => {
                active = Some(Heading {
                    range,
                    level: level as usize,
                    title: String::new(),
                });
            }
            Event::Text(text) | Event::Code(text) => {
                if let Some(heading) = &mut active {
                    heading.title.push_str(&text);
                }
            }
            Event::SoftBreak | Event::HardBreak => {
                if let Some(heading) = &mut active {
                    heading.title.push(' ');
                }
            }
            Event::End(TagEnd::Heading(_)) => {
                if let Some(heading) = active.take() {
                    headings.push(heading);
                }
            }
            _ => {}
        }
    }
    headings
}

pub fn table(rows: usize, columns: usize) -> String {
    let labels = (0..columns)
        .map(|index| format!("Column {}", index + 1))
        .collect::<Vec<_>>()
        .join(" | ");
    let mut result = format!("| {labels} |\n| {} |", vec!["---"; columns].join(" | "));
    let empty = format!("\n| {} |", vec![" "; columns].join(" | "));
    for _ in 0..rows {
        result.push_str(&empty);
    }
    result
}

pub fn table_from_tsv(source: &str) -> Option<String> {
    let rows: Vec<Vec<_>> = source
        .trim_end_matches(['\n', '\r'])
        .lines()
        .map(|line| line.trim_end_matches('\r').split('\t').collect())
        .collect();
    let columns = rows.iter().map(Vec::len).max()?;
    if !(2..=32).contains(&columns) || rows.len() > 500 {
        return None;
    }
    let mut output = Vec::new();
    for (index, row) in rows.iter().enumerate() {
        let cells = (0..columns)
            .map(|column| {
                row.get(column)
                    .unwrap_or(&"")
                    .trim()
                    .replace('\\', "\\\\")
                    .replace('|', "\\|")
            })
            .collect::<Vec<_>>();
        output.push(format!("| {} |", cells.join(" | ")));
        if index == 0 {
            output.push(format!("| {} |", vec!["---"; columns].join(" | ")));
        }
    }
    Some(output.join("\n"))
}

pub fn table_of_contents(source: &str) -> Option<String> {
    let headings = headings(source);
    let base = headings.iter().map(|heading| heading.level).min()?;
    let anchors = heading_anchors(&headings);
    Some(
        headings
            .iter()
            .zip(anchors)
            .map(|(heading, anchor)| {
                let label = heading
                    .title
                    .replace('\\', "\\\\")
                    .replace('[', "\\[")
                    .replace(']', "\\]");
                format!(
                    "{}- [{label}](#{anchor})",
                    "  ".repeat(heading.level - base)
                )
            })
            .collect::<Vec<_>>()
            .join("\n"),
    )
}

pub fn heading_anchors(headings: &[Heading]) -> Vec<String> {
    use std::collections::HashSet;
    let mut used = HashSet::new();
    headings
        .iter()
        .map(|heading| {
            let slug: String = heading
                .title
                .to_lowercase()
                .chars()
                .filter_map(|character| {
                    if character.is_whitespace() {
                        Some('-')
                    } else if character.is_alphanumeric()
                        || matches!(character, '-' | '_' | '\u{200c}')
                    {
                        Some(character)
                    } else {
                        None
                    }
                })
                .collect();
            let mut anchor = slug.clone();
            for duplicate in 1.. {
                if used.insert(anchor.clone()) {
                    break;
                }
                anchor = format!("{slug}-{duplicate}");
            }
            anchor
        })
        .collect()
}

pub fn document_link(label: &str, destination: &str, image: bool) -> String {
    let label = label
        .replace('\\', "\\\\")
        .replace('[', "\\[")
        .replace(']', "\\]");
    let destination = destination
        .trim()
        .replace('\\', "/")
        .replace('<', "%3C")
        .replace('>', "%3E")
        .replace(['\n', '\r'], "");
    let prefix = if image { "!" } else { "" };
    format!("{prefix}[{label}](<{destination}>)")
}

pub fn footnote_label(content: &str) -> String {
    (1..)
        .map(|number| number.to_string())
        .find(|label| !content.contains(&format!("[^{label}]")))
        .expect("there is an unused footnote label")
}

pub struct ReviewFinding {
    pub offset: usize,
    pub message: &'static str,
}

pub fn review(source: &str) -> Vec<ReviewFinding> {
    let mut findings = Vec::new();
    let mut level = 0;
    let mut image = None::<(usize, bool)>;
    for (event, range) in Parser::new_ext(source, Options::ENABLE_TABLES).into_offset_iter() {
        match event {
            Event::Start(Tag::Heading { level: next, .. }) => {
                let next = next as usize;
                if next > level + 1 {
                    findings.push(ReviewFinding {
                        offset: range.start,
                        message: "Heading level skips a level",
                    });
                }
                level = next;
            }
            Event::Start(Tag::Image { .. }) => image = Some((range.start, false)),
            Event::Text(text) | Event::Code(text) if !text.trim().is_empty() => {
                if let Some((_, described)) = &mut image {
                    *described = true;
                }
            }
            Event::End(TagEnd::Image) => {
                if let Some((offset, false)) = image.take() {
                    findings.push(ReviewFinding {
                        offset,
                        message: "Image has no alt text",
                    });
                }
            }
            _ => {}
        }
    }
    findings
}

pub fn export_html(source: &str, rtl: bool) -> String {
    let mut body = String::new();
    let events = Parser::new_ext(
        source,
        Options::ENABLE_TABLES
            | Options::ENABLE_TASKLISTS
            | Options::ENABLE_STRIKETHROUGH
            | Options::ENABLE_FOOTNOTES,
    )
    .map(|event| match event {
        Event::Html(text) | Event::InlineHtml(text) => Event::Text(text),
        Event::Start(Tag::Link {
            link_type,
            dest_url,
            title,
            id,
        }) => Event::Start(Tag::Link {
            link_type,
            dest_url: safe_destination(dest_url),
            title,
            id,
        }),
        Event::Start(Tag::Image {
            link_type,
            dest_url,
            title,
            id,
        }) => Event::Start(Tag::Image {
            link_type,
            dest_url: safe_destination(dest_url),
            title,
            id,
        }),
        other => other,
    });
    pulldown_cmark::html::push_html(&mut body, events);
    let direction = if rtl { "rtl" } else { "auto" };
    format!(
        "<!doctype html>\n<html dir=\"{direction}\"><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width, initial-scale=1\"><title>Markdown document</title><style>body{{font:17px/1.65 system-ui,sans-serif;max-width:74ch;margin:3rem auto;padding:0 1rem;color:#242429;background:#fff}}img{{max-width:100%;height:auto}}pre{{overflow:auto;padding:1rem;background:#f4f4f6}}table{{border-collapse:collapse}}td,th{{border:1px solid #bbb;padding:.35em .65em}}blockquote{{border-inline-start:3px solid #aaa;margin-inline:0;padding-inline-start:1em}}@media print{{body{{max-width:none;margin:0;padding:0}}}}</style></head><body>{body}</body></html>"
    )
}

fn safe_destination(value: pulldown_cmark::CowStr<'_>) -> pulldown_cmark::CowStr<'_> {
    if let Some((scheme, _)) = value.split_once(':') {
        let scheme = scheme.trim().to_ascii_lowercase();
        if !matches!(scheme.as_str(), "http" | "https" | "mailto" | "file")
            && !scheme.contains('/')
            && scheme.len() != 1
        {
            return "#".into();
        }
    }
    value
}

pub enum ListKey {
    Enter,
    Indent,
    Outdent,
}

pub fn edit_list(source: &str, caret: usize, action: ListKey) -> Option<(String, usize)> {
    use std::sync::OnceLock;
    static ITEM: OnceLock<Regex> = OnceLock::new();
    let matcher = ITEM.get_or_init(|| {
        Regex::new(r"^([ \t]*)([-+*]|[0-9]{1,9}[.)])([ \t]+)(\[[ xX]\][ \t]+)?").unwrap()
    });
    if !source.is_char_boundary(caret)
        || Parser::new(source).into_offset_iter().any(|(event, span)| {
            matches!(event, Event::Start(Tag::CodeBlock(_))) && span.contains(&caret)
        })
    {
        return None;
    }
    let start = source[..caret].rfind('\n').map_or(0, |i| i + 1);
    let end = source[caret..]
        .find('\n')
        .map_or(source.len(), |i| caret + i);
    let line = source[start..end].trim_end_matches('\r');
    let found = matcher.captures(line)?;
    let prefix_end = found.get(0)?.end();
    let indent = found.get(1)?.as_str();
    let (range, replacement, next) = match action {
        ListKey::Enter if caret >= start + prefix_end => {
            if line[prefix_end..].trim().is_empty() {
                (
                    start..start + prefix_end,
                    indent.to_owned(),
                    start + indent.len(),
                )
            } else {
                let marker = found.get(2)?.as_str();
                let number = marker[..marker.len() - 1].parse::<u64>();
                let marker = number.map_or_else(
                    |_| marker.to_owned(),
                    |n| format!("{}{}", n + 1, &marker[marker.len() - 1..]),
                );
                let newline = if source.contains("\r\n") {
                    "\r\n"
                } else {
                    "\n"
                };
                let check = if found.get(4).is_some() { "[ ] " } else { "" };
                let prefix = format!("{newline}{indent}{marker} {check}");
                let next = caret + prefix.len();
                (caret..caret, prefix, next)
            }
        }
        ListKey::Indent => (start..start, "    ".to_owned(), caret + 4),
        ListKey::Outdent if !indent.is_empty() => {
            let spaces = if indent.starts_with('\t') {
                1
            } else {
                indent
                    .bytes()
                    .take_while(|byte| *byte == b' ')
                    .count()
                    .min(4)
            };
            (
                start..start + spaces,
                String::new(),
                caret.saturating_sub(spaces).max(start),
            )
        }
        _ => return None,
    };
    let mut result = source.to_owned();
    result.replace_range(range, &replacement);
    Some((result, next))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn heading_spans_keep_persian_and_skip_code_fences() {
        let source = "# مقدمه\r\n\r\n```md\r\n# ignored\r\n```\r\n\r\nPart `two`\r\n----------\r\n";
        let document_headings = headings(source);
        assert_eq!(document_headings.len(), 2);
        assert_eq!(document_headings[0].title, "مقدمه");
        assert_eq!(document_headings[1].title, "Part two");
        assert_eq!(document_headings[1].level, 2);
        assert!(source[document_headings[1].range.clone()].starts_with("Part"));
    }

    #[test]
    fn replacement_distinguishes_literal_dollars_and_regex_groups() {
        let options = FindOptions {
            whole_word: true,
            ..Default::default()
        };
        let pattern = options.compile("سلام").unwrap().unwrap();
        assert_eq!(
            options
                .replace(&pattern, "سلام سلامتی", None, "$1")
                .as_deref(),
            Some("$1 سلامتی")
        );
        let regex_options = FindOptions {
            regex: true,
            ..Default::default()
        };
        let pattern = regex_options.compile("(سلام) (world)").unwrap().unwrap();
        let source = "اول سلام world آخر";
        let range = pattern.find(source).unwrap().range();
        assert_eq!(
            regex_options
                .replace(&pattern, source, Some(range), "$2 $1")
                .as_deref(),
            Some("اول world سلام آخر")
        );
    }

    #[test]
    fn table_tsv_escapes_pipe_and_fills_missing_columns() {
        let source = "نام\tمقدار\r\n/a|b\t123\r\nخالی";
        let table = table_from_tsv(source).unwrap();
        assert_eq!(
            table,
            "| نام | مقدار |\n| --- | --- |\n| /a\\|b | 123 |\n| خالی |  |"
        );
    }

    #[test]
    fn html_output_keeps_document_markup_and_escapes_active_content() {
        let html = export_html(
            "# عنوان\n\n<script>alert(1)</script>\n\n[x](javascript:alert%281%29)",
            true,
        );
        assert!(html.contains("<html dir=\"rtl\">"));
        assert!(html.contains("<h1>عنوان</h1>"));
        assert!(!html.contains("<script>"));
        assert!(!html.contains("javascript:"));
    }
}
