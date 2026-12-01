use cosmic_text::Align as ShapedAlign;
use eframe::egui::{self, Align, Color32, Layout, Stroke};
use pulldown_cmark::{Event, HeadingLevel, Options, Parser, Tag, TagEnd};
use std::path::Path;

use crate::shaped_text::{TextFamily, TextShaper, TextSpan};

#[derive(Clone, Default, PartialEq)]
struct SpanStyle {
    strong: bool,
    emphasis: bool,
    strikethrough: bool,
    code: bool,
    link: Option<String>,
}

#[derive(Clone)]
enum Inline {
    Text { text: String, style: SpanStyle },
    Image { uri: String, alt: String },
}

#[derive(Clone)]
enum Block {
    Paragraph(Vec<Inline>),
    Heading {
        level: usize,
        content: Vec<Inline>,
    },
    Quote(Vec<Inline>),
    ListItem {
        marker: String,
        depth: usize,
        content: Vec<Inline>,
    },
    Code {
        language: Option<String>,
        content: String,
    },
    Table(Vec<Vec<Vec<Inline>>>),
    Rule,
}

#[derive(Default)]
struct ListState {
    ordered: bool,
    next: u64,
}

#[derive(Default)]
struct ImageState {
    destination: String,
    alt: String,
}

#[derive(Default)]
pub struct RtlMarkdownRenderer {
    source: String,
    blocks: Vec<Block>,
    shaper: TextShaper,
}

impl RtlMarkdownRenderer {
    pub fn show(
        &mut self,
        ui: &mut egui::Ui,
        source: &str,
        document_path: Option<&Path>,
        font_family: String,
        font_size: f32,
        dark: bool,
        rtl: bool,
        heading_target: Option<usize>,
    ) {
        if self.source != source {
            self.blocks = parse_markdown(source);
            self.source.clear();
            self.source.push_str(source);
        }

        let style = RenderStyle {
            font_family,
            font_size,
            dark,
            rtl,
            body_color: ui.visuals().text_color(),
            document_path,
        };
        let blocks = &self.blocks;
        let shaper = &mut self.shaper;
        let mut index = 0;
        let mut heading = 0;
        while index < blocks.len() {
            if let Block::ListItem { marker, depth, .. } = &blocks[index] {
                let list_depth = *depth;
                let ordered = marker.chars().next().is_some_and(|ch| ch.is_ascii_digit());
                let start = index;
                index += 1;
                while let Some(Block::ListItem { marker, depth, .. }) = blocks.get(index) {
                    let next_is_ordered =
                        marker.chars().next().is_some_and(|ch| ch.is_ascii_digit());
                    if *depth != list_depth || next_is_ordered != ordered {
                        break;
                    }
                    index += 1;
                }

                let list_items = &blocks[start..index];
                let list_output = ui.scope(|ui| {
                    ui.push_id(("rtl-markdown-list", start), |ui| {
                        for (item_index, block) in list_items.iter().enumerate() {
                            ui.push_id(("rtl-markdown-list-item", item_index), |ui| {
                                render_block(ui, block, &style, shaper);
                            });
                            ui.add_space(8.0);
                        }
                    });
                });
                set_accessible_info(
                    ui,
                    &list_output.response,
                    egui::WidgetType::Other,
                    if ordered { "Ordered list" } else { "List" },
                    egui::accesskit::Role::List,
                    None,
                );
                ui.add_space(8.0);
            } else {
                let block = &blocks[index];
                let rendered = ui.push_id(("rtl-markdown-block", index), |ui| {
                    render_block(ui, block, &style, shaper);
                });
                if matches!(block, Block::Heading { .. }) {
                    if heading_target == Some(heading) {
                        ui.scroll_to_rect(rendered.response.rect, Some(Align::Min));
                    }
                    heading += 1;
                }
                ui.add_space(8.0);
                index += 1;
            }
        }
    }
}

struct RenderStyle<'a> {
    font_family: String,
    font_size: f32,
    dark: bool,
    rtl: bool,
    body_color: Color32,
    document_path: Option<&'a Path>,
}

