#![cfg_attr(windows, windows_subsystem = "windows")]

use cosmic_text::{
    Align as ShapedAlign, Attrs as ShapedAttrs, Buffer as ShapedBuffer, Color as ShapedColor, Edit,
    Family as ShapedFamily, FontSystem as ShapedFontSystem, Shaping, SwashCache, Wrap,
};
use directories::ProjectDirs;
use eframe::egui::{
    self, Align, Align2, Color32, FontData, FontFamily, FontId, Layout, RichText, TextStyle,
};
use egui_commonmark::{CommonMarkCache, CommonMarkViewer};
use egui_cosmic_text::{
    atlas::TextureAtlas,
    util::{measure_height, measure_width_and_height},
    widget::{CosmicEdit, HoverStrategy, Interactivity, LayoutMode, LineHeight, NoContextMenu},
};
use fontdb::{Database, Family, Query};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{
    mpsc::{self, Receiver},
    Arc,
};
use std::time::Duration;

mod document_file;
mod document_tools;
mod localization;
mod popup_effect;
mod rtl_markdown;
mod shaped_text;
mod solo;
mod workspace;

#[cfg(test)]
mod editor_tests {
    use super::*;

    #[test]
    fn preview_width_adapts_and_full_width_survives_reopening() {
        let mut settings: Settings = serde_json::from_str("{}").unwrap();
        assert_eq!(settings.preview_width(460.0), 460.0);
        assert!(settings.preview_width(2000.0) > settings.preview_width(1200.0));
        assert!(settings.preview_width(2000.0) < 2000.0);
        settings.full_width_preview = true;
        let saved = serde_json::to_string(&settings).unwrap();
        let reopened: Settings = serde_json::from_str(&saved).unwrap();
        assert_eq!(reopened.preview_width(2000.0), 2000.0);
    }

    #[test]
    fn preview_button_toggles_full_width_in_both_directions() {
        let context = egui::Context::default();
        context.enable_accesskit();
        let mut app = MarkdownApp::new(
            &eframe::CreationContext::_new_kittest(context.clone()),
            None,
        );
        app.settings = Settings::default();
        let render = |app: &mut MarkdownApp, events| {
            context.run(
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(1200.0, 700.0),
                    )),
                    events,
                    ..Default::default()
                },
                |ctx| {
                    egui::CentralPanel::default().show(ctx, |ui| app.preview(ui));
                },
            )
        };
        let output = render(&mut app, vec![]);
        let button = output
            .platform_output
            .accesskit_update
            .unwrap()
            .nodes
            .into_iter()
            .find_map(|(_, node)| {
                (node.label() == Some("Full width"))
                    .then(|| node.bounds())
                    .flatten()
            })
            .expect("Full width button bounds");
        let pos = egui::pos2(
            ((button.x0 + button.x1) * 0.5) as f32,
            ((button.y0 + button.y1) * 0.5) as f32,
        );
        for expected in [true, false] {
            for pressed in [true, false] {
                render(
                    &mut app,
                    vec![
                        egui::Event::PointerMoved(pos),
                        egui::Event::PointerButton {
                            pos,
                            button: egui::PointerButton::Primary,
                            pressed,
                            modifiers: egui::Modifiers::NONE,
                        },
                    ],
                );
            }
            assert_eq!(app.settings.full_width_preview, expected);
        }
    }

    #[test]
    fn preview_keeps_long_table_cells_and_final_column_inside_the_reading_width() {
        let context = egui::Context::default();
        let mut cache = CommonMarkCache::default();
        let long_cell = "A description with enough words to wrap across several lines. ".repeat(5);
        let markdown = format!("| Name | Details | Status |\n| --- | --- | --- |\n| Item | {long_cell} | FinalMarker |");
        let output = context.run(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(480.0, 620.0),
                )),
                ..Default::default()
            },
            |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    CommonMarkViewer::new().show(ui, &mut cache, &markdown);
                });
            },
        );
        let final_cell = output
            .shapes
            .iter()
            .find_map(|clipped| {
                if let egui::Shape::Text(text) = &clipped.shape {
                    if text.galley.text() == "FinalMarker" {
                        return Some((text.visual_bounding_rect(), clipped.clip_rect));
                    }
                }
                None
            })
            .expect("final table cell");
        assert!(final_cell.0.right() <= final_cell.1.right());
    }

    #[test]
    fn narrow_preview_scrolls_to_the_last_table_column() {
        let context = egui::Context::default();
        let mut cache = CommonMarkCache::default();
        let markdown = "| One | Two | Three | Four | Five | Six |\n| --- | --- | --- | --- | --- | --- |\n| Details in the first column | Details in the second column | Details in the third column | Details in the fourth column | Details in the fifth column | LastColumn |";
        let mut render = |scroll| {
            context.run(
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(260.0, 400.0),
                    )),
                    events: vec![egui::Event::PointerMoved(egui::pos2(90.0, 32.0))],
                    ..Default::default()
                },
                |ctx| {
                    ctx.input_mut(|input| input.smooth_scroll_delta.x = scroll);
                    egui::CentralPanel::default().show(ctx, |ui| {
                        CommonMarkViewer::new().show(ui, &mut cache, markdown);
                    });
                },
            )
        };
        let marker_is_visible = |output: egui::FullOutput| {
            output.shapes.iter().any(|clip| {
                matches!(&clip.shape, egui::Shape::Text(text)
                    if text.galley.text() == "LastColumn"
                        && clip.clip_rect.contains_rect(text.visual_bounding_rect()))
            })
        };
        assert!(!marker_is_visible(render(0.0)));
        render(-1000.0);
        assert!(marker_is_visible(render(0.0)));
    }

    #[test]
    fn persian_caret_uses_the_shaped_glyph_edges() {
        let mut fonts = ShapedFontSystem::new();
        let mut buffer = ShapedBuffer::new(&mut fonts, cosmic_text::Metrics::new(18.0, 25.0));
        let text = "سلام و صد سلام";
        buffer.set_size(&mut fonts, Some(600.0), None);
        buffer.set_text(&mut fonts, text, ShapedAttrs::new(), Shaping::Advanced);
        let run = buffer.layout_runs().next().unwrap();
        let typed_edge = run
            .glyphs
            .iter()
            .find(|glyph| glyph.end == text.len())
            .unwrap()
            .x;
        let initial_edge = run.glyphs.iter().find(|glyph| glyph.start == 0).unwrap();
        let caret = |offset| {
            egui_cosmic_text::util::cursor_rect(&buffer, cosmic_text::Cursor::new(0, offset))
                .expect("the caret must exist on the shaped paragraph")
                .left()
        };
        assert!((caret(text.len()) - typed_edge).abs() <= 1.0);
        assert!((caret(0) - (initial_edge.x + initial_edge.w)).abs() <= 1.0);
    }

    #[test]
    fn discard_allows_the_native_close_event_to_complete() {
        use eframe::App;
        use egui::{
            Event, Modifiers, PointerButton, RawInput, Rect, ViewportCommand, ViewportEvent,
            ViewportId,
        };

        let context = egui::Context::default();
        context.enable_accesskit();
        let mut app = MarkdownApp::new(
            &eframe::CreationContext::_new_kittest(context.clone()),
            None,
        );
        app.content = "Unsaved draft".to_owned();
        app.modified = true;
        let mut frame = eframe::Frame::_new_kittest();
        let mut render = |app: &mut MarkdownApp, events, request_close| {
            let mut input = RawInput {
                screen_rect: Some(Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(960.0, 630.0),
                )),
                events,
                ..Default::default()
            };
            if request_close {
                input
                    .viewports
                    .get_mut(&ViewportId::ROOT)
                    .unwrap()
                    .events
                    .push(ViewportEvent::Close);
            }
            context.run(input, |ctx| app.update(ctx, &mut frame))
        };
        let first = render(&mut app, vec![], true);
        assert!(first.viewport_output[&ViewportId::ROOT]
            .commands
            .contains(&ViewportCommand::CancelClose));
        let dialog = render(&mut app, vec![], false);
        let discard = dialog
            .platform_output
            .accesskit_update
            .unwrap()
            .nodes
            .into_iter()
            .find_map(|(_, node)| {
                (node.label() == Some("Discard"))
                    .then(|| node.bounds())
                    .flatten()
            })
            .unwrap();
        let pos = egui::pos2(
            ((discard.x0 + discard.x1) * 0.5) as f32,
            ((discard.y0 + discard.y1) * 0.5) as f32,
        );
        let mouse = |pressed| {
            vec![
                Event::PointerMoved(pos),
                Event::PointerButton {
                    pos,
                    button: PointerButton::Primary,
                    pressed,
                    modifiers: Modifiers::NONE,
                },
            ]
        };
        render(&mut app, mouse(true), false);
        let clicked = render(&mut app, mouse(false), false);
        assert!(clicked.viewport_output[&ViewportId::ROOT]
            .commands
            .contains(&ViewportCommand::Close));
        let second = render(&mut app, vec![], true);
        assert!(!second.viewport_output[&ViewportId::ROOT]
            .commands
            .contains(&ViewportCommand::CancelClose));
        assert!(!app.confirm_discard);
        assert!(app.file_path.is_none());
    }

    #[test]
    fn undo_history_cannot_modify_a_reloaded_document() {
        let mut fonts = ShapedFontSystem::new();
        let mut editor = CosmicEdit::new(
            14.0,
            LineHeight::Relative(1.4),
            Interactivity::Enabled,
            HoverStrategy::Widget,
            EditorLayout { wrap: true },
            &mut fonts,
        );
        let original = "first\nsecond";
        editor.set_plain_text(original, ShapedAttrs::new(), Shaping::Advanced, &mut fonts);
        editor.set_selection_bytes(original.len(), original.len());
        editor.insert_string("!".into(), &mut fonts);
        assert!(editor.undo());
        assert_eq!(editor.text(), original);
        assert!(editor.redo());
        assert_eq!(editor.text(), "first\nsecond!");

        editor.clear_history();
        editor.set_plain_text(
            "reloaded",
            ShapedAttrs::new(),
            Shaping::Advanced,
            &mut fonts,
        );
        assert!(!editor.undo());
        assert!(!editor.redo());
        assert_eq!(editor.text(), "reloaded");
    }

    #[test]
    fn replacing_lines_with_a_markup_command_preserves_older_undo_history() {
        let mut fonts = ShapedFontSystem::new();
        let mut editor = CosmicEdit::new(
            14.0,
            LineHeight::Relative(1.4),
            Interactivity::Enabled,
            HoverStrategy::Widget,
            EditorLayout { wrap: true },
            &mut fonts,
        );
        let start = "first\r\nدوم";
        editor.set_plain_text(start, ShapedAttrs::new(), Shaping::Advanced, &mut fonts);
        editor.set_selection_bytes(start.len(), start.len());
        editor.insert_string("!".into(), &mut fonts);
        let inserted = "![alt text](image-url)";
        editor.set_plain_text_with_history(
            inserted,
            ShapedAttrs::new(),
            &mut fonts,
            inserted.len(),
        );

        assert!(editor.undo());
        assert_eq!(editor.text(), format!("{start}!"));
        assert!(editor.undo());
        assert_eq!(editor.text(), start);
        assert!(editor.redo());
        assert!(editor.redo());
        assert_eq!(editor.text(), inserted);
    }
}

