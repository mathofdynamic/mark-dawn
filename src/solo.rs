use super::*;
use cosmic_text::Edit;
use pulldown_cmark::{Event, Options, Parser, Tag};
use std::ops::Range;

#[derive(Default)]
pub struct SoloState {
    enabled: bool,
    edit: Option<ActiveEdit>,
    cached_source: String,
    blocks: Vec<SoloBlock>,
    cache: CommonMarkCache,
    renderer: RtlMarkdownRenderer,
}

struct ActiveEdit {
    source: Range<usize>,
    block_start: usize,
    separator: String,
    editor: CosmicEdit<ProseLayout>,
    request_focus: bool,
}

#[derive(Clone, Copy)]
struct ProseLayout;

impl LayoutMode for ProseLayout {
    fn calculate(
        &mut self,
        buffer: &mut ShapedBuffer,
        fonts: &mut ShapedFontSystem,
        available: egui::Vec2,
    ) -> egui::Vec2 {
        buffer.set_wrap(fonts, Wrap::WordOrGlyph);
        buffer.set_size(fonts, Some(available.x), None);
        egui::vec2(
            available.x,
            measure_height(buffer).max(buffer.metrics().line_height * 1.3),
        )
    }
    fn invalidate(&mut self) {}
}

#[derive(Clone)]
struct SoloBlock {
    range: Range<usize>,
    text: Option<(Range<usize>, String)>,
    heading_level: Option<usize>,
}

impl SoloState {
    pub fn start(&mut self) {
        self.enabled = true;
    }

    pub fn active(&self) -> bool {
        self.enabled
    }

    pub fn close(&mut self) {
        self.enabled = false;
        self.edit = None;
    }
}