fn parse_markdown(source: &str) -> Vec<Block> {
    let mut blocks = Vec::new();
    let mut inline = Vec::new();
    let mut style_stack = vec![SpanStyle::default()];
    let mut list_stack: Vec<ListState> = Vec::new();
    let mut item_stack: Vec<(String, usize)> = Vec::new();
    let mut quote_depth = 0usize;
    let mut heading_level = None;
    let mut code_block: Option<(Option<String>, String)> = None;
    let mut table_rows: Option<Vec<Vec<Vec<Inline>>>> = None;
    let mut table_row: Vec<Vec<Inline>> = Vec::new();
    let mut table_cell = false;
    let mut image_stack: Vec<ImageState> = Vec::new();

    let parser = Parser::new_ext(source, Options::all() - Options::ENABLE_OLD_FOOTNOTES);
    let mut footnote = None::<String>;
    for event in parser {
        match event {
            Event::Start(Tag::Paragraph) => {
                inline.clear();
                if let Some(label) = footnote.take() {
                    inline.push(Inline::Text {
                        text: format!("[{label}] "),
                        style: SpanStyle {
                            strong: true,
                            ..Default::default()
                        },
                    });
                }
            }
            Event::Start(Tag::FootnoteDefinition(label)) => footnote = Some(label.into_string()),
            Event::End(TagEnd::FootnoteDefinition) => footnote = None,
            Event::FootnoteReference(label) => push_text(
                &mut inline,
                &mut image_stack,
                &mut code_block,
                &format!("[{label}]"),
                style_stack.last().cloned().unwrap_or_default(),
            ),
            Event::End(TagEnd::Paragraph) => {
                if !table_cell && !inline.is_empty() {
                    let content = std::mem::take(&mut inline);
                    if let Some((marker, depth)) = item_stack.last() {
                        blocks.push(Block::ListItem {
                            marker: marker.clone(),
                            depth: *depth,
                            content,
                        });
                    } else if quote_depth > 0 {
                        blocks.push(Block::Quote(content));
                    } else if let Some(level) = heading_level {
                        blocks.push(Block::Heading { level, content });
                    } else {
                        blocks.push(Block::Paragraph(content));
                    }
                }
            }
            Event::Start(Tag::Heading { level, .. }) => {
                heading_level = Some(match level {
                    HeadingLevel::H1 => 1,
                    HeadingLevel::H2 => 2,
                    HeadingLevel::H3 => 3,
                    HeadingLevel::H4 => 4,
                    HeadingLevel::H5 => 5,
                    HeadingLevel::H6 => 6,
                });
                inline.clear();
            }
            Event::End(TagEnd::Heading(_)) => {
                if let Some(level) = heading_level.take() {
                    blocks.push(Block::Heading {
                        level,
                        content: std::mem::take(&mut inline),
                    });
                }
            }
            Event::Start(Tag::BlockQuote(_)) => quote_depth += 1,
            Event::End(TagEnd::BlockQuote(_)) => quote_depth = quote_depth.saturating_sub(1),
            Event::Start(Tag::List(start)) => list_stack.push(ListState {
                ordered: start.is_some(),
                next: start.unwrap_or(1),
            }),
            Event::End(TagEnd::List(_)) => {
                list_stack.pop();
            }
            Event::Start(Tag::Item) => {
                let depth = item_stack.len();
                let marker = if let Some(list) = list_stack.last_mut() {
                    if list.ordered {
                        let marker = format!("{}. ", list.next);
                        list.next += 1;
                        marker
                    } else {
                        "• ".to_owned()
                    }
                } else {
                    "• ".to_owned()
                };
                item_stack.push((marker, depth));
            }
            Event::End(TagEnd::Item) => {
                if !inline.is_empty() {
                    if let Some((marker, depth)) = item_stack.last() {
                        blocks.push(Block::ListItem {
                            marker: marker.clone(),
                            depth: *depth,
                            content: std::mem::take(&mut inline),
                        });
                    }
                }
                item_stack.pop();
            }
            Event::Start(Tag::CodeBlock(kind)) => {
                let language = match kind {
                    pulldown_cmark::CodeBlockKind::Fenced(info) => {
                        info.split_whitespace().next().map(str::to_owned)
                    }
                    pulldown_cmark::CodeBlockKind::Indented => None,
                };
                code_block = Some((language, String::new()));
            }
            Event::End(TagEnd::CodeBlock) => {
                if let Some((language, content)) = code_block.take() {
                    blocks.push(Block::Code { language, content });
                }
            }
            Event::Start(Tag::Table(_)) => {
                table_rows = Some(Vec::new());
            }
            Event::Start(Tag::TableHead | Tag::TableRow) => table_row.clear(),
            Event::Start(Tag::TableCell) => {
                inline.clear();
                table_cell = true;
            }
            Event::End(TagEnd::TableCell) => {
                table_row.push(std::mem::take(&mut inline));
                table_cell = false;
            }
            Event::End(TagEnd::TableHead | TagEnd::TableRow) => {
                if let Some(rows) = &mut table_rows {
                    rows.push(std::mem::take(&mut table_row));
                }
            }
            Event::End(TagEnd::Table) => {
                if let Some(rows) = table_rows.take() {
                    blocks.push(Block::Table(rows));
                }
            }
            Event::Start(Tag::Emphasis) => push_style(&mut style_stack, |style| {
                style.emphasis = true;
            }),
            Event::End(TagEnd::Emphasis) => pop_style(&mut style_stack),
            Event::Start(Tag::Strong) => push_style(&mut style_stack, |style| {
                style.strong = true;
            }),
            Event::End(TagEnd::Strong) => pop_style(&mut style_stack),
            Event::Start(Tag::Strikethrough) => push_style(&mut style_stack, |style| {
                style.strikethrough = true;
            }),
            Event::End(TagEnd::Strikethrough) => pop_style(&mut style_stack),
            Event::Start(Tag::Link { dest_url, .. }) => {
                let mut next = style_stack.last().cloned().unwrap_or_default();
                next.link = Some(dest_url.to_string());
                style_stack.push(next);
            }
            Event::End(TagEnd::Link { .. }) => pop_style(&mut style_stack),
            Event::Start(Tag::Image { dest_url, .. }) => image_stack.push(ImageState {
                destination: dest_url.to_string(),
                alt: String::new(),
            }),
            Event::End(TagEnd::Image) => {
                if let Some(image) = image_stack.pop() {
                    inline.push(Inline::Image {
                        uri: image.destination,
                        alt: image.alt,
                    });
                }
            }
            Event::Text(text) | Event::Html(text) | Event::InlineHtml(text) => {
                push_text(
                    &mut inline,
                    &mut image_stack,
                    &mut code_block,
                    text.as_ref(),
                    style_stack.last().cloned().unwrap_or_default(),
                );
            }
            Event::Code(text) => {
                push_text(
                    &mut inline,
                    &mut image_stack,
                    &mut code_block,
                    text.as_ref(),
                    SpanStyle {
                        code: true,
                        ..style_stack.last().cloned().unwrap_or_default()
                    },
                );
            }
            Event::SoftBreak => push_text(
                &mut inline,
                &mut image_stack,
                &mut code_block,
                " ",
                style_stack.last().cloned().unwrap_or_default(),
            ),
            Event::HardBreak => push_text(
                &mut inline,
                &mut image_stack,
                &mut code_block,
                "\n",
                style_stack.last().cloned().unwrap_or_default(),
            ),
            Event::TaskListMarker(checked) => push_text(
                &mut inline,
                &mut image_stack,
                &mut code_block,
                if checked { "☑ " } else { "☐ " },
                style_stack.last().cloned().unwrap_or_default(),
            ),
            Event::Rule => blocks.push(Block::Rule),
            Event::InlineMath(math) | Event::DisplayMath(math) => push_text(
                &mut inline,
                &mut image_stack,
                &mut code_block,
                math.as_ref(),
                style_stack.last().cloned().unwrap_or_default(),
            ),
            _ => {}
        }
    }

    blocks
}