use localization::{tr, Language};
use rtl_markdown::RtlMarkdownRenderer;
use workspace::{Palette, Theme, WorkspaceView, COMPACT_WIDTH};

const APP_NAME: &str = "mark-dawn";
const EDITOR_FONT_FAMILY: &str = "mark-dawn-editor";
const REDUCED_MOTION_ANIMATION_TIME: f32 = 0.04;

#[derive(Clone, Copy)]
struct EditorLayout {
    wrap: bool,
}

impl LayoutMode for EditorLayout {
    fn calculate(
        &mut self,
        buffer: &mut ShapedBuffer,
        font_system: &mut ShapedFontSystem,
        available_size: egui::Vec2,
    ) -> egui::Vec2 {
        if self.wrap {
            buffer.set_wrap(font_system, Wrap::WordOrGlyph);
            buffer.set_size(font_system, Some(available_size.x), None);
            egui::vec2(
                available_size.x,
                measure_height(buffer).max(available_size.y),
            )
        } else {
            buffer.set_wrap(font_system, Wrap::None);
            buffer.set_size(font_system, None, None);
            let (width, height) = measure_width_and_height(buffer);
            egui::vec2(width.max(available_size.x), height.max(available_size.y))
        }
    }

    fn invalidate(&mut self) {}
}

#[derive(Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
struct Settings {
    theme: Option<Theme>,
    custom_colors: workspace::CustomColors,
    theme_contrast: f32,
    overlay_opacity: f32,
    overlay_blur: f32,
    ui_font: String,
    recent_files: Vec<PathBuf>,
    language: Language,
    view: WorkspaceView,
    full_width_preview: bool,
    auto_theme: bool,
    dark: bool,
    rtl: bool,
    word_wrap: bool,
    line_numbers: bool,
    scroll_linked: bool,
    font_size: f32,
    font_family: String,
    split_ratio: f32,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            theme: None,
            custom_colors: workspace::CustomColors::default(),
            theme_contrast: 0.0,
            overlay_opacity: 0.96,
            overlay_blur: 10.0,
            ui_font: String::new(),
            recent_files: Vec::new(),
            language: Language::English,
            view: WorkspaceView::Split,
            full_width_preview: false,
            auto_theme: true,
            dark: true,
            rtl: false,
            word_wrap: true,
            line_numbers: true,
            scroll_linked: true,
            font_size: 14.0,
            font_family: "Consolas".to_owned(),
            split_ratio: 0.5,
        }
    }
}

impl Settings {
    fn preview_width(&self, available: f32) -> f32 {
        const READING_WIDTH: f32 = 740.0;
        const MAX_ADAPTIVE_WIDTH: f32 = 1800.0;
        if self.full_width_preview || available <= READING_WIDTH {
            available
        } else {
            (READING_WIDTH + (available - READING_WIDTH) * 0.7).min(MAX_ADAPTIVE_WIDTH)
        }
    }
}

#[derive(Clone)]
enum PendingAction {
    New,
    NewTemplate(&'static str),
    OpenDialog,
    OpenPath(PathBuf),
    Exit,
}

struct MarkdownApp {
    content: String,
    word_count: usize,
    line_count: usize,
    file_path: Option<PathBuf>,
    saved_content: String,
    modified: bool,
    settings: Settings,
    saved_settings: Settings,
    settings_path: Option<PathBuf>,
    commonmark_cache: CommonMarkCache,
    rtl_renderer: RtlMarkdownRenderer,
    shaped_font_system: ShapedFontSystem,
    shaped_swash_cache: SwashCache,
    shaped_atlas: Option<TextureAtlas>,
    shaped_editor: CosmicEdit<EditorLayout>,
    editor_snapshot: String,
    editor_font_snapshot: String,
    editor_size_snapshot: f32,
    editor_dark_snapshot: bool,
    editor_color_snapshot: Color32,
    editor_accent_snapshot: Color32,
    record_markup: bool,
    editor_search_selection: Option<(usize, usize)>,
    font_db: Database,
    font_families: Vec<String>,
    font_load_receiver: Option<Receiver<(Database, Vec<String>)>>,
    selected_range: Option<(usize, usize)>,
    source_editor_id: Option<egui::Id>,
    pending_cursor_range: Option<(usize, usize)>,
    cursor_line: usize,
    cursor_col: usize,
    search_open: bool,
    search_query: String,
    find_options: document_tools::FindOptions,
    search_pattern: Option<regex::Regex>,
    search_error: Option<String>,
    search_matches: Vec<(usize, usize)>,
    replace_open: bool,
    replacement: String,
    outline_open: bool,
    outline: Vec<document_tools::Heading>,
    preview_heading: Option<usize>,
    insert_draft: Option<workspace::InsertDraft>,
    tool_panel: Option<workspace::ToolPanel>,
    jump_to_cursor: bool,
    search_current_match: Option<(usize, usize)>,
    pending_action: Option<PendingAction>,
    confirm_discard: bool,
    close_approved: bool,
    last_title: String,
    last_error: Option<String>,
    settings_open: bool,
    solo: solo::SoloState,
    popup_effect: popup_effect::PopupEffect,
    settings_page: workspace::SettingsPage,
    settings_needs_focus: bool,
    settings_previous_focus: Option<egui::Id>,
    full_screen: bool,
    request_search_focus: bool,
    last_system_theme_check: f64,
    editor_scroll: f32,
    preview_scroll: f32,
    editor_scroll_max: f32,
    preview_scroll_max: f32,
    pending_editor_scroll: Option<f32>,
    pending_preview_scroll: Option<f32>,
}

impl MarkdownApp {
    fn new(cc: &eframe::CreationContext<'_>, initial_path: Option<PathBuf>) -> Self {
        egui_extras::install_image_loaders(&cc.egui_ctx);
        let settings_path = ProjectDirs::from("com", "markdawn", APP_NAME)
            .map(|dirs| dirs.config_dir().join("settings.json"));
        let mut settings = settings_path
            .as_ref()
            .and_then(|path| fs::read(path).ok())
            .and_then(|bytes| serde_json::from_slice::<Settings>(&bytes).ok())
            .unwrap_or_default();
        settings.resolve_theme(system_uses_dark_theme());

        let font_db = Database::new();
        let font_families = vec![settings.font_family.clone()];
        let mut shaped_font_system = ShapedFontSystem::new();
        let mut shaped_editor = CosmicEdit::new(
            settings.font_size,
            LineHeight::Relative(1.4),
            Interactivity::Enabled,
            HoverStrategy::Widget,
            EditorLayout {
                wrap: settings.word_wrap,
            },
            &mut shaped_font_system,
        );
        let editor_color_snapshot = settings.palette().text;
        let editor_accent_snapshot = settings.palette().accent;
        let initial_color = shaped_color(editor_color_snapshot);
        let initial_attrs = ShapedAttrs::new()
            .family(ShapedFamily::Name(&settings.font_family))
            .color(initial_color);
        shaped_editor.set_plain_text(
            "",
            initial_attrs,
            Shaping::Advanced,
            &mut shaped_font_system,
        );
        shaped_editor.set_alignment(if settings.rtl {
            Some(ShapedAlign::Right)
        } else {
            None
        });
        let editor_font_snapshot = settings.font_family.clone();
        let editor_size_snapshot = settings.font_size;
        let editor_dark_snapshot = settings.dark;

        let mut app = Self {
            content: String::new(),
            word_count: 0,
            line_count: 1,
            file_path: None,
            saved_content: String::new(),
            modified: false,
            saved_settings: settings.clone(),
            settings,
            settings_path,
            commonmark_cache: CommonMarkCache::default(),
            rtl_renderer: RtlMarkdownRenderer::default(),
            shaped_font_system,
            shaped_swash_cache: SwashCache::new(),
            shaped_atlas: None,
            shaped_editor,
            editor_snapshot: String::new(),
            editor_font_snapshot,
            editor_size_snapshot,
            editor_dark_snapshot,
            editor_color_snapshot,
            editor_accent_snapshot,
            record_markup: false,
            editor_search_selection: None,
            font_db,
            font_families,
            font_load_receiver: Some(Self::start_font_loading(&cc.egui_ctx)),
            selected_range: None,
            source_editor_id: None,
            pending_cursor_range: None,
            cursor_line: 1,
            cursor_col: 1,
            search_open: false,
            search_query: String::new(),
            find_options: document_tools::FindOptions {
                case_sensitive: true,
                ..Default::default()
            },
            search_pattern: None,
            search_error: None,
            search_matches: Vec::new(),
            replace_open: false,
            replacement: String::new(),
            outline_open: false,
            outline: Vec::new(),
            preview_heading: None,
            insert_draft: None,
            tool_panel: None,
            jump_to_cursor: false,
            search_current_match: None,
            pending_action: None,
            confirm_discard: false,
            close_approved: false,
            last_title: String::new(),
            last_error: None,
            settings_open: false,
            solo: solo::SoloState::default(),
            popup_effect: popup_effect::PopupEffect::default(),
            settings_page: workspace::SettingsPage::Themes,
            settings_needs_focus: false,
            settings_previous_focus: None,
            full_screen: false,
            request_search_focus: false,
            last_system_theme_check: 0.0,
            editor_scroll: 0.0,
            preview_scroll: 0.0,
            editor_scroll_max: 0.0,
            preview_scroll_max: 0.0,
            pending_editor_scroll: None,
            pending_preview_scroll: None,
        };
        app.apply_font(&cc.egui_ctx);
        app.apply_theme(&cc.egui_ctx);
        if let Some(path) = initial_path {
            app.open_path(path);
        }
        app
    }