impl MarkdownApp {
    pub(super) fn show_solo(&mut self, ctx: &egui::Context) {
        let palette = self.settings.palette();
        let exit = !self.confirm_discard
            && ctx.input_mut(|input| input.consume_key(egui::Modifiers::NONE, egui::Key::Escape));
        if !self.confirm_discard
            && ctx.input_mut(|input| input.consume_key(egui::Modifiers::COMMAND, egui::Key::S))
        {
            self.save();
        }
        let mut close = false;
        egui::TopBottomPanel::top("solo-control")
            .frame(
                egui::Frame::new()
                    .fill(palette.paper)
                    .inner_margin(egui::Margin::symmetric(18, 9)),
            )
            .show(ctx, |ui| {
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    close = ui.button(tr(ui, "Exit Solo")).clicked();
                });
            });

        if self.solo.cached_source != self.content || self.solo.blocks.is_empty() {
            self.solo.blocks = solo_blocks(&self.content);
            self.solo.cached_source.clone_from(&self.content);
        }

        let blocks = self.solo.blocks.clone();
        let mut new_editor = None;
        let mut revision = None;
        let mut active = self.solo.edit.take();
        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .fill(palette.paper)
                    .inner_margin(egui::Margin::symmetric(20, 10)),
            )
            .show(ctx, |ui| {
                egui::ScrollArea::vertical()
                    .id_salt("solo-scroll")
                    .show(ui, |ui| {
                        let width = ui.available_width().min(750.0);
                        ui.vertical_centered(|ui| {
                            ui.allocate_ui_with_layout(
                                egui::vec2(width, 0.0),
                                Layout::top_down(Align::Min),
                                |ui| {
                                    ui.set_width(width);
                                    let size = self.settings.font_size.max(16.0);
                                    ui.style_mut().text_styles.insert(
                                        TextStyle::Body,
                                        FontId::new(
                                            size,
                                            FontFamily::Name(EDITOR_FONT_FAMILY.into()),
                                        ),
                                    );
                                    let active_start = active.as_ref().map(|edit| edit.block_start);
                                    let mut drawn = false;
                                    for (index, block) in blocks.iter().enumerate() {
                                        if let Some(edit) = &mut active {
                                            if block.range.start == edit.block_start
                                                || (block.range.start >= edit.block_start
                                                    && block.range.start < edit.source.end)
                                            {
                                                if !drawn {
                                                    revision = self.draw_solo_edit(ui, edit);
                                                    drawn = true;
                                                }
                                                continue;
                                            }
                                        }
                                        if block.range.is_empty() {
                                            let layout = if self.settings.rtl {
                                                Layout::right_to_left(Align::Center)
                                            } else {
                                                Layout::left_to_right(Align::Center)
                                            };
                                            let clicked = ui
                                                .allocate_ui_with_layout(
                                                    egui::vec2(width, 30.0),
                                                    layout,
                                                    |ui| {
                                                        ui.add(
                                                            egui::Button::new(tr(
                                                                ui,
                                                                "Start writing…",
                                                            ))
                                                            .frame(false),
                                                        )
                                                        .clicked()
                                                    },
                                                )
                                                .inner;
                                            if clicked {
                                                new_editor = Some((
                                                    block.range.clone(),
                                                    block.range.start,
                                                    String::new(),
                                                    size,
                                                ));
                                            }
                                            continue;
                                        }
                                        let text = &self.content[block.range.clone()];
                                        let response = ui
                                            .push_id(("solo-document-block", index), |ui| {
                                                if self.settings.rtl || contains_rtl_script(text) {
                                                    self.solo.renderer.show(
                                                        ui,
                                                        text,
                                                        self.file_path.as_deref(),
                                                        self.settings.font_family.clone(),
                                                        size,
                                                        self.settings.dark,
                                                        self.settings.rtl,
                                                        None,
                                                    );
                                                } else {
                                                    CommonMarkViewer::new()
                                                        .default_implicit_uri_scheme(
                                                            markdown_image_base(
                                                                self.file_path.as_deref(),
                                                            ),
                                                        )
                                                        .show(ui, &mut self.solo.cache, text);
                                                }
                                            })
                                            .response;
                                        if let Some((range, plain)) = &block.text {
                                            let response = ui.interact(
                                                response.rect,
                                                response.id.with("edit"),
                                                egui::Sense::click(),
                                            );
                                            if response.clicked() {
                                                let heading_size =
                                                    block.heading_level.map_or(size, |level| {
                                                        size * if level == 1 { 1.55 } else { 1.25 }
                                                    });
                                                new_editor = Some((
                                                    range.clone(),
                                                    block.range.start,
                                                    plain.clone(),
                                                    heading_size,
                                                ));
                                            }
                                            if response.hovered() {
                                                ui.ctx().set_cursor_icon(egui::CursorIcon::Text);
                                            }
                                        }
                                        ui.add_space(5.0);
                                    }
                                    if !drawn && active_start.is_some() {
                                        if let Some(edit) = &mut active {
                                            revision = self.draw_solo_edit(ui, edit);
                                        }
                                    }
                                },
                            );
                        });
                    });
            });

        if let Some((range, new_text)) = revision {
            let mut source = self.content.clone();
            if source.get(range.clone()).is_some() {
                let mut encoded = String::new();
                if !new_text.is_empty() {
                    if let Some(edit) = &active {
                        encoded.push_str(&edit.separator);
                    }
                    let escaped = escape_prose(&new_text);
                    if self.content.contains("\r\n") {
                        encoded.push_str(&escaped.replace('\n', "\r\n"));
                    } else {
                        encoded.push_str(&escaped);
                    }
                }
                source.replace_range(range.clone(), &encoded);
                if let Some(edit) = &mut active {
                    edit.source.end = range.start + encoded.len();
                }
                self.apply_document_text(source, range.start + encoded.len());
            }
        }

        if let Some((range, start, text, size)) = new_editor {
            let separator =
                if range.is_empty() && start == self.content.len() && !self.content.is_empty() {
                    let newline = if self.content.contains("\r\n") {
                        "\r\n"
                    } else {
                        "\n"
                    };
                    let trailing = self
                        .content
                        .bytes()
                        .rev()
                        .filter(|byte| *byte != b'\r')
                        .take_while(|byte| *byte == b'\n')
                        .take(2)
                        .count();
                    newline.repeat(2 - trailing)
                } else {
                    String::new()
                };
            let mut editor = CosmicEdit::new(
                size,
                LineHeight::Relative(1.45),
                Interactivity::Enabled,
                HoverStrategy::Widget,
                ProseLayout,
                &mut self.shaped_font_system,
            );
            let attributes = ShapedAttrs::new()
                .family(ShapedFamily::Name(self.settings.font_family.as_str()))
                .color(shaped_color(palette.text));
            editor.set_plain_text(
                &text,
                attributes,
                Shaping::Advanced,
                &mut self.shaped_font_system,
            );
            editor.set_selection_bytes(text.len(), text.len());
            editor.set_alignment(if self.settings.rtl {
                Some(ShapedAlign::Right)
            } else {
                None
            });
            active = Some(ActiveEdit {
                source: range,
                block_start: start,
                separator,
                editor,
                request_focus: true,
            });
        }
        self.solo.edit = active;

        if exit || close {
            self.solo.close();
            ctx.request_repaint();
        }
    }

    fn draw_solo_edit(
        &mut self,
        ui: &mut egui::Ui,
        edit: &mut ActiveEdit,
    ) -> Option<(Range<usize>, String)> {
        let atlas = self
            .shaped_atlas
            .get_or_insert_with(|| TextureAtlas::new(ui.ctx().clone(), Color32::WHITE));
        let response = edit.editor.ui(
            ui,
            &mut self.shaped_font_system,
            &mut self.shaped_swash_cache,
            atlas,
            NoContextMenu,
        );
        atlas.trim();
        if std::mem::take(&mut edit.request_focus) {
            response.request_focus();
            ui.ctx().request_repaint();
        }
        edit.editor.changed_this_frame().then(|| {
            let text = edit.editor.editor().with_buffer(|buffer| {
                buffer
                    .lines
                    .iter()
                    .map(|line| line.text())
                    .collect::<Vec<_>>()
                    .join("\n")
            });
            (edit.source.clone(), text)
        })
    }
}