fn code_spans(
    ui: &egui::Ui,
    text: &str,
    language: Option<&str>,
    style: &RenderStyle<'_>,
) -> Vec<TextSpan> {
    let mut job = if let Some(language) = language {
        egui_extras::syntax_highlighting::highlight(
            ui.ctx(),
            ui.style(),
            &egui_extras::syntax_highlighting::CodeTheme::from_style(ui.style()),
            text,
            language,
        )
    } else {
        let mut job = egui::text::LayoutJob::default();
        job.append(
            text,
            0.0,
            egui::TextFormat::simple(
                egui::FontId::new(style.font_size, egui::FontFamily::Monospace),
                style.body_color,
            ),
        );
        job
    };
    if !style.dark {
        let low_contrast_string = Color32::from_rgb(37, 203, 105);
        let readable_string = Color32::from_rgb(0, 111, 59);
        for section in &mut job.sections {
            if section.format.color == low_contrast_string {
                section.format.color = readable_string;
            }
        }
    }
    let mut spans = job
        .sections
        .iter()
        .filter_map(|section| {
            let start = section.byte_range.start.min(job.text.len());
            let end = section.byte_range.end.min(job.text.len()).max(start);
            (start < end).then(|| TextSpan {
                text: job.text[start..end].to_owned(),
                family: TextFamily::Monospace,
                color: section.format.color,
                strong: false,
                emphasis: section.format.italics,
                underline: section.format.underline != Stroke::NONE,
                strikethrough: section.format.strikethrough != Stroke::NONE,
                code_background: false,
                link: None,
            })
        })
        .collect::<Vec<_>>();
    if spans.is_empty() && !text.is_empty() {
        spans.push(TextSpan {
            text: text.to_owned(),
            family: TextFamily::Monospace,
            color: style.body_color,
            strong: false,
            emphasis: false,
            underline: false,
            strikethrough: false,
            code_background: false,
            link: None,
        });
    }
    spans
}