    fn apply_font(&mut self, ctx: &egui::Context) {
        let family = self.settings.font_family.clone();
        let query = Query {
            families: &[Family::Name(&family)],
            ..Query::default()
        };
        let mut fonts = egui::FontDefinitions::default();
        if !self.settings.ui_font.is_empty() {
            let ui_family = [Family::Name(self.settings.ui_font.as_str())];
            let query = Query {
                families: &ui_family,
                ..Default::default()
            };
            if let Some(face) = self.font_db.query(&query) {
                if let Some((bytes, index)) = self
                    .font_db
                    .with_face_data(face, |data, index| (data.to_vec(), index))
                {
                    let mut font = FontData::from_owned(bytes);
                    font.index = index;
                    let key = "mark-dawn-interface".to_owned();
                    fonts.font_data.insert(key.clone(), Arc::new(font));
                    fonts
                        .families
                        .entry(FontFamily::Proportional)
                        .or_default()
                        .insert(0, key);
                }
            }
        }
        let mut family_stack = Vec::new();
        if let Some(face_id) = self.font_db.query(&query) {
            if let Some(bytes) = self
                .font_db
                .with_face_data(face_id, |data, _index| data.to_vec())
            {
                fonts.font_data.insert(
                    EDITOR_FONT_FAMILY.to_owned(),
                    Arc::new(FontData::from_owned(bytes)),
                );
                family_stack.push(EDITOR_FONT_FAMILY.to_owned());
            }
        }

        let mut script_fallback = None;
        for family_name in ["Segoe UI", "Tahoma", "Arial", "Noto Sans Arabic"] {
            let fallback_query = Query {
                families: &[Family::Name(family_name)],
                ..Query::default()
            };
            if let Some(id) = self.font_db.query(&fallback_query) {
                if let Some(bytes) = self
                    .font_db
                    .with_face_data(id, |data, _index| data.to_vec())
                {
                    script_fallback = Some((family_name.to_owned(), bytes));
                    break;
                }
            }
        }
        if let Some((_, bytes)) = &script_fallback {
            fonts.font_data.insert(
                "mark-dawn-script-fallback".to_owned(),
                Arc::new(FontData::from_owned(bytes.clone())),
            );
            if self.settings.language == Language::Persian {
                let fonts = fonts.families.entry(FontFamily::Proportional).or_default();
                let position = usize::from(!self.settings.ui_font.is_empty()).min(fonts.len());
                fonts.insert(position, "mark-dawn-script-fallback".to_owned());
            }
        }
        let custom_family = FontFamily::Name(EDITOR_FONT_FAMILY.into());
        if family_stack.is_empty() {
            family_stack.extend(
                fonts
                    .families
                    .get(&FontFamily::Monospace)
                    .cloned()
                    .unwrap_or_default(),
            );
        }
        let proportional_fallback = fonts
            .families
            .get(&FontFamily::Proportional)
            .cloned()
            .unwrap_or_default();
        if script_fallback.is_some() {
            family_stack.push("mark-dawn-script-fallback".to_owned());
        }
        family_stack.extend(proportional_fallback);
        fonts.families.insert(custom_family.clone(), family_stack);
        ctx.set_fonts(fonts);
    }

    fn start_font_loading(ctx: &egui::Context) -> Receiver<(Database, Vec<String>)> {
        let (sender, receiver) = mpsc::channel();
        let font_context = ctx.clone();
        std::thread::spawn(move || {
            let mut font_db = Database::new();
            font_db.load_system_fonts();
            let mut font_families: Vec<String> = font_db
                .faces()
                .flat_map(|face| face.families.iter().map(|(family, _)| family.clone()))
                .collect();
            font_families.sort_by_key(|family| family.to_lowercase());
            font_families.dedup_by(|a, b| a.eq_ignore_ascii_case(b));
            if font_families.is_empty() {
                font_families = ["Arial", "Cascadia Code", "Consolas", "Segoe UI"]
                    .into_iter()
                    .map(str::to_owned)
                    .collect();
            }
            if sender.send((font_db, font_families)).is_ok() {
                font_context.request_repaint();
            }
        });
        receiver
    }

    fn editor_font(&self) -> FontId {
        FontId::new(
            self.settings.font_size,
            FontFamily::Name(EDITOR_FONT_FAMILY.into()),
        )
    }

    fn title(&self) -> String {
        let name = self
            .file_path
            .as_ref()
            .and_then(|path| path.file_name())
            .and_then(|name| name.to_str())
            .unwrap_or("Untitled");
        format!(
            "{}{} — {}",
            if self.modified { "• " } else { "" },
            APP_NAME,
            name
        )
    }

    fn refresh_document_metrics(&mut self) {
        self.word_count = self.content.split_whitespace().count();
        self.line_count = self.content.lines().count().max(1);
        self.update_search_results();
        if self.outline_open {
            self.outline = document_tools::headings(&self.content);
        }
    }

    fn compile_search(&mut self) {
        (self.search_pattern, self.search_error) =
            match self.find_options.compile(&self.search_query) {
                Ok(pattern) => (pattern, None),
                Err(error) => (None, Some(error.to_string())),
            };
        self.update_search_results();
    }

    fn update_search_results(&mut self) {
        self.search_matches.clear();
        if self.search_open {
            if let Some(pattern) = &self.search_pattern {
                self.search_matches.extend(
                    pattern
                        .find_iter(&self.content)
                        .map(|found| (found.start(), found.end())),
                );
            }
        }
        if self
            .search_current_match
            .is_none_or(|range| self.search_matches.binary_search(&range).is_err())
        {
            self.search_current_match = self.search_matches.first().copied();
        }
    }

    fn replace_matches(&mut self, all: bool) {
        if self.search_matches.is_empty() {
            return;
        }
        let Some(pattern) = self.search_pattern.as_ref() else {
            return;
        };
        let target = if all {
            None
        } else {
            let Some((start, end)) = self.search_current_match else {
                return;
            };
            Some(start..end)
        };
        let caret = target.as_ref().map_or_else(
            || self.selected_range.map_or(0, |(_, end)| end),
            |range| range.start,
        );
        if let Some(text) =
            self.find_options
                .replace(pattern, &self.content, target, &self.replacement)
        {
            self.apply_document_text(text, caret);
        }
    }

    fn apply_document_text(&mut self, text: String, caret: usize) {
        if self.content == text {
            return;
        }
        let mut caret = caret.min(text.len());
        while !text.is_char_boundary(caret) {
            caret -= 1;
        }
        self.content = text;
        self.record_markup = true;
        self.modified = self.content != self.saved_content;
        self.refresh_document_metrics();
        self.select_source((caret, caret));
    }

    fn select_source(&mut self, range: (usize, usize)) {
        self.selected_range = Some(range);
        self.pending_cursor_range = Some(range);
        self.jump_to_cursor = true;
    }