fn solo_blocks(source: &str) -> Vec<SoloBlock> {
    let mut result = Vec::new();
    let mut depth = 0;
    let mut list = false;
    for (event, range) in Parser::new_ext(
        source,
        Options::ENABLE_TASKLISTS
            | Options::ENABLE_TABLES
            | Options::ENABLE_STRIKETHROUGH
            | Options::ENABLE_FOOTNOTES,
    )
    .into_offset_iter()
    {
        match event {
            Event::Start(tag) => {
                if depth == 0 {
                    list = matches!(tag, Tag::List(_));
                    if !list {
                        let heading_level = if let Tag::Heading { level, .. } = tag {
                            Some(level as usize)
                        } else {
                            None
                        };
                        let text = if matches!(tag, Tag::Paragraph | Tag::Heading { .. }) {
                            plain_slice(source, &range)
                        } else {
                            None
                        };
                        result.push(SoloBlock {
                            range,
                            text,
                            heading_level,
                        });
                    }
                } else if depth == 1 && list && matches!(tag, Tag::Item) {
                    let text = plain_slice(source, &range);
                    result.push(SoloBlock {
                        range,
                        text,
                        heading_level: None,
                    });
                }
                depth += 1;
            }
            Event::End(_) => depth -= 1,
            Event::Rule if depth == 0 => result.push(SoloBlock {
                range,
                text: None,
                heading_level: None,
            }),
            _ => {}
        }
    }
    result.push(SoloBlock {
        range: source.len()..source.len(),
        text: None,
        heading_level: None,
    });
    result
}