fn push_style(stack: &mut Vec<SpanStyle>, update: impl FnOnce(&mut SpanStyle)) {
    let mut style = stack.last().cloned().unwrap_or_default();
    update(&mut style);
    stack.push(style);
}

fn pop_style(stack: &mut Vec<SpanStyle>) {
    if stack.len() > 1 {
        stack.pop();
    }
}

fn push_text(
    inline: &mut Vec<Inline>,
    images: &mut [ImageState],
    code: &mut Option<(Option<String>, String)>,
    text: &str,
    style: SpanStyle,
) {
    if let Some((_, code)) = code {
        code.push_str(text);
    } else if let Some(image) = images.last_mut() {
        image.alt.push_str(text);
    } else if let Some(Inline::Text {
        text: previous,
        style: previous_style,
    }) = inline.last_mut()
    {
        if *previous_style == style {
            previous.push_str(text);
            return;
        }
        inline.push(Inline::Text {
            text: text.to_owned(),
            style,
        });
    } else {
        inline.push(Inline::Text {
            text: text.to_owned(),
            style,
        });
    }
}

fn render_block(
    ui: &mut egui::Ui,
    block: &Block,
    style: &RenderStyle<'_>,
    shaper: &mut TextShaper,
) {
    match block {
        Block::Paragraph(content) => render_inline(
            ui,
            content,
            style,
            style.font_size,
            egui::accesskit::Role::Paragraph,
            None,
            shaper,
        ),
        Block::Heading { level, content } => {
            let size = match level {
                1 => style.font_size * 1.55,
                2 => style.font_size * 1.28,
                3 => style.font_size * 1.12,
                _ => style.font_size,
            };
            render_inline(
                ui,
                content,
                style,
                size,
                egui::accesskit::Role::Heading,
                Some(*level),
                shaper,
            );
        }
        Block::Quote(content) => {
            let accent = ui.visuals().weak_text_color();
            let width = ui.available_width();
            let response = egui::Frame::new()
                .inner_margin(egui::Margin::symmetric(0, 12))
                .outer_margin(if style.rtl {
                    egui::Margin {
                        right: 10,
                        ..Default::default()
                    }
                } else {
                    egui::Margin {
                        left: 10,
                        ..Default::default()
                    }
                })
                .show(ui, |ui| {
                    ui.set_min_width((width - 10.0).max(0.0));
                    render_inline(
                        ui,
                        content,
                        style,
                        style.font_size,
                        egui::accesskit::Role::Blockquote,
                        None,
                        shaper,
                    );
                })
                .response;
            let rail_x = if style.rtl {
                response.rect.right()
            } else {
                response.rect.left()
            };
            ui.painter().line_segment(
                [
                    egui::pos2(rail_x, response.rect.top()),
                    egui::pos2(rail_x, response.rect.bottom()),
                ],
                Stroke::new(3.0_f32, accent),
            );
        }
        Block::ListItem {
            marker,
            depth,
            content,
        } => {
            ui.add_space(*depth as f32 * 14.0);
            if style.rtl {
                ui.with_layout(Layout::right_to_left(Align::TOP), |ui| {
                    ui.label(
                        egui::RichText::new(marker.trim())
                            .size(style.font_size)
                            .color(style.body_color),
                    );
                    ui.vertical(|ui| {
                        render_inline(
                            ui,
                            content,
                            style,
                            style.font_size,
                            egui::accesskit::Role::ListItem,
                            None,
                            shaper,
                        );
                    });
                });
                return;
            }
            let mut list_content = vec![Inline::Text {
                text: marker.clone(),
                style: SpanStyle {
                    strong: true,
                    ..SpanStyle::default()
                },
            }];
            list_content.extend(content.iter().cloned());
            render_inline(
                ui,
                &list_content,
                style,
                style.font_size,
                egui::accesskit::Role::ListItem,
                None,
                shaper,
            );
        }
        Block::Code { language, content } => {
            let code = content.strip_suffix('\n').unwrap_or(content);
            let spans = code_spans(ui, code, language.as_deref(), style);
            let output = egui::Frame::new()
                .fill(ui.visuals().extreme_bg_color)
                .stroke(ui.visuals().widgets.noninteractive.bg_stroke)
                .corner_radius(ui.style().noninteractive().corner_radius)
                .inner_margin(egui::Margin::same(8))
                .show(ui, |ui| {
                    let width = ui.available_width();
                    shaper.render(
                        ui,
                        &spans,
                        width,
                        style.font_size,
                        &style.font_family,
                        Some(ShapedAlign::Left),
                    )
                });
            let code_rect = output.response.rect;
            set_accessible_info(
                ui,
                &output.response,
                egui::WidgetType::SelectableLabel,
                content,
                egui::accesskit::Role::Code,
                None,
            );

            let persistent_id = ui.make_persistent_id(output.response.id);
            let copied =
                ui.memory_mut(|memory| *memory.data.get_temp_mut_or_default::<bool>(persistent_id));
            let spacing = &ui.style().spacing;
            let position = egui::pos2(
                code_rect.right() - spacing.icon_width * 0.5 - spacing.button_padding.x,
                code_rect.top() + spacing.button_padding.y * 2.0,
            );
            let copy_button = ui
                .put(
                    egui::Rect {
                        min: position,
                        max: position,
                    },
                    egui::Button::new(if copied { "✓" } else { "Copy" })
                        .small()
                        .frame(false)
                        .fill(Color32::TRANSPARENT),
                )
                .on_hover_cursor(
                    ui.visuals()
                        .interact_cursor
                        .unwrap_or(egui::CursorIcon::Default),
                );
            set_accessible_info(
                ui,
                &copy_button,
                egui::WidgetType::Button,
                "Copy code",
                egui::accesskit::Role::Button,
                None,
            );
            if copied && !copy_button.hovered() {
                ui.memory_mut(|memory| {
                    *memory.data.get_temp_mut_or_default(persistent_id) = false;
                });
            }
            if !copied && copy_button.clicked() {
                ui.memory_mut(|memory| {
                    *memory.data.get_temp_mut_or_default(persistent_id) = true;
                });
            }
            if copy_button.clicked() {
                ui.ctx().copy_text(code.to_owned());
            }
        }
        Block::Table(rows) => render_table(ui, rows, style, shaper),
        Block::Rule => {
            ui.separator();
        }
    }
}