    fn save_settings(&mut self) {
        let result = (|| -> std::io::Result<()> {
            let path = self.settings_path.as_deref().ok_or_else(|| {
                std::io::Error::other("Windows did not provide a settings folder.")
            })?;
            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent)?;
            }
            let bytes = serde_json::to_vec_pretty(&self.settings)?;
            document_file::save(path, &bytes, None)
        })();
        if let Err(error) = result {
            self.last_error = Some(format!("Could not save Settings: {error}"));
        }
        self.saved_settings = self.settings.clone();
    }

    fn load_path(&mut self, path: PathBuf) {
        match fs::read_to_string(&path) {
            Ok(text) => {
                self.preview_heading = None;
                self.shaped_editor.clear_history();
                self.record_markup = false;
                self.saved_content.clone_from(&text);
                self.content = text;
                self.refresh_document_metrics();
                self.settings.recent_files.retain(|recent| recent != &path);
                self.settings.recent_files.insert(0, path.clone());
                self.settings.recent_files.truncate(12);
                self.file_path = Some(path);
                self.modified = false;
                self.selected_range = None;
                self.pending_cursor_range = Some((0, 0));
                self.cursor_line = 1;
                self.cursor_col = 1;
                self.last_error = None;
            }
            Err(error) => self.last_error = Some(format!("Could not open file: {error}")),
        }
    }

    fn open_path(&mut self, path: PathBuf) {
        if self.modified {
            self.pending_action = Some(PendingAction::OpenPath(path));
            self.confirm_discard = true;
        } else {
            self.load_path(path);
        }
    }

    fn ask_for(&mut self, action: PendingAction) {
        if self.modified {
            self.pending_action = Some(action);
            self.confirm_discard = true;
        } else {
            self.run_action(action);
        }
    }

    fn run_action(&mut self, action: PendingAction) {
        match action {
            PendingAction::New => {
                self.preview_heading = None;
                if self.settings.view == WorkspaceView::Read {
                    self.settings.view = WorkspaceView::Write;
                }
                self.shaped_editor.clear_history();
                self.record_markup = false;
                self.content.clear();
                self.saved_content.clear();
                self.refresh_document_metrics();
                self.file_path = None;
                self.modified = false;
                self.selected_range = None;
                self.pending_cursor_range = Some((0, 0));
                self.cursor_line = 1;
                self.cursor_col = 1;
                self.last_error = None;
            }
            PendingAction::NewTemplate(template) => {
                self.run_action(PendingAction::New);
                self.content = template.to_owned();
                self.modified = true;
                self.refresh_document_metrics();
            }
            PendingAction::OpenDialog => {
                if let Some(path) = markdown_file_dialog().pick_file() {
                    self.load_path(path);
                }
            }
            PendingAction::OpenPath(path) => self.load_path(path),
            PendingAction::Exit => {}
        }
    }

    fn save(&mut self) -> bool {
        if let Some(path) = self.file_path.clone() {
            self.write_file(path)
        } else {
            self.save_as()
        }
    }

    fn save_as(&mut self) -> bool {
        let name = self
            .file_path
            .as_ref()
            .and_then(|path| path.file_name())
            .and_then(|name| name.to_str())
            .unwrap_or("Untitled.md");
        if let Some(path) = markdown_file_dialog().set_file_name(name).save_file() {
            self.write_file(path)
        } else {
            false
        }
    }

    fn write_file(&mut self, path: PathBuf) -> bool {
        let expected = self.file_path.as_deref().and_then(|current| {
            document_file::same_path(current, &path).then_some(self.saved_content.as_bytes())
        });
        match document_file::save(&path, self.content.as_bytes(), expected) {
            Ok(()) => {
                self.file_path = Some(path);
                self.saved_content.clone_from(&self.content);
                self.modified = false;
                self.last_error = None;
                true
            }
            Err(error) => {
                self.last_error = Some(format!("Could not save file: {error}"));
                false
            }
        }
    }

    fn insert_wrap(&mut self, before: &str, after: &str, placeholder: &str) {
        let (from, to) = self
            .selected_range
            .unwrap_or((self.content.len(), self.content.len()));
        let from = from.min(self.content.len());
        let to = to.min(self.content.len()).max(from);
        let selected = self.content[from..to].to_owned();
        let inner = if selected.is_empty() {
            placeholder.to_owned()
        } else {
            selected
        };
        self.content
            .replace_range(from..to, &format!("{before}{inner}{after}"));
        self.record_markup = true;
        self.refresh_document_metrics();
        let selection_from = from + before.len();
        self.selected_range = Some((selection_from, selection_from + inner.len()));
        self.pending_cursor_range = self.selected_range;
        self.modified = self.content != self.saved_content;
    }

    fn insert_line_prefix(&mut self, prefix: &str) {
        let cursor = self
            .selected_range
            .map(|range| range.1)
            .unwrap_or(self.content.len());
        let start = self.content[..cursor.min(self.content.len())]
            .rfind('\n')
            .map(|index| index + 1)
            .unwrap_or(0);
        self.content.insert_str(start, prefix);
        self.record_markup = true;
        self.refresh_document_metrics();
        self.selected_range = Some((start + prefix.len(), start + prefix.len()));
        self.pending_cursor_range = self.selected_range;
        self.modified = self.content != self.saved_content;
    }

    fn insert_block(&mut self, text: &str) {
        let (from, to) = self
            .selected_range
            .unwrap_or((self.content.len(), self.content.len()));
        let from = from.min(self.content.len());
        let to = to.min(self.content.len()).max(from);
        self.content.replace_range(from..to, text);
        self.record_markup = true;
        self.refresh_document_metrics();
        self.selected_range = Some((from + text.len(), from + text.len()));
        self.pending_cursor_range = self.selected_range;
        self.modified = self.content != self.saved_content;
    }

    fn insert_horizontal_rule(&mut self) {
        let (from, to) = self
            .selected_range
            .unwrap_or((self.content.len(), self.content.len()));
        let from = from.min(self.content.len());
        let to = to.min(self.content.len()).max(from);
        let before = &self.content[..from];
        let after = &self.content[to..];
        let leading_newlines = before.chars().rev().take_while(|ch| *ch == '\n').count();
        let trailing_newlines = after.chars().take_while(|ch| *ch == '\n').count();
        let prefix = if before.is_empty() {
            String::new()
        } else {
            "\n".repeat(2usize.saturating_sub(leading_newlines))
        };
        let suffix = if after.is_empty() {
            "\n".to_owned()
        } else {
            "\n".repeat(2usize.saturating_sub(trailing_newlines))
        };
        self.insert_block(&format!("{prefix}---{suffix}"));
    }

    fn find_next(&mut self, reverse: bool) {
        let length = self.search_matches.len();
        if length == 0 {
            return;
        }
        let current = self
            .search_current_match
            .and_then(|range| self.search_matches.binary_search(&range).ok());
        let next = match (reverse, current) {
            (true, Some(index)) => (index + length - 1) % length,
            (false, Some(index)) => (index + 1) % length,
            (true, None) => length - 1,
            (false, None) => 0,
        };
        let range = self.search_matches[next];
        self.search_current_match = Some(range);
        self.select_source(range);
    }

    fn toggle_outline(&mut self) {
        self.outline_open = !self.outline_open;
        if self.outline_open {
            self.outline = document_tools::headings(&self.content);
        }
    }

    fn handle_shortcuts(&mut self, ctx: &egui::Context) {
        self.handle_list_input(ctx);
        let command = egui::Modifiers::COMMAND;
        let hit = |key| ctx.input_mut(|input| input.consume_key(command, key));
        let save_as = ctx.input_mut(|input| {
            input.modifiers.command
                && input.modifiers.shift
                && input.consume_key(input.modifiers, egui::Key::S)
        });
        if hit(egui::Key::Comma) {
            self.open_settings(ctx);
        } else if save_as {
            self.save_as();
        } else if hit(egui::Key::S) {
            self.save();
        } else if ctx.input_mut(|input| {
            input.consume_key(
                egui::Modifiers::COMMAND | egui::Modifiers::SHIFT,
                egui::Key::O,
            )
        }) {
            self.toggle_outline();
        } else if hit(egui::Key::O) {
            self.ask_for(PendingAction::OpenDialog);
        } else if hit(egui::Key::N) {
            self.ask_for(PendingAction::New);
        } else if hit(egui::Key::H) {
            self.start_find();
            self.replace_open = true;
        } else if ctx.input_mut(|input| {
            input.consume_key(
                egui::Modifiers::COMMAND | egui::Modifiers::SHIFT,
                egui::Key::P,
            )
        }) {
            self.tool_panel = Some(workspace::ToolPanel::commands());
        } else if hit(egui::Key::F) {
            self.start_find();
        } else if hit(egui::Key::B) {
            self.ensure_source_visible();
            self.insert_wrap("**", "**", "bold text");
        } else if hit(egui::Key::I) {
            self.ensure_source_visible();
            self.insert_wrap("*", "*", "italic text");
        } else if ctx.input_mut(|input| input.consume_key(egui::Modifiers::ALT, egui::Key::Z)) {
            self.settings.word_wrap = !self.settings.word_wrap;
        } else if ctx.input_mut(|input| input.consume_key(egui::Modifiers::NONE, egui::Key::F5)) {
            self.settings.view =
                if self.settings.view.at_width(self.workspace_width(ctx)) == WorkspaceView::Write {
                    if self.workspace_width(ctx) < COMPACT_WIDTH {
                        WorkspaceView::Read
                    } else {
                        WorkspaceView::Split
                    }
                } else {
                    WorkspaceView::Write
                };
        } else if ctx.input_mut(|input| input.consume_key(egui::Modifiers::NONE, egui::Key::F6)) {
            self.settings.view =
                if self.settings.view.at_width(self.workspace_width(ctx)) == WorkspaceView::Read {
                    WorkspaceView::Split
                } else {
                    WorkspaceView::Read
                };
        } else if ctx.input_mut(|input| input.consume_key(egui::Modifiers::NONE, egui::Key::F11)) {
            self.full_screen = !self.full_screen;
            ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(self.full_screen));
        }
    }

    fn handle_list_input(&mut self, ctx: &egui::Context) {
        use document_tools::ListKey;
        if self.settings.view == WorkspaceView::Read
            || self.source_editor_id.is_none()
            || ctx.memory(|memory| memory.focused()) != self.source_editor_id
        {
            return;
        }
        let Some((caret, end)) = self.selected_range else {
            return;
        };
        if caret != end {
            return;
        }
        let keys = [
            (egui::Key::Enter, egui::Modifiers::NONE, ListKey::Enter),
            (egui::Key::Tab, egui::Modifiers::SHIFT, ListKey::Outdent),
            (egui::Key::Tab, egui::Modifiers::NONE, ListKey::Indent),
        ];
        for (key, modifiers, action) in keys {
            let pressed = ctx.input(|input| input.modifiers == modifiers && input.key_pressed(key));
            if pressed {
                if let Some((text, caret)) = document_tools::edit_list(&self.content, caret, action)
                {
                    ctx.input_mut(|input| input.consume_key(modifiers, key));
                    self.apply_document_text(text, caret);
                }
                break;
            }
        }
    }

    fn ensure_source_visible(&mut self) {
        if self.settings.view == WorkspaceView::Read {
            self.settings.view = WorkspaceView::Write;
        }
    }

    fn start_find(&mut self) {
        self.ensure_source_visible();
        self.search_open = true;
        self.request_search_focus = true;
    }

    fn run_editor_history(&mut self, redo: bool) {
        self.ensure_source_visible();
        if self.editor_snapshot != self.content {
            return;
        }
        let changed = if redo {
            self.shaped_editor.redo()
        } else {
            self.shaped_editor.undo()
        };
        if changed {
            self.sync_source_from_editor();
        }
    }

    fn sync_source_from_editor(&mut self) {
        self.content = self.shaped_editor.text();
        self.modified = self.content != self.saved_content;
        self.editor_snapshot.clone_from(&self.content);
        self.refresh_document_metrics();
    }

    fn reload_current(&mut self) {
        if let Some(path) = self.file_path.clone() {
            self.open_path(path);
        }
    }

    #[allow(dead_code)]
    fn editor_legacy(&mut self, ui: &mut egui::Ui) -> Option<f32> {
        ui.visuals_mut().widgets.noninteractive.weak_bg_fill =
            Color32::from_gray(if self.settings.dark { 210 } else { 30 });
        let editor_label_id = ui
            .horizontal(|ui| {
                let label = ui.label(
                    RichText::new(tr(ui, "MARKDOWN SOURCE"))
                        .small()
                        .strong()
                        .color(if self.settings.dark {
                            Color32::from_rgb(150, 150, 150)
                        } else {
                            Color32::from_rgb(100, 100, 100)
                        }),
                );
                if self.modified {
                    ui.label(
                        RichText::new(tr(ui, "Modified"))
                            .small()
                            .color(Color32::from_rgb(220, 160, 60)),
                    );
                }
                label.id
            })
            .inner;
        ui.add_space(5.0);

        let lines = self.line_count;
        let line_height = ui.fonts(|fonts| fonts.row_height(&self.editor_font()));
        let requested_scroll = self.pending_editor_scroll.take();
        let mut scroll = if self.settings.word_wrap {
            egui::ScrollArea::vertical()
        } else {
            egui::ScrollArea::both()
        }
        .id_salt("source-scroll")
        .auto_shrink([false, false]);
        if let Some(offset) = requested_scroll {
            scroll = scroll.vertical_scroll_offset(offset);
        }
        let scroll_output = scroll.show(ui, |ui| {
            ui.with_layout(Layout::left_to_right(Align::TOP), |ui| {
                let height = (lines as f32 * line_height).max(ui.clip_rect().height());
                if self.settings.line_numbers {
                    let (rect, _) =
                        ui.allocate_exact_size(egui::vec2(38.0, height), egui::Sense::hover());
                    let color = if self.settings.dark {
                        Color32::from_rgb(125, 125, 125)
                    } else {
                        Color32::from_rgb(145, 145, 145)
                    };
                    let clip_rect = ui.clip_rect();
                    let first_visible = ((clip_rect.top() - rect.top() - 4.0) / line_height)
                        .floor()
                        .max(0.0) as usize;
                    let end_visible = ((clip_rect.bottom() - rect.top() - 4.0) / line_height)
                        .ceil()
                        .max(0.0) as usize;
                    for line in first_visible.min(lines)..end_visible.min(lines) {
                        let pos = egui::pos2(
                            rect.right() - 5.0,
                            rect.top() + line as f32 * line_height + 4.0,
                        );
                        ui.painter().text(
                            pos,
                            Align2::RIGHT_TOP,
                            (line + 1).to_string(),
                            FontId::new(
                                (self.settings.font_size * 0.82).max(12.0),
                                FontFamily::Monospace,
                            ),
                            color,
                        );
                    }
                }

                let editor_font = self.editor_font();
                let dark = self.settings.dark;
                let rtl = self.settings.rtl;
                let wrap = self.settings.word_wrap;
                let search_query = self.search_query.clone();
                let current_search_match = self.search_current_match;
                let font_for_layouter = editor_font.clone();
                let mut layouter = move |ui: &egui::Ui, text: &str, wrap_width: f32| {
                    let mut job = egui::text::LayoutJob::default();
                    let mut line_start = 0;
                    for line in text.split_inclusive('\n') {
                        let trimmed = line.trim_start();
                        let mut format = egui::TextFormat::default();
                        format.font_id = font_for_layouter.clone();
                        format.color = if dark {
                            Color32::from_rgb(212, 212, 212)
                        } else {
                            Color32::from_rgb(30, 30, 30)
                        };
                        if trimmed.starts_with('#') {
                            format.color = if dark {
                                Color32::from_rgb(86, 156, 214)
                            } else {
                                Color32::from_rgb(5, 80, 174)
                            };
                        } else if trimmed.starts_with('>') {
                            format.color = if dark {
                                Color32::from_rgb(106, 153, 85)
                            } else {
                                Color32::from_rgb(75, 85, 99)
                            };
                            format.italics = true;
                        } else if trimmed.starts_with("- ")
                            || trimmed.starts_with("* ")
                            || trimmed.starts_with("+ ")
                            || trimmed.starts_with("1. ")
                        {
                            format.color = if dark {
                                Color32::from_rgb(220, 220, 170)
                            } else {
                                Color32::from_rgb(102, 57, 186)
                            };
                        } else if trimmed.starts_with("```") {
                            format.color = if dark {
                                Color32::from_rgb(156, 220, 254)
                            } else {
                                Color32::from_rgb(0, 103, 163)
                            };
                        }
                        append_search_highlights(
                            &mut job,
                            line,
                            line_start,
                            &search_query,
                            current_search_match,
                            &format,
                            dark,
                        );
                        line_start += line.len();
                    }
                    job.wrap.max_width = if wrap { wrap_width } else { f32::INFINITY };
                    job.halign = if rtl { Align::Max } else { Align::Min };
                    let mut galley = ui.fonts(|fonts| fonts.layout_job(job));
                    if rtl && galley.rect.left() < 0.0 {
                        // egui right-aligns each row around x=0. Move the galley into
                        // positive coordinates so TextEdit can clip and hit-test it.
                        let offset = -galley.rect.left();
                        let translation = egui::vec2(offset, 0.0);
                        let galley = Arc::make_mut(&mut galley);
                        galley.rect = galley.rect.translate(translation);
                        galley.mesh_bounds = galley.mesh_bounds.translate(translation);
                        for row in &mut galley.rows {
                            row.rect = row.rect.translate(translation);
                            row.visuals.mesh_bounds =
                                row.visuals.mesh_bounds.translate(translation);
                            for glyph in &mut row.glyphs {
                                glyph.pos.x += offset;
                            }
                            for vertex in &mut row.visuals.mesh.vertices {
                                vertex.pos.x += offset;
                            }
                        }
                    }
                    galley
                };

                let desired_height = (lines as f32 * line_height).max(ui.clip_rect().height());
                let mut edit = egui::TextEdit::multiline(&mut self.content)
                    .id_source("markdown-source")
                    .font(editor_font)
                    .desired_width(ui.available_width())
                    .desired_rows(lines)
                    .horizontal_align(if rtl { Align::Max } else { Align::Min })
                    .hint_text("Start writing Markdown…")
                    .frame(false)
                    .layouter(&mut layouter);
                if !wrap {
                    edit = edit.code_editor();
                }
                let mut output = ui
                    .allocate_ui_with_layout(
                        egui::vec2(ui.available_width(), desired_height),
                        Layout::top_down_justified(Align::Min),
                        |ui| edit.show(ui),
                    )
                    .inner;
                output.response = output.response.labelled_by(editor_label_id);
                if output.response.changed() {
                    self.modified = self.content != self.saved_content;
                    self.refresh_document_metrics();
                }
                if let Some((from, to)) = self.pending_cursor_range.take() {
                    let start = self.content[..from.min(self.content.len())].chars().count();
                    let end = self.content[..to.min(self.content.len())].chars().count();
                    output
                        .state
                        .cursor
                        .set_char_range(Some(egui::text::CCursorRange::two(
                            egui::text::CCursor::new(start),
                            egui::text::CCursor::new(end),
                        )));
                    output.state.store(ui.ctx(), output.response.id);
                    ui.ctx()
                        .memory_mut(|memory| memory.request_focus(output.response.id));
                    self.selected_range = Some((from, to));
                } else if let Some(cursor) = output.cursor_range {
                    let chars = cursor.as_sorted_char_range();
                    let start = char_to_byte(&self.content, chars.start);
                    let end = char_to_byte(&self.content, chars.end);
                    self.selected_range = Some((start, end));
                    let prefix = &self.content[..end.min(self.content.len())];
                    self.cursor_line = prefix.bytes().filter(|byte| *byte == b'\n').count() + 1;
                    self.cursor_col = prefix.rsplit('\n').next().unwrap_or("").chars().count() + 1;
                }
            });
        });
        let offset = scroll_output.state.offset.y;
        let max_offset =
            (scroll_output.content_size.y - scroll_output.inner_rect.height()).max(0.0);
        let moved = (offset - self.editor_scroll).abs() > 0.5 && requested_scroll.is_none();
        self.editor_scroll = offset;
        self.editor_scroll_max = max_offset;
        (moved && max_offset > 0.0).then(|| (offset / max_offset).clamp(0.0, 1.0))
    }

    fn editor(&mut self, ui: &mut egui::Ui) -> Option<f32> {
        let dark = self.settings.dark;
        let rtl = self.settings.rtl;
        let font_size = self.settings.font_size;
        let font_family = self.settings.font_family.clone();
        let palette = self.settings.palette();
        let label_id = ui
            .label(
                RichText::new(tr(ui, "Source"))
                    .size(13.0)
                    .strong()
                    .color(palette.muted),
            )
            .id;
        ui.add_space(12.0);

        let requested_scroll = self.pending_editor_scroll.take();
        let mut scroll = if self.settings.word_wrap {
            egui::ScrollArea::vertical()
        } else {
            egui::ScrollArea::both()
        }
        .id_salt("source-scroll")
        .auto_shrink([false, false]);
        if let Some(offset) = requested_scroll {
            scroll = scroll.vertical_scroll_offset(offset);
        }
        let scroll_output = scroll.show(ui, |ui| {
            ui.with_layout(Layout::left_to_right(Align::TOP), |ui| {
                let gutter = self.settings.line_numbers.then(|| {
                    let digits = self.line_count.max(1).ilog10() + 1;
                    let width = ((digits + 1) as f32 * font_size * 0.62).max(27.0);
                    ui.allocate_exact_size(egui::vec2(width, 0.0), egui::Sense::hover())
                        .0
                });

                let content_changed = self.editor_snapshot != self.content;
                let style_changed = self.editor_font_snapshot != font_family
                    || (self.editor_size_snapshot - font_size).abs() > f32::EPSILON
                    || self.editor_dark_snapshot != dark
                    || self.editor_color_snapshot != palette.text
                    || self.editor_accent_snapshot != palette.accent;
                let pending_range = self.pending_cursor_range.take();
                let (old_cursor, old_selection) = self.shaped_editor.cursor_and_selection_bytes();
                if content_changed || style_changed {
                    let color = shaped_color(palette.text);
                    let attrs = ShapedAttrs::new()
                        .family(ShapedFamily::Name(&font_family))
                        .color(color);
                    if self.record_markup {
                        self.shaped_editor.set_plain_text_with_history(
                            &self.content,
                            attrs,
                            &mut self.shaped_font_system,
                            pending_range.map_or(old_cursor, |(_, end)| end),
                        );
                        self.record_markup = false;
                    } else {
                        self.shaped_editor.set_plain_text(
                            &self.content,
                            attrs,
                            Shaping::Advanced,
                            &mut self.shaped_font_system,
                        );
                    }
                    let line_attributes =
                        editor_line_attributes(&self.content, &font_family, dark, palette);
                    self.shaped_editor
                        .set_line_attributes(&line_attributes, &mut self.shaped_font_system);
                    self.editor_snapshot.clone_from(&self.content);
                    self.editor_font_snapshot.clone_from(&font_family);
                    self.editor_size_snapshot = font_size;
                    self.editor_dark_snapshot = dark;
                    self.editor_color_snapshot = palette.text;
                    self.editor_accent_snapshot = palette.accent;
                    let range = pending_range
                        .or(old_selection)
                        .unwrap_or((old_cursor, old_cursor));
                    self.shaped_editor.set_selection_bytes(range.0, range.1);
                } else if let Some((start, end)) = pending_range {
                    self.shaped_editor.set_selection_bytes(start, end);
                }

                let search_selection = if self.search_open && !self.search_query.is_empty() {
                    self.search_current_match
                } else {
                    None
                };
                let move_to_search_match =
                    search_selection != self.editor_search_selection && search_selection.is_some();
                if search_selection != self.editor_search_selection {
                    self.editor_search_selection = search_selection;
                    if let Some((start, end)) = search_selection {
                        self.shaped_editor.set_selection_bytes(start, end);
                    }
                }

                self.shaped_editor.set_layout_mode(EditorLayout {
                    wrap: self.settings.word_wrap,
                });
                self.shaped_editor.set_font_size(
                    font_size,
                    LineHeight::Relative(1.4),
                    &mut self.shaped_font_system,
                );
                self.shaped_editor
                    .set_alignment(if rtl { Some(ShapedAlign::Right) } else { None });

                let atlas = self
                    .shaped_atlas
                    .get_or_insert_with(|| TextureAtlas::new(ui.ctx().clone(), Color32::WHITE));
                let response = self.shaped_editor.ui(
                    ui,
                    &mut self.shaped_font_system,
                    &mut self.shaped_swash_cache,
                    atlas,
                    NoContextMenu,
                );
                atlas.trim();
                let response = response.labelled_by(label_id);
                self.source_editor_id = Some(response.id);
                let jump_to_cursor = std::mem::take(&mut self.jump_to_cursor);
                if move_to_search_match || jump_to_cursor {
                    ui.scroll_to_rect(
                        self.shaped_editor
                            .cursor_rect(response.rect.min, ui.ctx().pixels_per_point()),
                        None,
                    );
                }
                if let Some(gutter) = gutter {
                    let scale = ui.ctx().pixels_per_point();
                    let clip = ui.clip_rect();
                    let mut previous = None;
                    self.shaped_editor.editor().with_buffer(|buffer| {
                        for run in buffer.layout_runs() {
                            let first_in_line = previous.replace(run.line_i) != Some(run.line_i);
                            let y = response.rect.top()
                                + (run.line_top + run.line_height * 0.5) / scale;
                            if y > clip.bottom() {
                                break;
                            }
                            if first_in_line && y >= clip.top() {
                                ui.painter().text(
                                    egui::pos2(gutter.right() - 4.0, y),
                                    Align2::RIGHT_CENTER,
                                    (run.line_i + 1).to_string(),
                                    FontId::monospace((font_size - 1.0).max(11.0)),
                                    palette.muted,
                                );
                            }
                        }
                    });
                }
                if self.content.is_empty() {
                    let prompt_color = ui.visuals().weak_text_color();
                    let (position, align) = if rtl {
                        (
                            response.rect.right_top() - egui::vec2(8.0, -5.0),
                            Align2::RIGHT_TOP,
                        )
                    } else {
                        (
                            response.rect.left_top() + egui::vec2(8.0, 5.0),
                            Align2::LEFT_TOP,
                        )
                    };
                    ui.painter().text(
                        position,
                        align,
                        "Start writing Markdown…",
                        FontId::new(font_size, FontFamily::Name(EDITOR_FONT_FAMILY.into())),
                        prompt_color,
                    );
                }

                if self.shaped_editor.changed_this_frame() {
                    self.sync_source_from_editor();
                }
                ui.ctx().accesskit_node_builder(response.id, |node| {
                    node.set_role(egui::accesskit::Role::MultilineTextInput);
                    node.set_label("Markdown source");
                    node.set_value(self.content.as_str());
                });
                let (cursor, selection) = self.shaped_editor.cursor_and_selection_bytes();
                self.selected_range = Some(selection.unwrap_or((cursor, cursor)));
                let cursor = cursor.min(self.content.len());
                let cursor = (0..=cursor)
                    .rev()
                    .find(|index| self.content.is_char_boundary(*index))
                    .unwrap_or(0);
                let prefix = &self.content[..cursor];
                self.cursor_line = prefix.bytes().filter(|byte| *byte == b'\n').count() + 1;
                self.cursor_col = prefix.rsplit('\n').next().unwrap_or("").chars().count() + 1;
            });
        });
        let offset = scroll_output.state.offset.y;
        let max_offset =
            (scroll_output.content_size.y - scroll_output.inner_rect.height()).max(0.0);
        let moved = (offset - self.editor_scroll).abs() > 0.5 && requested_scroll.is_none();
        self.editor_scroll = offset;
        self.editor_scroll_max = max_offset;
        (moved && max_offset > 0.0).then(|| (offset / max_offset).clamp(0.0, 1.0))
    }

    fn preview(&mut self, ui: &mut egui::Ui) -> Option<f32> {
        let palette = self.settings.palette();
        let (header, controls) = if localization::is_persian(ui.ctx()) {
            (
                Layout::right_to_left(Align::Center),
                Layout::left_to_right(Align::Center),
            )
        } else {
            (
                Layout::left_to_right(Align::Center),
                Layout::right_to_left(Align::Center),
            )
        };
        ui.allocate_ui_with_layout(
            egui::vec2(ui.available_width(), ui.spacing().interact_size.y),
            header,
            |ui| {
                ui.label(
                    RichText::new(tr(ui, "Preview"))
                        .size(13.0)
                        .strong()
                        .color(palette.muted),
                );
                ui.with_layout(controls, |ui| {
                    let button = egui::Button::new(tr(ui, "Full width"))
                        .selected(self.settings.full_width_preview);
                    if ui.add(button).clicked() {
                        self.settings.full_width_preview = !self.settings.full_width_preview;
                    }
                });
            },
        );
        ui.add_space(12.0);

        let body_font = FontId::new(
            self.settings.font_size,
            FontFamily::Name(EDITOR_FONT_FAMILY.into()),
        );
        ui.style_mut()
            .text_styles
            .insert(TextStyle::Body, body_font.clone());
        ui.style_mut()
            .text_styles
            .insert(TextStyle::Monospace, body_font);
        let requested_scroll = self.pending_preview_scroll.take();
        let mut scroll = egui::ScrollArea::vertical()
            .id_salt("preview-scroll")
            .auto_shrink([false, false]);
        if let Some(offset) = requested_scroll {
            scroll = scroll.vertical_scroll_offset(offset);
        }
        let result = scroll.show(ui, |ui| {
            let reading_width = self.settings.preview_width(ui.available_width());
            ui.vertical_centered(|ui| {
                ui.allocate_ui_with_layout(
                    egui::vec2(reading_width, 0.0),
                    Layout::top_down(Align::Min),
                    |ui| {
                        ui.set_width(reading_width);
                        self.preview_document(ui);
                    },
                );
            });
        });
        let offset = result.state.offset.y;
        let max_offset = (result.content_size.y - result.inner_rect.height()).max(0.0);
        let moved = (offset - self.preview_scroll).abs() > 0.5 && requested_scroll.is_none();
        self.preview_scroll = offset;
        self.preview_scroll_max = max_offset;
        (moved && max_offset > 0.0).then(|| (offset / max_offset).clamp(0.0, 1.0))
    }

    fn preview_document(&mut self, ui: &mut egui::Ui) {
        let heading_target = self.preview_heading.take();
        if self.content.trim().is_empty() {
            ui.add_space(20.0);
            let align = if self.settings.rtl {
                Align::Max
            } else {
                Align::Min
            };
            ui.add_sized(
                egui::vec2(ui.available_width(), 0.0),
                egui::Label::new(RichText::new(tr(ui, "Preview appears as you write.")).weak())
                    .wrap()
                    .halign(align),
            );
        } else if self.settings.rtl || contains_rtl_script(&self.content) {
            self.rtl_renderer.show(
                ui,
                &self.content,
                self.file_path.as_deref(),
                self.settings.font_family.clone(),
                self.settings.font_size,
                self.settings.dark,
                self.settings.rtl,
                heading_target,
            );
        } else {
            CommonMarkViewer::new()
                .scroll_to_heading(heading_target)
                .default_implicit_uri_scheme(markdown_image_base(self.file_path.as_deref()))
                .show(ui, &mut self.commonmark_cache, &self.content);
        }
    }

    fn confirm_dialog(&mut self, ctx: &egui::Context) {
        if !self.confirm_discard || self.last_error.is_some() {
            return;
        }
        let modal_id = egui::Id::new("unsaved-changes-modal");
        let modal = egui::Modal::new(modal_id)
            .area(egui::Modal::default_area(modal_id).fade_in(false))
            .show(ctx, |ui| {
                ui.set_min_width(260.0);
                ui.heading(tr(ui, "Unsaved changes"));
                ui.label(tr(ui, "Save your changes before continuing?"));
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    let save = ui.button(tr(ui, "Save")).clicked();
                    let discard = ui.button(tr(ui, "Discard")).clicked();
                    if discard || (save && self.save()) {
                        self.confirm_discard = false;
                        match self.pending_action.take() {
                            Some(PendingAction::Exit) => self.close_window(ctx),
                            Some(action) => self.run_action(action),
                            None => {}
                        }
                    }
                    if ui.button(tr(ui, "Cancel")).clicked() {
                        self.confirm_discard = false;
                        self.pending_action = None;
                    }
                });
            });
        if modal.should_close() {
            self.confirm_discard = false;
            self.pending_action = None;
        }
    }

    fn close_window(&mut self, ctx: &egui::Context) {
        self.close_approved = true;
        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
    }

    fn follow_heading_link(&mut self, ctx: &egui::Context) {
        let mut target = None;
        ctx.output_mut(|output| {
            output.commands.retain(|command| {
                if let egui::OutputCommand::OpenUrl(link) = command {
                    if let Some(anchor) = link.url.strip_prefix('#') {
                        target = Some(anchor.to_owned());
                        return false;
                    }
                }
                true
            });
        });
        if let Some(target) = target {
            let headings = document_tools::headings(&self.content);
            if let Some(index) = document_tools::heading_anchors(&headings)
                .iter()
                .position(|anchor| anchor == &target)
            {
                self.preview_heading = Some(index);
                let offset = headings[index].range.start;
                self.select_source((offset, offset));
                ctx.request_repaint();
            }
        }
    }

    fn register_association(&mut self) {
        #[cfg(windows)]
        match register_markdown_association() {
            Ok(()) => {
                self.last_error = Some("Registered .md and .markdown with mark-dawn.".to_owned())
            }
            Err(error) => {
                self.last_error = Some(format!("Could not register file association: {error}"))
            }
        }
    }
}