fn plain_slice(source: &str, range: &Range<usize>) -> Option<(Range<usize>, String)> {
    let mut start = None;
    let mut end = 0;
    let mut plain = String::new();
    let mut children = 0;
    for (event, offset) in Parser::new_ext(
        &source[range.clone()],
        Options::ENABLE_TASKLISTS | Options::ENABLE_STRIKETHROUGH,
    )
    .into_offset_iter()
    {
        match event {
            Event::Text(text) => {
                if start.is_some()
                    && offset.start > end
                    && !source[range.start + end..range.start + offset.start]
                        .chars()
                        .all(|ch| ch == '\\' || ch.is_whitespace())
                {
                    return None;
                }
                start.get_or_insert(offset.start);
                end = offset.end;
                plain.push_str(&text);
            }
            Event::SoftBreak | Event::HardBreak => plain.push('\n'),
            Event::Start(Tag::Item) => children += 1,
            Event::Start(Tag::Paragraph | Tag::Heading { .. } | Tag::List(_))
            | Event::End(_)
            | Event::TaskListMarker(_) => {}
            _ => return None,
        }
    }
    if children > 1 {
        return None;
    }
    Some((range.start + start?..range.start + end, plain))
}

fn escape_prose(text: &str) -> String {
    let mut escaped = String::with_capacity(text.len());
    for ch in text.chars() {
        if matches!(
            ch,
            '\\' | '#' | '*' | '_' | '`' | '~' | '[' | ']' | '<' | '>' | '|' | '+' | '-'
        ) {
            escaped.push('\\');
        }
        escaped.push(ch);
    }
    escaped
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn visual_blocks_keep_heading_and_list_prefixes_outside_the_edit_range() {
        let content = "# عنوان\n\nسلام دنیا\n\n- یک\n- دو\n\n**Keep bold**\n";
        let blocks = solo_blocks(content);
        assert_eq!(blocks.len(), 6);
        let (heading, title) = blocks[0].text.clone().unwrap();
        assert_eq!(&content[heading], "عنوان");
        assert_eq!(title, "عنوان");
        assert_eq!(blocks[2].text.as_ref().unwrap().1, "یک");
        assert!(blocks[4].text.is_none());
        assert_eq!(escape_prose("متن * literal"), "متن \\* literal");
    }

    #[test]
    fn solo_typing_updates_markdown_and_escape_returns_to_the_workspace() {
        use eframe::App;
        use egui::{Event, Key, Modifiers, PointerButton, RawInput, Rect};

        let context = egui::Context::default();
        context.enable_accesskit();
        let mut app = MarkdownApp::new(
            &eframe::CreationContext::_new_kittest(context.clone()),
            None,
        );
        app.settings_path = None;
        app.settings = Settings::default();
        app.content = "# Title\n".to_owned();
        app.solo.start();
        let mut frame = eframe::Frame::_new_kittest();
        let mut render = |app: &mut MarkdownApp, events| {
            context.run(
                RawInput {
                    screen_rect: Some(Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(900.0, 600.0),
                    )),
                    events,
                    ..Default::default()
                },
                |ctx| app.update(ctx, &mut frame),
            )
        };
        render(&mut app, vec![]);
        let output = render(&mut app, vec![]);
        let button = output
            .platform_output
            .accesskit_update
            .unwrap()
            .nodes
            .into_iter()
            .find_map(|(_, node)| {
                (node.label() == Some("Start writing…"))
                    .then(|| node.bounds())
                    .flatten()
            })
            .expect("SOLO writing area");
        let pos = egui::pos2(
            ((button.x0 + button.x1) * 0.5) as f32,
            ((button.y0 + button.y1) * 0.5) as f32,
        );
        for pressed in [true, false] {
            render(
                &mut app,
                vec![
                    Event::PointerMoved(pos),
                    Event::PointerButton {
                        pos,
                        button: PointerButton::Primary,
                        pressed,
                        modifiers: Modifiers::NONE,
                    },
                ],
            );
        }
        render(&mut app, vec![]);
        render(&mut app, vec![Event::Text("سلام *".to_owned())]);
        assert_eq!(app.content, "# Title\n\nسلام \\*");
        assert!(app.modified);
        render(
            &mut app,
            vec![Event::Key {
                key: Key::Escape,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Modifiers::NONE,
            }],
        );
        assert!(!app.solo.active());
        assert_eq!(app.content, "# Title\n\nسلام \\*");
    }
}