fn render_inline(
    ui: &mut egui::Ui,
    content: &[Inline],
    style: &RenderStyle<'_>,
    size: f32,
    semantic_role: egui::accesskit::Role,
    heading_level: Option<usize>,
    shaper: &mut TextShaper,
) {
    render_inline_with_min_width(
        ui,
        content,
        style,
        size,
        semantic_role,
        heading_level,
        shaper,
        120.0,
    );
}

fn render_inline_with_min_width(
    ui: &mut egui::Ui,
    content: &[Inline],
    style: &RenderStyle<'_>,
    size: f32,
    semantic_role: egui::accesskit::Role,
    heading_level: Option<usize>,
    shaper: &mut TextShaper,
    min_width: f32,
) {
    let width = ui.available_width().max(min_width);
    let mut spans = Vec::new();

    for item in content {
        match item {
            Inline::Text { text, style: span } => {
                let color = if span.link.is_some() {
                    ui.visuals().hyperlink_color
                } else {
                    style.body_color
                };
                let family = if span.code {
                    TextFamily::Monospace
                } else if heading_level.is_some() {
                    TextFamily::Proportional
                } else {
                    TextFamily::Named(style.font_family.clone())
                };
                spans.push(TextSpan {
                    text: text.clone(),
                    family,
                    color,
                    strong: span.strong || heading_level.is_some(),
                    emphasis: span.emphasis,
                    underline: span.link.is_some(),
                    strikethrough: span.strikethrough,
                    code_background: span.code,
                    link: span.link.clone(),
                });
            }
            Inline::Image { uri, alt } => {
                show_shaped_inline(
                    ui,
                    &spans,
                    shaper,
                    style,
                    size,
                    width,
                    semantic_role,
                    heading_level,
                );
                spans.clear();
                let uri = resolve_image_uri(uri, style.document_path);
                ui.with_layout(
                    Layout::top_down(if style.rtl { Align::Max } else { Align::Min }),
                    |ui| {
                        let response = ui
                            .add(
                                egui::Image::from_uri(uri)
                                    .fit_to_original_size(1.0)
                                    .max_width((width * 0.82).max(120.0))
                                    .max_height(420.0),
                            )
                            .on_hover_text(alt);
                        set_accessible_info(
                            ui,
                            &response,
                            egui::WidgetType::Image,
                            alt,
                            egui::accesskit::Role::Image,
                            None,
                        );
                    },
                );
            }
        }
    }

    show_shaped_inline(
        ui,
        &spans,
        shaper,
        style,
        size,
        width,
        semantic_role,
        heading_level,
    );
}