impl eframe::App for MarkdownApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        localization::set_language(ctx, self.settings.language);
        let loaded_fonts = self
            .font_load_receiver
            .as_ref()
            .and_then(|receiver| receiver.try_recv().ok());
        if let Some((font_db, font_families)) = loaded_fonts {
            self.font_db = font_db;
            self.font_families = font_families;
            self.font_load_receiver = None;
            self.apply_font(ctx);
        }

        if self.settings.auto_theme {
            let now = ctx.input(|input| input.time);
            if now - self.last_system_theme_check >= 3.0 {
                self.last_system_theme_check = now;
                let system_dark = system_uses_dark_theme();
                if system_dark != self.settings.dark {
                    self.settings.dark = system_dark;
                    self.apply_theme(ctx);
                }
            }
            ctx.request_repaint_after(Duration::from_secs_f64(
                (3.0 - (now - self.last_system_theme_check)).max(0.01),
            ));
        }
        if !self.close_approved && ctx.input(|input| input.viewport().close_requested()) {
            if self.confirm_discard {
                ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            } else if self.modified {
                ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
                self.pending_action = Some(PendingAction::Exit);
                self.confirm_discard = true;
            }
        }
        if !self.confirm_discard
            && !self.settings_open
            && self.insert_draft.is_none()
            && self.tool_panel.is_none()
            && !self.solo.active()
        {
            self.handle_shortcuts(ctx);
        }

        if !self.confirm_discard
            && !self.settings_open
            && self.insert_draft.is_none()
            && self.tool_panel.is_none()
            && !self.solo.active()
        {
            if let Some(path) = ctx.input(|input| {
                input
                    .raw
                    .dropped_files
                    .first()
                    .and_then(|file| file.path.clone())
            }) {
                self.open_path(path);
            }
        }

        let title = self.title();
        if title != self.last_title {
            ctx.send_viewport_cmd(egui::ViewportCommand::Title(title.clone()));
            self.last_title = title;
        }

        let palette = self.settings.palette();
        let rail = || {
            egui::Frame::new()
                .fill(palette.chrome)
                .inner_margin(egui::Margin::symmetric(14, 8))
        };
        let solo_active = self.solo.active();
        if solo_active {
            self.show_solo(ctx);
        } else {
            egui::TopBottomPanel::top("toolbar")
                .frame(rail())
                .show(ctx, |ui| self.toolbar(ui, ctx));
            egui::TopBottomPanel::bottom("status-bar")
                .frame(rail().inner_margin(egui::Margin::symmetric(14, 5)))
                .show(ctx, |ui| self.status_bar(ui));

            if self.outline_open {
                self.outline_panel(ctx);
            }
            let source_frame = egui::Frame::new()
                .fill(palette.source)
                .inner_margin(egui::Margin::symmetric(18, 14));
            let preview_frame = egui::Frame::new()
                .fill(palette.paper)
                .inner_margin(egui::Margin::symmetric(22, 14));
            let mut editor_scroll_ratio = None;
            let mut preview_scroll_ratio = None;
            let width = ctx.available_rect().width();
            let explicit_navigation = self.preview_heading.is_some() && self.jump_to_cursor;
            let view = self.settings.view.at_width(width);
            if view == WorkspaceView::Split {
                let split_id = egui::Id::new("editor-pane");
                let panel = egui::SidePanel::left(split_id)
                    .frame(source_frame)
                    .width_range(280.0..=(width - 320.0).max(280.0))
                    .default_width(width * self.settings.split_ratio)
                    .show(ctx, |ui| self.editor(ui));
                editor_scroll_ratio = panel.inner;
                if ctx
                    .read_response(split_id.with("__resize"))
                    .is_some_and(|response| response.drag_stopped())
                {
                    self.settings.split_ratio =
                        (panel.response.rect.width() / width).clamp(0.25, 0.75);
                }
            }
            if view == WorkspaceView::Write {
                editor_scroll_ratio = egui::CentralPanel::default()
                    .frame(source_frame)
                    .show(ctx, |ui| self.editor(ui))
                    .inner;
            } else {
                preview_scroll_ratio = egui::CentralPanel::default()
                    .frame(preview_frame)
                    .show(ctx, |ui| self.preview(ui))
                    .inner;
            }

            if self.settings.scroll_linked && view == WorkspaceView::Split && !explicit_navigation {
                if let Some(ratio) = editor_scroll_ratio {
                    self.pending_preview_scroll = Some(ratio * self.preview_scroll_max);
                } else if let Some(ratio) = preview_scroll_ratio {
                    self.pending_editor_scroll = Some(ratio * self.editor_scroll_max);
                }
            } else {
                self.pending_editor_scroll = None;
                self.pending_preview_scroll = None;
            }
        }
        if let Some(message) = self.last_error.clone() {
            egui::Window::new("mark-dawn")
                .collapsible(false)
                .resizable(false)
                .anchor(Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
                .show(ctx, |ui| {
                    ui.label(message);
                    if ui.button(tr(ui, "OK")).clicked() {
                        self.last_error = None;
                    }
                });
        }
        self.show_settings(ctx);
        self.show_insert_dialog(ctx);
        self.show_tool_panel(ctx);
        self.confirm_dialog(ctx);
        self.follow_heading_link(ctx);
        self.popup_effect.paint(ctx, self.settings.overlay_blur);

        if self.settings != self.saved_settings {
            if self.settings.font_family != self.saved_settings.font_family
                || self.settings.ui_font != self.saved_settings.ui_font
                || self.settings.language != self.saved_settings.language
            {
                self.apply_font(ctx);
            }
            if self.settings.dark != self.saved_settings.dark
                || self.settings.theme != self.saved_settings.theme
                || self.settings.theme_contrast != self.saved_settings.theme_contrast
                || self.settings.custom_colors != self.saved_settings.custom_colors
                || self.settings.overlay_opacity != self.saved_settings.overlay_opacity
            {
                self.apply_theme(ctx);
            }
            self.save_settings();
        }
    }

    fn on_exit(&mut self, gl: Option<&eframe::glow::Context>) {
        if let Some(gl) = gl {
            self.popup_effect.release(gl);
        }
    }
}

fn markdown_file_dialog() -> rfd::FileDialog {
    rfd::FileDialog::new()
        .add_filter("Markdown files", &["md", "markdown"])
        .add_filter("All files", &["*"])
}

#[cfg(windows)]
fn system_prefers_reduced_motion() -> bool {
    #[link(name = "user32")]
    unsafe extern "system" {
        fn SystemParametersInfoW(
            action: u32,
            parameter: u32,
            output: *mut std::ffi::c_void,
            flags: u32,
        ) -> i32;
    }

    const SPI_GETCLIENTAREAANIMATION: u32 = 0x1042;
    let mut animations_enabled = 1_i32;
    let succeeded = unsafe {
        SystemParametersInfoW(
            SPI_GETCLIENTAREAANIMATION,
            0,
            (&mut animations_enabled as *mut i32).cast(),
            0,
        )
    };
    succeeded != 0 && animations_enabled == 0
}

#[cfg(not(windows))]
fn system_prefers_reduced_motion() -> bool {
    false
}

#[cfg(windows)]
fn system_uses_dark_theme() -> bool {
    use winreg::enums::HKEY_CURRENT_USER;
    use winreg::RegKey;

    RegKey::predef(HKEY_CURRENT_USER)
        .open_subkey("Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize")
        .and_then(|key| key.get_value::<u32, _>("AppsUseLightTheme"))
        .map(|uses_light_theme| uses_light_theme == 0)
        .unwrap_or(false)
}