fn show_shaped_inline(
    ui: &mut egui::Ui,
    spans: &[TextSpan],
    shaper: &mut TextShaper,
    style: &RenderStyle<'_>,
    size: f32,
    width: f32,
    semantic_role: egui::accesskit::Role,
    heading_level: Option<usize>,
) {
    if spans.is_empty() {
        return;
    }
    let output = shaper.render(
        ui,
        spans,
        width,
        size,
        &style.font_family,
        if style.rtl {
            Some(ShapedAlign::Right)
        } else {
            None
        },
    );
    let text = spans
        .iter()
        .map(|span| span.text.as_str())
        .collect::<String>();
    set_accessible_info(
        ui,
        &output.response,
        egui::WidgetType::Label,
        &text,
        semantic_role,
        heading_level,
    );

    for (region_index, link) in output.links.into_iter().enumerate() {
        let link_rect = link.rect.intersect(output.response.rect);
        if link_rect.width() <= 0.0 || link_rect.height() <= 0.0 {
            continue;
        }
        let link_response = ui.interact(
            link_rect,
            ui.make_persistent_id(("rtl-markdown-link", link.span_index, link.row, region_index)),
            egui::Sense::click(),
        );
        set_accessible_info(
            ui,
            &link_response,
            egui::WidgetType::Link,
            &link.text,
            egui::accesskit::Role::Link,
            None,
        );
        if link_response.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
            link_response.clone().on_hover_text(&link.destination);
        }
        if link_response.has_focus() {
            ui.painter().rect_stroke(
                link_rect.expand(1.0),
                2.0,
                ui.visuals().selection.stroke,
                egui::StrokeKind::Outside,
            );
        }
        let keyboard_activated = link_response.has_focus()
            && ui.ctx().input_mut(|input| {
                input.consume_key(egui::Modifiers::NONE, egui::Key::Enter)
                    || input.consume_key(egui::Modifiers::NONE, egui::Key::Space)
            });
        if link_response.clicked() || keyboard_activated {
            ui.ctx().open_url(egui::OpenUrl::new_tab(&link.destination));
        }
    }
}

fn set_accessible_info(
    ui: &egui::Ui,
    response: &egui::Response,
    widget_type: egui::WidgetType,
    label: &str,
    role: egui::accesskit::Role,
    heading_level: Option<usize>,
) {
    let label = label.to_owned();
    response.widget_info(|| egui::WidgetInfo::labeled(widget_type, ui.is_enabled(), label.clone()));
    ui.ctx().accesskit_node_builder(response.id, |node| {
        node.set_role(role);
        node.set_label(label);
        if let Some(level) = heading_level {
            node.set_level(level);
        }
    });
}