#[cfg(not(windows))]
fn system_uses_dark_theme() -> bool {
    false
}

fn contains_rtl_script(text: &str) -> bool {
    text.chars().any(|character| {
        matches!(
            character as u32,
            0x0590..=0x08FF | 0xFB1D..=0xFDFF | 0xFE70..=0xFEFF | 0x1EE00..=0x1EEFF
        )
    })
}

fn editor_line_attributes<'a>(
    content: &str,
    font_family: &'a str,
    dark: bool,
    palette: Palette,
) -> Vec<ShapedAttrs<'a>> {
    content
        .lines()
        .map(|line| {
            let trimmed = line.trim_start();
            let (color, italic) = if trimmed.starts_with('#') {
                (palette.accent, false)
            } else if trimmed.starts_with('>') {
                (
                    if dark {
                        Color32::from_rgb(106, 153, 85)
                    } else {
                        Color32::from_rgb(75, 85, 99)
                    },
                    true,
                )
            } else if trimmed.starts_with("- ")
                || trimmed.starts_with("* ")
                || trimmed.starts_with("+ ")
                || trimmed.starts_with("1. ")
            {
                (
                    if dark {
                        Color32::from_rgb(220, 220, 170)
                    } else {
                        Color32::from_rgb(102, 57, 186)
                    },
                    false,
                )
            } else if trimmed.starts_with("```") {
                (
                    if dark {
                        Color32::from_rgb(156, 220, 254)
                    } else {
                        Color32::from_rgb(0, 103, 163)
                    },
                    false,
                )
            } else {
                (palette.text, false)
            };
            ShapedAttrs::new()
                .family(ShapedFamily::Name(font_family))
                .color(ShapedColor::rgba(
                    color.r(),
                    color.g(),
                    color.b(),
                    color.a(),
                ))
                .style(if italic {
                    cosmic_text::Style::Italic
                } else {
                    cosmic_text::Style::Normal
                })
        })
        .collect()
}

fn shaped_color(color: Color32) -> ShapedColor {
    ShapedColor::rgb(color.r(), color.g(), color.b())
}

fn quantity_label(count: usize, singular: &str, plural: &str) -> String {
    format!("{count} {}", if count == 1 { singular } else { plural })
}

fn append_search_highlights(
    job: &mut egui::text::LayoutJob,
    line: &str,
    line_start: usize,
    query: &str,
    current_match: Option<(usize, usize)>,
    base_format: &egui::TextFormat,
    dark: bool,
) {
    if query.is_empty() {
        job.append(line, 0.0, base_format.clone());
        return;
    }

    let mut search_from = 0;
    while let Some(relative_start) = line[search_from..].find(query) {
        let match_start = search_from + relative_start;
        let match_end = match_start + query.len();
        if match_start > search_from {
            job.append(&line[search_from..match_start], 0.0, base_format.clone());
        }

        let absolute_match = (line_start + match_start, line_start + match_end);
        let is_current = current_match == Some(absolute_match);
        let mut highlight_format = base_format.clone();
        highlight_format.color = if dark {
            Color32::WHITE
        } else {
            Color32::from_rgb(25, 25, 25)
        };
        highlight_format.background = match (dark, is_current) {
            (true, true) => Color32::from_rgb(118, 90, 0),
            (true, false) => Color32::from_rgb(78, 66, 20),
            (false, true) => Color32::from_rgb(255, 209, 102),
            (false, false) => Color32::from_rgb(255, 240, 179),
        };
        job.append(query, 0.0, highlight_format);
        search_from = match_end;
    }

    if search_from < line.len() {
        job.append(&line[search_from..], 0.0, base_format.clone());
    }
}

fn char_to_byte(text: &str, char_index: usize) -> usize {
    text.char_indices()
        .nth(char_index)
        .map(|(byte_index, _)| byte_index)
        .unwrap_or(text.len())
}

fn markdown_image_base(document_path: Option<&Path>) -> String {
    let current_dir = std::env::current_dir().unwrap_or_else(|_| Path::new(".").to_path_buf());
    let document_dir = document_path
        .and_then(Path::parent)
        .unwrap_or_else(|| Path::new(""));
    let path = current_dir
        .join(document_dir)
        .to_string_lossy()
        .replace('\\', "/");
    let path = path.trim_end_matches('/');
    if path.starts_with('/') {
        format!("file://{path}/")
    } else {
        format!("file:///{path}/")
    }
}

#[cfg(windows)]
fn register_markdown_association() -> Result<(), Box<dyn std::error::Error>> {
    use winreg::enums::HKEY_CURRENT_USER;
    use winreg::RegKey;

    let exe = std::env::current_exe()?;
    let classes = RegKey::predef(HKEY_CURRENT_USER)
        .open_subkey_with_flags("Software\\Classes", winreg::enums::KEY_WRITE)?;
    for extension in [".md", ".markdown"] {
        let (extension_key, _) = classes.create_subkey(extension)?;
        extension_key.set_value("", &"mark-dawn.markdown")?;
    }
    let (program, _) = classes.create_subkey("mark-dawn.markdown")?;
    let (command, _) = program.create_subkey("shell\\open\\command")?;
    command.set_value("", &format!("\"{}\" \"%1\"", exe.display()))?;
    Ok(())
}

fn app_icon() -> Option<egui::IconData> {
    let image = image::load_from_memory(include_bytes!("../logo.png")).ok()?;
    let rgba = image.to_rgba8();
    Some(egui::IconData {
        rgba: rgba.into_raw(),
        width: image.width(),
        height: image.height(),
    })
}

fn main() -> eframe::Result<()> {
    let initial_path = std::env::args_os().skip(1).map(PathBuf::from).find(|path| {
        path.extension()
            .and_then(|extension| extension.to_str())
            .map(|extension| {
                extension.eq_ignore_ascii_case("md") || extension.eq_ignore_ascii_case("markdown")
            })
            .unwrap_or(false)
    });

    let mut viewport = egui::ViewportBuilder::default()
        .with_title("mark-dawn — Untitled")
        .with_inner_size([1300.0, 840.0])
        .with_min_inner_size([680.0, 440.0])
        .with_drag_and_drop(true);
    if let Some(icon) = app_icon() {
        viewport = viewport.with_icon(Arc::new(icon));
    }
    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };
    eframe::run_native(
        "mark-dawn",
        options,
        Box::new(move |cc| Ok(Box::new(MarkdownApp::new(cc, initial_path)))),
    )
}