fn render_table(
    ui: &mut egui::Ui,
    rows: &[Vec<Vec<Inline>>],
    style: &RenderStyle<'_>,
    shaper: &mut TextShaper,
) {
    if rows.is_empty() {
        return;
    }
    let columns = rows.iter().map(Vec::len).max().unwrap_or(1).max(1);
    let available_width = ui.available_width().max(1.0);
    let cell_width = (available_width / columns as f32).max(70.0);
    let table_width = cell_width * columns as f32;
    let header_color = ui.visuals().faint_bg_color;
    let table = ui.scope(|ui| {
        egui::ScrollArea::horizontal()
            .id_salt("rtl-markdown-table")
            .stick_to_right(style.rtl)
            .auto_shrink([false, true])
            .show(ui, |ui| {
                ui.set_min_width(table_width);
                ui.spacing_mut().item_spacing.y = 0.0;
                let body_cell_color = ui.visuals().extreme_bg_color;
                let cell_border = ui.visuals().widgets.noninteractive.bg_stroke.color;
                let empty_cell = Vec::new();
                for (row_index, row) in rows.iter().enumerate() {
                    let row_response = ui.allocate_ui_with_layout(
                        egui::vec2(table_width, 0.0),
                        if style.rtl {
                            Layout::right_to_left(Align::TOP)
                        } else {
                            Layout::left_to_right(Align::TOP)
                        },
                        |row_ui| {
                            row_ui.spacing_mut().item_spacing.x = 0.0;
                            for cell_index in 0..columns {
                                let cell = row.get(cell_index).unwrap_or(&empty_cell);
                                let cell_role = if row_index == 0 {
                                    egui::accesskit::Role::ColumnHeader
                                } else {
                                    egui::accesskit::Role::Cell
                                };
                                let cell_label = inline_accessible_label(cell);
                                let cell_output = egui::Frame::new()
                                    .fill(if row_index == 0 {
                                        header_color
                                    } else {
                                        body_cell_color
                                    })
                                    .stroke(egui::Stroke::new(0.5_f32, cell_border))
                                    .corner_radius(0.0)
                                    .inner_margin(6.0)
                                    .show(row_ui, |cell_ui| {
                                        cell_ui.set_width((cell_width - 12.0).max(48.0));
                                        let mut cell_content = cell.clone();
                                        if row_index == 0 {
                                            for item in &mut cell_content {
                                                if let Inline::Text { style, .. } = item {
                                                    style.strong = true;
                                                }
                                            }
                                        }
                                        render_inline_with_min_width(
                                            cell_ui,
                                            &cell_content,
                                            style,
                                            style.font_size,
                                            egui::accesskit::Role::Paragraph,
                                            None,
                                            shaper,
                                            1.0,
                                        );
                                    });
                                set_accessible_info(
                                    row_ui,
                                    &cell_output.response,
                                    egui::WidgetType::Other,
                                    &cell_label,
                                    cell_role,
                                    None,
                                );
                                row_ui.ctx().accesskit_node_builder(
                                    cell_output.response.id,
                                    |node| {
                                        node.set_row_index(row_index);
                                        node.set_column_index(cell_index);
                                    },
                                );
                            }
                        },
                    );
                    set_accessible_info(
                        ui,
                        &row_response.response,
                        egui::WidgetType::Other,
                        &format!("Row {}", row_index + 1),
                        egui::accesskit::Role::Row,
                        None,
                    );
                }
            });
    });
    set_accessible_info(
        ui,
        &table.response,
        egui::WidgetType::Other,
        "Markdown table",
        egui::accesskit::Role::Table,
        None,
    );
    ui.ctx().accesskit_node_builder(table.response.id, |node| {
        node.set_row_count(rows.len());
        node.set_column_count(columns);
    });
}

fn resolve_image_uri(uri: &str, document_path: Option<&Path>) -> String {
    if uri.contains("://") || uri.starts_with("data:") {
        return uri.to_owned();
    }

    let image_path = Path::new(uri);
    let current_dir = std::env::current_dir().unwrap_or_else(|_| Path::new(".").to_path_buf());
    let document_dir = document_path
        .and_then(Path::parent)
        .unwrap_or_else(|| Path::new(""));
    let resolved = current_dir.join(document_dir).join(image_path);
    // egui_extras' file loader strips the `file://` prefix and reads this path
    // directly, so keep Windows paths plain instead of using canonicalize()
    // (which adds a `\\?\` device prefix) or percent-encoding spaces.
    let path = resolved.to_string_lossy().replace('\\', "/");
    if path.starts_with('/') {
        format!("file://{path}")
    } else {
        format!("file:///{path}")
    }
}

fn inline_accessible_label(content: &[Inline]) -> String {
    content
        .iter()
        .map(|item| match item {
            Inline::Text { text, .. } => text.as_str(),
            Inline::Image { alt, .. } => alt.as_str(),
        })
        .collect::<String>()
}
