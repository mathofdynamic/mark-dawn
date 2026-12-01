use super::*;

pub(super) const COMPACT_WIDTH: f32 = 770.0;
const CONTROL_HEIGHT: f32 = 32.0;
const MODE_SIZE: egui::Vec2 = egui::vec2(76.0, CONTROL_HEIGHT);
const SETTINGS_WIDTH: f32 = 478.0;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum SettingsPage {
    Themes,
    Appearance,
    Editor,
    Reading,
}

pub(super) enum ToolPanel {
    Commands { query: String, focus: bool },
    Review(Vec<document_tools::ReviewFinding>),
    GoToLine(usize),
}

impl ToolPanel {
    pub fn commands() -> Self {
        Self::Commands {
            query: String::new(),
            focus: true,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum InsertKind {
    Link,
    Image,
    Table,
    Footnote,
}

impl InsertKind {
    fn title(self) -> &'static str {
        match self {
            Self::Link => "Insert link",
            Self::Image => "Insert image",
            Self::Table => "Insert table",
            Self::Footnote => "Insert footnote",
        }
    }
}

pub(super) struct InsertDraft {
    kind: InsertKind,
    selection: (usize, usize),
    label: String,
    destination: String,
    rows: usize,
    columns: usize,
    paste_cells: bool,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum Theme {
    System,
    Daylight,
    Graphite,
    Sepia,
    Midnight,
    Mint,
    Lagoon,
    Glacier,
    Lavender,
    Orchid,
    Rose,
    Peach,
    Sand,
    Sage,
    Slate,
    Dusk,
    Ocean,
    Pine,
    Cocoa,
    Ink,
    Custom,
}

impl Theme {
    const ALL: [Self; 21] = [
        Self::System,
        Self::Daylight,
        Self::Graphite,
        Self::Sepia,
        Self::Midnight,
        Self::Mint,
        Self::Lagoon,
        Self::Glacier,
        Self::Lavender,
        Self::Orchid,
        Self::Rose,
        Self::Peach,
        Self::Sand,
        Self::Sage,
        Self::Slate,
        Self::Dusk,
        Self::Ocean,
        Self::Pine,
        Self::Cocoa,
        Self::Ink,
        Self::Custom,
    ];

    fn label(self) -> &'static str {
        match self {
            Self::System => "System",
            Self::Daylight => "Daylight",
            Self::Graphite => "Graphite",
            Self::Sepia => "Sepia",
            Self::Midnight => "Midnight",
            Self::Mint => "Mint",
            Self::Lagoon => "Lagoon",
            Self::Glacier => "Glacier",
            Self::Lavender => "Lavender",
            Self::Orchid => "Orchid",
            Self::Rose => "Rose",
            Self::Peach => "Peach",
            Self::Sand => "Sand",
            Self::Sage => "Sage",
            Self::Slate => "Slate",
            Self::Dusk => "Dusk",
            Self::Ocean => "Ocean",
            Self::Pine => "Pine",
            Self::Cocoa => "Cocoa",
            Self::Ink => "Ink",
            Self::Custom => "Custom",
        }
    }

    fn dark(self, system_dark: bool, custom: &CustomColors) -> bool {
        match self {
            Self::System => system_dark,
            Self::Custom => luminance(rgb(custom.paper)) < 0.22,
            Self::Graphite
            | Self::Midnight
            | Self::Slate
            | Self::Dusk
            | Self::Ocean
            | Self::Pine
            | Self::Cocoa
            | Self::Ink => true,
            _ => false,
        }
    }

    fn palette(self, system_dark: bool) -> Palette {
        let colors = match self {
            Self::System if system_dark => return Self::Graphite.palette(false),
            Self::System => return Self::Daylight.palette(false),
            Self::Daylight => [
                0xf0f1f4, 0xf7f8fa, 0xfefefe, 0xffffff, 0xd7dbe3, 0x1b2433, 0x526073, 0x2354ae,
                0xe0e5ee, 0xd8e5fb,
            ],
            Self::Graphite => [
                0x202126, 0x24252b, 0x2a2b32, 0x2c2e36, 0x41434e, 0xe9ebf2, 0xadafbc, 0x9bbaff,
                0x373a46, 0x3c4b69,
            ],
            Self::Sepia => [
                0xeee5d7, 0xf4ecdf, 0xfff8ed, 0xfffaf0, 0xd9cbb7, 0x352a20, 0x675747, 0x903d24,
                0xeadcc8, 0xf0d8c5,
            ],
            Self::Midnight => [
                0x171e2c, 0x1b2433, 0x202b3e, 0x232e42, 0x3a4a63, 0xe4edfb, 0xa4b5cd, 0x9dd4ff,
                0x2b3a53, 0x304d6a,
            ],
            Self::Mint => return Palette::seed(0xf2fffb, 0x173735, 0x04626b),
            Self::Lagoon => return Palette::seed(0xe6fbff, 0x133845, 0x176e82),
            Self::Glacier => return Palette::seed(0xf2f7ff, 0x192d47, 0x315e9c),
            Self::Lavender => return Palette::seed(0xf5efff, 0x302650, 0x5d47a2),
            Self::Orchid => return Palette::seed(0xfceefd, 0x442040, 0x883c86),
            Self::Rose => return Palette::seed(0xfff1f4, 0x472331, 0x9d3156),
            Self::Peach => return Palette::seed(0xfff2e7, 0x492b22, 0x963a32),
            Self::Sand => return Palette::seed(0xfff6e6, 0x382c21, 0x805026),
            Self::Sage => return Palette::seed(0xf0f5e5, 0x25352a, 0x3f693d),
            Self::Slate => return Palette::seed(0x263548, 0xe6edf9, 0x9fd3ef),
            Self::Dusk => return Palette::seed(0x372e44, 0xf8eaf8, 0xe6a8d0),
            Self::Ocean => return Palette::seed(0x102e46, 0xe6f5ff, 0x80d8f1),
            Self::Pine => return Palette::seed(0x243832, 0xeaf0e7, 0xa5d5b3),
            Self::Cocoa => return Palette::seed(0x392c28, 0xffeddd, 0xf6be91),
            Self::Ink => return Palette::seed(0x12171a, 0xf0f4f5, 0x65e4df),
            Self::Custom => return CustomColors::default().palette(),
        };
        let [chrome, source, paper, surface, border, text, muted, accent, hover, selected] =
            colors.map(|rgb| Color32::from_rgb((rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8));
        Palette {
            chrome,
            source,
            paper,
            surface,
            border,
            text,
            muted,
            accent,
            hover,
            selected,
        }
    }
}

#[derive(Clone, Copy)]
pub(super) struct Palette {
    pub chrome: Color32,
    pub source: Color32,
    pub paper: Color32,
    surface: Color32,
    pub border: Color32,
    pub text: Color32,
    pub muted: Color32,
    pub accent: Color32,
    hover: Color32,
    selected: Color32,
}

#[derive(Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub(super) struct CustomColors {
    paper: [u8; 3],
    chrome: [u8; 3],
    text: [u8; 3],
    accent: [u8; 3],
}

impl Default for CustomColors {
    fn default() -> Self {
        Self {
            paper: [249, 246, 236],
            chrome: [234, 231, 220],
            text: [45, 44, 41],
            accent: [39, 88, 108],
        }
    }
}

fn rgb([r, g, b]: [u8; 3]) -> Color32 {
    Color32::from_rgb(r, g, b)
}
fn hex(value: u32) -> Color32 {
    rgb([(value >> 16) as u8, (value >> 8) as u8, value as u8])
}

fn mix(a: Color32, b: Color32, amount: f32) -> Color32 {
    let blend = |a: u8, b: u8| (a as f32 + (b as f32 - a as f32) * amount).round() as u8;
    rgb([
        blend(a.r(), b.r()),
        blend(a.g(), b.g()),
        blend(a.b(), b.b()),
    ])
}

fn luminance(color: Color32) -> f32 {
    let channel = |value: u8| {
        let value = value as f32 / 255.0;
        if value <= 0.04045 {
            value / 12.92
        } else {
            ((value + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * channel(color.r()) + 0.7152 * channel(color.g()) + 0.0722 * channel(color.b())
}

fn readable(foreground: Color32, background: Color32, target: f32) -> Color32 {
    let background = luminance(background) + 0.05;
    let contrast = |color| {
        let value = luminance(color) + 0.05;
        value.max(background) / value.min(background)
    };
    let black = Color32::BLACK;
    let white = Color32::WHITE;
    let towards = if contrast(black) >= contrast(white) {
        black
    } else {
        white
    };
    if contrast(foreground) >= target {
        return foreground;
    }
    for portion in 1..=20 {
        let color = mix(foreground, towards, portion as f32 / 20.0);
        if contrast(color) >= target {
            return color;
        }
    }
    towards
}

impl CustomColors {
    fn palette(&self) -> Palette {
        let mut palette = Palette::from_colors(rgb(self.paper), rgb(self.text), rgb(self.accent));
        palette.chrome = mix(palette.paper, rgb(self.chrome), 0.65);
        palette
    }
}

impl Palette {
    fn seed(paper: u32, text: u32, accent: u32) -> Self {
        Self::from_colors(hex(paper), hex(text), hex(accent))
    }

    fn from_colors(paper: Color32, text: Color32, accent: Color32) -> Self {
        let text = readable(text, paper, 5.0);
        let accent = readable(accent, paper, 4.5);
        Self {
            paper,
            text,
            accent,
            chrome: mix(paper, accent, 0.08),
            source: mix(paper, accent, 0.04),
            surface: mix(paper, accent, 0.025),
            border: mix(paper, text, 0.23),
            muted: mix(text, paper, 0.27),
            hover: mix(paper, accent, 0.12),
            selected: mix(paper, accent, 0.20),
        }
    }

    fn adjust_contrast(&mut self, contrast: f32) {
        let contrast = contrast.clamp(-1.0, 1.0);
        if contrast == 0.0 {
            return;
        }
        let aim = if contrast > 0.0 {
            if luminance(self.paper) < 0.22 {
                Color32::WHITE
            } else {
                Color32::BLACK
            }
        } else {
            self.paper
        };
        self.text = readable(mix(self.text, aim, contrast.abs() * 0.25), self.paper, 4.5);
        self.muted = readable(mix(self.muted, aim, contrast.abs() * 0.4), self.paper, 4.5);
        self.accent = readable(
            mix(self.accent, aim, contrast.abs() * 0.25),
            self.paper,
            4.5,
        );
        self.border = mix(
            self.border,
            if contrast > 0.0 {
                self.text
            } else {
                self.paper
            },
            contrast.abs() * 0.24,
        );
    }
}

#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum WorkspaceView {
    Write,
    #[default]
    Split,
    Read,
}

impl WorkspaceView {
    pub fn at_width(self, width: f32) -> Self {
        if self == Self::Split && width < COMPACT_WIDTH {
            Self::Write
        } else {
            self
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn old_appearance_and_editor_settings_survive_upgrade() {
        let mut settings: Settings = serde_json::from_str(
            r#"{"auto_theme":false,"dark":false,"font_family":"IRANSansX","rtl":true}"#,
        )
        .unwrap();
        settings.resolve_theme(true);
        assert_eq!(settings.theme_choice(), Theme::Daylight);
        assert_eq!(settings.font_family, "IRANSansX");
        assert!(settings.rtl);
        assert_eq!(settings.view, WorkspaceView::Split);

        settings.select_theme(Theme::Midnight, false);
        let mut reopened: Settings =
            serde_json::from_slice(&serde_json::to_vec(&settings).unwrap()).unwrap();
        reopened.resolve_theme(false);
        assert_eq!(reopened.theme_choice(), Theme::Midnight);
        assert!(reopened.dark);
    }

    #[test]
    fn narrow_split_uses_write_without_losing_the_preferred_layout() {
        let preferred = WorkspaceView::Split;
        assert_eq!(preferred.at_width(700.0), WorkspaceView::Write);
        assert_eq!(preferred.at_width(1100.0), WorkspaceView::Split);
        assert_eq!(WorkspaceView::Read.at_width(700.0), WorkspaceView::Read);
    }

    #[test]
    fn settings_shortcut_theme_selection_and_done_work_through_the_workspace() {
        use eframe::App;
        use egui::{Event, Key, Modifiers, PointerButton, Pos2, RawInput, Rect};

        let context = egui::Context::default();
        context.enable_accesskit();
        let test_dir = tempfile::tempdir().unwrap();
        let preferences = test_dir.path().join("settings.json");
        let mut app = MarkdownApp::new(
            &eframe::CreationContext::_new_kittest(context.clone()),
            None,
        );
        app.settings_path = Some(preferences.clone());
        app.settings = Settings::default();
        app.apply_theme(&context);
        let mut frame = eframe::Frame::_new_kittest();
        let mut render = |app: &mut MarkdownApp, events, modifiers| {
            context.run(
                RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, egui::vec2(690.0, 460.0))),
                    events,
                    modifiers,
                    ..Default::default()
                },
                |ctx| app.update(ctx, &mut frame),
            )
        };
        let point = |output: egui::FullOutput, label| {
            let bounds = output
                .platform_output
                .accesskit_update
                .unwrap()
                .nodes
                .into_iter()
                .find_map(|(_, node)| {
                    (node.label() == Some(label))
                        .then(|| node.bounds())
                        .flatten()
                })
                .unwrap_or_else(|| panic!("Control {label} did not expose bounds"));
            assert!(bounds.x0 >= 0.0 && bounds.x1 <= 690.0);
            assert!(bounds.y0 >= 0.0 && bounds.y1 <= 460.0);
            egui::pos2(
                ((bounds.x0 + bounds.x1) * 0.5) as f32,
                ((bounds.y0 + bounds.y1) * 0.5) as f32,
            )
        };
        let click = |pos, pressed| {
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

        let command = Modifiers {
            ctrl: true,
            command: true,
            ..Modifiers::NONE
        };
        render(
            &mut app,
            vec![Event::Key {
                key: Key::Comma,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: command,
            }],
            command,
        );
        assert!(app.settings_open);
        let sepia = point(render(&mut app, vec![], Modifiers::NONE), "Sepia");
        render(&mut app, click(sepia, true), Modifiers::NONE);
        let selected = render(&mut app, click(sepia, false), Modifiers::NONE);
        assert_eq!(app.settings.theme_choice(), Theme::Sepia);
        let saved: Settings = serde_json::from_slice(&fs::read(&preferences).unwrap()).unwrap();
        assert_eq!(saved.theme_choice(), Theme::Sepia);
        assert_eq!(context.style().visuals.panel_fill, saved.palette().paper);

        let done = point(selected, "Done");
        render(&mut app, click(done, true), Modifiers::NONE);
        render(&mut app, click(done, false), Modifiers::NONE);
        assert!(!app.settings_open);
    }
}

impl Settings {
    fn theme_choice(&self) -> Theme {
        self.theme.unwrap_or(match (self.auto_theme, self.dark) {
            (true, _) => Theme::System,
            (false, true) => Theme::Graphite,
            (false, false) => Theme::Daylight,
        })
    }

    pub(super) fn select_theme(&mut self, theme: Theme, system_dark: bool) {
        self.theme = Some(theme);
        self.auto_theme = theme == Theme::System;
        self.dark = theme.dark(system_dark, &self.custom_colors);
    }

    pub(super) fn resolve_theme(&mut self, system_dark: bool) {
        let choice = self.theme_choice();
        self.dark = choice.dark(system_dark, &self.custom_colors);
        self.auto_theme = choice == Theme::System;
    }

    pub(super) fn palette(&self) -> Palette {
        let mut palette = if self.theme_choice() == Theme::Custom {
            self.custom_colors.palette()
        } else {
            self.theme_choice().palette(self.dark)
        };
        palette.adjust_contrast(self.theme_contrast);
        palette
    }
}

impl MarkdownApp {
    pub(super) fn apply_theme(&self, ctx: &egui::Context) {
        let palette = self.settings.palette();
        let mut visuals = if self.settings.dark {
            egui::Visuals::dark()
        } else {
            egui::Visuals::light()
        };
        visuals.panel_fill = palette.paper;
        visuals.window_fill = Color32::from_rgba_unmultiplied(
            palette.surface.r(),
            palette.surface.g(),
            palette.surface.b(),
            (self.settings.overlay_opacity.clamp(0.72, 1.0) * 255.0).round() as u8,
        );
        visuals.window_stroke = egui::Stroke::new(1.0_f32, palette.border);
        visuals.window_corner_radius = 16.into();
        visuals.menu_corner_radius = 10.into();
        visuals.extreme_bg_color = palette.source;
        visuals.faint_bg_color = palette.hover;
        visuals.code_bg_color = palette.hover;
        visuals.hyperlink_color = palette.accent;
        visuals.override_text_color = Some(palette.text);
        visuals.selection.bg_fill = palette.selected;
        visuals.selection.stroke = egui::Stroke::new(1.0_f32, palette.accent);
        let widgets = &mut visuals.widgets;
        widgets.noninteractive.bg_stroke = egui::Stroke::new(1.0_f32, palette.border);
        widgets.noninteractive.fg_stroke.color = palette.text;
        widgets.noninteractive.weak_bg_fill = palette.muted;
        for (widget, fill) in [
            (&mut widgets.inactive, palette.source),
            (&mut widgets.hovered, palette.hover),
            (&mut widgets.active, palette.selected),
            (&mut widgets.open, palette.hover),
        ] {
            widget.corner_radius = 6.into();
            widget.bg_fill = fill;
            widget.weak_bg_fill = fill;
            widget.bg_stroke = egui::Stroke::new(1.0_f32, palette.border);
            widget.fg_stroke.color = palette.text;
            widget.expansion = 0.0;
        }
        widgets.active.bg_stroke.color = palette.accent;
        ctx.set_visuals(visuals);
        ctx.style_mut(|style| {
            style
                .text_styles
                .insert(TextStyle::Body, FontId::proportional(14.0));
            style
                .text_styles
                .insert(TextStyle::Button, FontId::proportional(14.0));
            style.spacing.interact_size.y = 27.0;
            style.spacing.button_padding = egui::vec2(10.0, 4.0);
            style.animation_time = if system_prefers_reduced_motion() {
                REDUCED_MOTION_ANIMATION_TIME
            } else {
                0.10
            };
        });
    }

    pub(super) fn toolbar(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let persian = localization::is_persian(ctx);
        let command_layout = if persian {
            Layout::right_to_left(Align::Center)
        } else {
            Layout::left_to_right(Align::Center)
        };
        let row = egui::vec2(ui.available_width(), CONTROL_HEIGHT + 6.0);
        ui.allocate_ui_with_layout(row, command_layout, |ui| {
            ui.spacing_mut().interact_size.y = CONTROL_HEIGHT;
            ui.spacing_mut().item_spacing.x = 2.0;
            ui.scope(|ui| {
                ui.visuals_mut().widgets.inactive.weak_bg_fill = Color32::TRANSPARENT;
                ui.visuals_mut().widgets.inactive.bg_stroke = egui::Stroke::NONE;
                ui.menu_button(tr(ui, "File"), |ui| self.file_menu(ui, ctx));
                ui.menu_button(tr(ui, "Edit"), |ui| {
                    if menu_command(ui, "Undo", "Ctrl+Z") {
                        self.run_editor_history(false);
                    }
                    if menu_command(ui, "Redo", "Ctrl+Y") {
                        self.run_editor_history(true);
                    }
                    ui.separator();
                    if menu_command(ui, "Find & Replace…", "Ctrl+H") {
                        self.start_find();
                        self.replace_open = true;
                    }
                    if menu_command(ui, "Find…", "Ctrl+F") {
                        self.start_find();
                    }
                    if menu_command(ui, "Go to line", "") {
                        self.tool_panel = Some(ToolPanel::GoToLine(self.cursor_line));
                    }
                    if menu_command(ui, "Review", "") {
                        self.open_review();
                    }
                });
                ui.menu_button(tr(ui, "Format"), |ui| self.format_menu(ui));
                ui.menu_button(tr(ui, "Insert"), |ui| self.insert_menu(ui));
                ui.menu_button(tr(ui, "View"), |ui| self.view_menu(ui, ctx));
            });

            let view_layout = if persian {
                Layout::left_to_right(Align::Center)
            } else {
                Layout::right_to_left(Align::Center)
            };
            ui.with_layout(view_layout, |ui| {
                ui.spacing_mut().item_spacing.x = 10.0;
                if ui
                    .add_sized(
                        MODE_SIZE,
                        egui::Button::new(RichText::new(tr(ui, "Settings")).size(13.0)),
                    )
                    .on_hover_text("Settings · Ctrl+,")
                    .clicked()
                {
                    self.open_settings(ctx);
                }
                let compact = self.workspace_width(ctx) < COMPACT_WIDTH;
                let selected = self.settings.view.at_width(self.workspace_width(ctx));
                let palette = self.settings.palette();
                egui::Frame::new()
                    .fill(palette.source)
                    .stroke(egui::Stroke::new(1.0_f32, palette.border))
                    .corner_radius(8)
                    .inner_margin(2)
                    .show(ui, |ui| {
                        ui.spacing_mut().item_spacing.x = 1.0;
                        for (view, label) in [
                            (WorkspaceView::Read, "Read"),
                            (WorkspaceView::Split, "Split"),
                            (WorkspaceView::Write, "Write"),
                        ] {
                            let available = !compact || view != WorkspaceView::Split;
                            let active = selected == view;
                            let text = RichText::new(if available {
                                tr(ui, label)
                            } else {
                                String::new()
                            })
                            .size(13.0);
                            let button = egui::Button::new(text)
                                .min_size(MODE_SIZE)
                                .frame(active)
                                .selected(active)
                                .corner_radius(5);
                            let response =
                                ui.add_enabled(available, button).on_disabled_hover_text(tr(
                                    ui,
                                    "Widen the window to see the editor and preview side by side.",
                                ));
                            if !available {
                                ui.painter().text(
                                    response.rect.center(),
                                    Align2::CENTER_CENTER,
                                    tr(ui, label),
                                    FontId::proportional(13.0),
                                    palette.muted,
                                );
                            }
                            response.widget_info(|| {
                                egui::WidgetInfo::selected(
                                    egui::WidgetType::SelectableLabel,
                                    available,
                                    active,
                                    label,
                                )
                            });
                            if response.clicked() {
                                self.settings.view = view;
                            }
                        }
                    });
            });
        });
        self.formatting_toolbar(ui);
        if self.search_open && self.settings.view != WorkspaceView::Read {
            self.search_bar(ui, ctx);
        }
    }

    fn formatting_toolbar(&mut self, ui: &mut egui::Ui) {
        ui.add_space(5.0);
        ui.separator();
        ui.add_space(4.0);
        let layout = if localization::is_persian(ui.ctx()) {
            Layout::right_to_left(Align::Center)
        } else {
            Layout::left_to_right(Align::Center)
        };
        let row = egui::vec2(ui.available_width(), 30.0);
        ui.allocate_ui_with_layout(row, layout.with_main_wrap(true), |ui| {
            ui.spacing_mut().interact_size.y = 30.0;
            ui.spacing_mut().item_spacing.x = 4.0;
            if ui.ctx().screen_rect().width() < COMPACT_WIDTH {
                ui.spacing_mut().button_padding.x = 6.0;
            }
            for (icon, label, before, after, sample, shortcut) in [
                ("B", "Bold", "**", "**", "bold text", "Ctrl+B"),
                ("I", "Italic", "*", "*", "italic text", "Ctrl+I"),
                ("S", "Strike", "~~", "~~", "struck text", ""),
            ] {
                if ui
                    .add(command_button(ui, icon, label))
                    .on_hover_text(if shortcut.is_empty() {
                        tr(ui, "Strikethrough")
                    } else {
                        shortcut.to_owned()
                    })
                    .clicked()
                {
                    self.ensure_source_visible();
                    self.insert_wrap(before, after, sample);
                }
            }
            egui::menu::menu_custom_button(ui, command_button(ui, "H", "Heading"), |ui| {
                for (label, prefix) in [
                    ("Heading 1", "# "),
                    ("Heading 2", "## "),
                    ("Heading 3", "### "),
                    ("Heading 4", "#### "),
                    ("Heading 5", "##### "),
                    ("Heading 6", "###### "),
                ] {
                    if menu_command(ui, label, "") {
                        self.ensure_source_visible();
                        self.insert_line_prefix(prefix);
                    }
                }
            });
            egui::menu::menu_custom_button(ui, command_button(ui, "≡", "List"), |ui| {
                for (label, prefix) in [
                    ("Bulleted list", "- "),
                    ("Numbered list", "1. "),
                    ("Task list", "- [ ] "),
                ] {
                    if menu_command(ui, label, "") {
                        self.ensure_source_visible();
                        self.insert_line_prefix(prefix);
                    }
                }
            });
            if ui.add(command_button(ui, "↗", "Link")).clicked() {
                self.start_insert(InsertKind::Link);
            }
            if ui.add(command_button(ui, "▧", "Image")).clicked() {
                self.start_insert(InsertKind::Image);
            }
            if ui.add(command_button(ui, "▦", "Table")).clicked() {
                self.start_insert(InsertKind::Table);
            }
            egui::menu::menu_custom_button(ui, command_button(ui, "+", "Insert"), |ui| {
                self.insert_menu(ui);
                if menu_command(ui, "Block quote", "") {
                    self.ensure_source_visible();
                    self.insert_line_prefix("> ");
                }
                if menu_command(ui, "Inline code", "") {
                    self.ensure_source_visible();
                    self.insert_wrap("`", "`", "code");
                }
            });
        });
    }

    fn file_menu(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        if menu_command(ui, "New", "Ctrl+N") {
            self.ask_for(PendingAction::New);
        }
        ui.menu_button(tr(ui, "New from template"), |ui| {
            for (name, template) in [
                ("Article", "# Title\n\n## Introduction\n\n## Main points\n\n## Conclusion\n"),
                ("Meeting notes", "# Meeting notes\n\n## Agenda\n\n## Decisions\n\n## Actions\n\n- [ ] Follow up\n"),
                ("Checklist", "# Checklist\n\n- [ ] First task\n- [ ] Second task\n"),
            ] {
                if menu_command(ui, name, "") {
                    self.ask_for(PendingAction::NewTemplate(template));
                }
            }
        });
        if menu_command(ui, "Open…", "Ctrl+O") {
            self.ask_for(PendingAction::OpenDialog);
        }
        ui.menu_button(tr(ui, "Recent files"), |ui| {
            let recent = self
                .settings
                .recent_files
                .iter()
                .find(|path| {
                    let name = path
                        .file_name()
                        .unwrap_or(path.as_os_str())
                        .to_string_lossy();
                    ui.button(name.as_ref())
                        .on_hover_text(path.display().to_string())
                        .clicked()
                })
                .cloned();
            if let Some(path) = recent {
                ui.close_menu();
                self.open_path(path);
            } else if self.settings.recent_files.is_empty() {
                ui.weak(tr(ui, "No recent files"));
            }
        });
        ui.separator();
        if menu_command(ui, "Save", "Ctrl+S") {
            self.save();
        }
        if menu_command(ui, "Save As…", "Ctrl+Shift+S") {
            self.save_as();
        }
        if menu_command(ui, "Export HTML…", "") {
            self.export_html_file();
        }
        if ui
            .add_enabled(
                self.file_path.is_some(),
                egui::Button::new(tr(ui, "Reload from disk")),
            )
            .clicked()
        {
            self.reload_current();
            ui.close_menu();
        }
        #[cfg(windows)]
        {
            ui.separator();
            if menu_command(ui, "Register Markdown file association…", "") {
                self.register_association();
            }
        }
        ui.separator();
        if menu_command(ui, "Exit", "") {
            self.ask_for(PendingAction::Exit);
            if !self.modified {
                self.close_window(ctx);
            }
        }
    }

    fn format_menu(&mut self, ui: &mut egui::Ui) {
        for (label, shortcut, marker, placeholder) in [
            ("Bold", "Ctrl+B", "**", "bold text"),
            ("Italic", "Ctrl+I", "*", "italic text"),
            ("Strikethrough", "", "~~", "struck text"),
            ("Inline code", "", "`", "code"),
        ] {
            if menu_command(ui, label, shortcut) {
                self.ensure_source_visible();
                self.insert_wrap(marker, marker, placeholder);
            }
        }
        ui.separator();
        for (label, prefix) in [
            ("Heading 1", "# "),
            ("Heading 2", "## "),
            ("Heading 3", "### "),
            ("Block quote", "> "),
            ("Bulleted list", "- "),
            ("Numbered list", "1. "),
        ] {
            if menu_command(ui, label, "") {
                self.ensure_source_visible();
                self.insert_line_prefix(prefix);
            }
        }
    }

    fn insert_menu(&mut self, ui: &mut egui::Ui) {
        for (label, kind) in [
            ("Link…", InsertKind::Link),
            ("Image…", InsertKind::Image),
            ("Table…", InsertKind::Table),
            ("Footnote…", InsertKind::Footnote),
        ] {
            if menu_command(ui, label, "") {
                self.start_insert(kind);
            }
        }
        ui.separator();
        if menu_command(ui, "Code block", "") {
            self.ensure_source_visible();
            self.insert_block("\n```\ncode\n```\n");
        }
        if menu_command(ui, "Horizontal rule", "") {
            self.ensure_source_visible();
            self.insert_horizontal_rule();
        }
        if ui
            .add_enabled(
                !self.content.is_empty(),
                egui::Button::new(tr(ui, "Table of contents")),
            )
            .clicked()
        {
            if let Some(toc) = document_tools::table_of_contents(&self.content) {
                self.ensure_source_visible();
                self.insert_block(&format!("\n\n{toc}\n\n"));
            }
            ui.close_menu();
        }
    }

    fn start_insert(&mut self, kind: InsertKind) {
        self.ensure_source_visible();
        let selection = self
            .selected_range
            .unwrap_or((self.content.len(), self.content.len()));
        let label = self
            .content
            .get(selection.0..selection.1)
            .unwrap_or("")
            .to_owned();
        self.insert_draft = Some(InsertDraft {
            kind,
            selection,
            label,
            destination: String::new(),
            rows: 2,
            columns: 2,
            paste_cells: false,
        });
    }

    pub(super) fn show_insert_dialog(&mut self, ctx: &egui::Context) {
        if self.confirm_discard || self.last_error.is_some() {
            return;
        }
        let Some(mut draft) = self.insert_draft.take() else {
            return;
        };
        let mut dismiss = false;
        let mut insert = false;
        let modal = egui::Modal::new(egui::Id::new("insert-markdown")).show(ctx, |ui| {
            ui.set_width(334.0);
            ui.heading(tr(ui, draft.kind.title()));
            ui.add_space(7.0);
            match draft.kind {
                InsertKind::Table => {
                    ui.checkbox(&mut draft.paste_cells, tr(ui, "Paste spreadsheet cells"));
                    if draft.paste_cells {
                        ui.add(
                            egui::TextEdit::multiline(&mut draft.destination)
                                .desired_rows(5)
                                .desired_width(f32::INFINITY),
                        );
                        if !draft.destination.is_empty()
                            && document_tools::table_from_tsv(&draft.destination).is_none()
                        {
                            ui.label(tr(
                                ui,
                                "Paste tab-separated rows with at least two columns.",
                            ));
                        }
                    } else {
                        ui.label(tr(ui, "Choose body rows and columns"));
                        for row in 1..=5 {
                            ui.horizontal(|ui| {
                                for column in 1..=8 {
                                    let selected = row <= draft.rows && column <= draft.columns;
                                    let button = egui::Button::new("").selected(selected);
                                    let response = ui
                                        .add_sized([26.0, 24.0], button)
                                        .on_hover_text(format!("{row} rows × {column} columns"));
                                    if response.clicked() {
                                        (draft.rows, draft.columns) = (row, column);
                                    }
                                }
                            });
                        }
                        ui.label(format!(
                            "{} body rows × {} columns, plus header",
                            draft.rows, draft.columns
                        ));
                    }
                }
                InsertKind::Footnote => {
                    ui.label(tr(ui, "Footnote text"));
                    ui.add(
                        egui::TextEdit::singleline(&mut draft.destination)
                            .desired_width(f32::INFINITY),
                    );
                }
                kind => {
                    ui.label(tr(
                        ui,
                        if kind == InsertKind::Image {
                            "Alt text"
                        } else {
                            "Display text"
                        },
                    ));
                    ui.add(
                        egui::TextEdit::singleline(&mut draft.label).desired_width(f32::INFINITY),
                    );
                    ui.label(tr(
                        ui,
                        if kind == InsertKind::Image {
                            "Image path or URL"
                        } else {
                            "Destination"
                        },
                    ));
                    ui.add(
                        egui::TextEdit::singleline(&mut draft.destination)
                            .desired_width(f32::INFINITY),
                    );
                    if kind == InsertKind::Image && ui.button(tr(ui, "Browse…")).clicked() {
                        if let Some(path) = rfd::FileDialog::new()
                            .add_filter("Images", &["png", "jpg", "jpeg", "gif", "webp", "bmp"])
                            .pick_file()
                        {
                            let relative = self
                                .file_path
                                .as_deref()
                                .and_then(Path::parent)
                                .and_then(|root| path.strip_prefix(root).ok())
                                .unwrap_or(&path);
                            draft.destination = relative.to_string_lossy().replace('\\', "/");
                        }
                    }
                }
            }
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                dismiss = ui.button(tr(ui, "Cancel")).clicked();
                insert = ui
                    .add_enabled(
                        if draft.kind == InsertKind::Table {
                            !draft.paste_cells
                                || document_tools::table_from_tsv(&draft.destination).is_some()
                        } else {
                            !draft.destination.trim().is_empty()
                        },
                        egui::Button::new(tr(ui, "Insert")),
                    )
                    .clicked();
            });
        });
        if insert {
            self.selected_range = Some(draft.selection);
            match draft.kind {
                InsertKind::Link | InsertKind::Image => {
                    let image = draft.kind == InsertKind::Image;
                    let label = if !image && draft.label.trim().is_empty() {
                        &draft.destination
                    } else {
                        &draft.label
                    };
                    self.insert_block(&document_tools::document_link(
                        label,
                        &draft.destination,
                        image,
                    ));
                }
                InsertKind::Table => {
                    let table = if draft.paste_cells {
                        document_tools::table_from_tsv(&draft.destination).expect("validated TSV")
                    } else {
                        document_tools::table(draft.rows, draft.columns)
                    };
                    self.insert_block(&format!("\n\n{table}\n\n",));
                }
                InsertKind::Footnote => {
                    let label = document_tools::footnote_label(&self.content);
                    let reference = format!("[^{label}]");
                    let position = draft.selection.1;
                    let mut text = self.content.clone();
                    text.insert_str(position, &reference);
                    let newline = if text.contains("\r\n") { "\r\n" } else { "\n" };
                    text.push_str(&format!(
                        "{newline}{newline}[^{label}]: {}{newline}",
                        draft.destination.trim()
                    ));
                    self.apply_document_text(text, position + reference.len());
                }
            }
        } else if !dismiss && !modal.should_close() {
            self.insert_draft = Some(draft);
        }
    }

    fn view_menu(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        for (label, view) in [
            ("Write", WorkspaceView::Write),
            ("Split", WorkspaceView::Split),
            ("Read", WorkspaceView::Read),
        ] {
            let available =
                view != WorkspaceView::Split || self.workspace_width(ctx) >= COMPACT_WIDTH;
            if ui
                .add_enabled(
                    available,
                    egui::Button::new(label).selected(self.settings.view == view),
                )
                .clicked()
            {
                self.settings.view = view;
                ui.close_menu();
            }
        }
        ui.separator();
        if menu_command(ui, "Document outline", "Ctrl+Shift+O") {
            self.toggle_outline();
        }
        if menu_command(ui, "Solo", "") {
            self.solo.start();
        }
        if menu_command(ui, "Command palette", "Ctrl+Shift+P") {
            self.tool_panel = Some(ToolPanel::commands());
        }
        if menu_command(ui, "Full screen", "F11") {
            self.full_screen = !self.full_screen;
            ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(self.full_screen));
        }
        if menu_command(ui, "Settings…", "Ctrl+,") {
            self.open_settings(ctx);
        }
    }

    fn export_html_file(&mut self) {
        let name = self
            .file_path
            .as_deref()
            .and_then(Path::file_stem)
            .and_then(|name| name.to_str())
            .unwrap_or("document");
        let Some(path) = rfd::FileDialog::new()
            .add_filter("HTML", &["html", "htm"])
            .set_file_name(format!("{name}.html"))
            .save_file()
        else {
            return;
        };
        let allowed = path
            .extension()
            .and_then(|value| value.to_str())
            .is_some_and(|value| {
                value.eq_ignore_ascii_case("html") || value.eq_ignore_ascii_case("htm")
            });
        if !allowed
            || self
                .file_path
                .as_deref()
                .is_some_and(|source| document_file::same_path(source, &path))
        {
            self.last_error = Some("Choose a separate HTML output file.".to_owned());
            return;
        }
        let html = document_tools::export_html(&self.content, self.settings.rtl);
        if let Err(error) = document_file::save(&path, html.as_bytes(), None) {
            self.last_error = Some(format!("Could not export HTML: {error}"));
        }
    }

    fn open_review(&mut self) {
        self.tool_panel = Some(ToolPanel::Review(document_tools::review(&self.content)));
    }

    pub(super) fn show_tool_panel(&mut self, ctx: &egui::Context) {
        let Some(mut panel) = self.tool_panel.take() else {
            return;
        };
        let mut selected = None;
        let mut jump = None;
        let mut close = false;
        let modal = egui::Modal::new(egui::Id::new("document-tool")).show(ctx, |ui| {
            ui.set_width(400.0);
            match &mut panel {
                ToolPanel::Commands { query, focus } => {
                    ui.heading(tr(ui, "Command palette"));
                    let response =
                        ui.add(egui::TextEdit::singleline(query).desired_width(f32::INFINITY));
                    if std::mem::take(focus) {
                        response.request_focus();
                    }
                    let query = query.trim().to_lowercase();
                    let commands = [
                        "New",
                        "Open…",
                        "Save",
                        "Find…",
                        "Find & Replace…",
                        "Document outline",
                        "Go to line",
                        "Insert table",
                        "Insert link",
                        "Review",
                        "Solo",
                        "Settings…",
                        "Export HTML…",
                    ];
                    let enter = ctx.input(|input| input.key_pressed(egui::Key::Enter));
                    egui::ScrollArea::vertical()
                        .max_height(280.0)
                        .show(ui, |ui| {
                            let mut first = None;
                            for name in commands {
                                if !name.to_lowercase().contains(&query)
                                    && !localization::logical(ui.ctx(), name).contains(&query)
                                {
                                    continue;
                                }
                                first.get_or_insert(name);
                                if ui.button(tr(ui, name)).clicked() {
                                    selected = Some(name);
                                }
                            }
                            if first.is_none() {
                                ui.weak(tr(ui, "No matches"));
                            }
                            if enter && selected.is_none() {
                                selected = first;
                            }
                        });
                }
                ToolPanel::Review(findings) => {
                    ui.heading(tr(ui, "Review"));
                    ui.label(format!(
                        "{}  ·  {}: {}  ·  {}: {}",
                        quantity_label(self.word_count, "word", "words"),
                        tr(ui, "Characters"),
                        self.content.chars().count(),
                        tr(ui, "Lines"),
                        self.line_count,
                    ));
                    ui.separator();
                    if findings.is_empty() {
                        ui.label(tr(ui, "No findings"));
                    }
                    egui::ScrollArea::vertical()
                        .max_height(250.0)
                        .show(ui, |ui| {
                            for finding in findings {
                                if ui.button(tr(ui, finding.message)).clicked() {
                                    jump = Some(finding.offset);
                                }
                            }
                        });
                }
                ToolPanel::GoToLine(line) => {
                    ui.heading(tr(ui, "Go to line"));
                    ui.horizontal(|ui| {
                        ui.add(egui::DragValue::new(line).range(1..=self.line_count));
                        if ui.button(tr(ui, "Go")).clicked() {
                            jump = Some(
                                self.content
                                    .match_indices('\n')
                                    .map(|(index, _)| index + 1)
                                    .nth(line.saturating_sub(2))
                                    .filter(|_| *line > 1)
                                    .unwrap_or(0),
                            );
                        }
                    });
                }
            }
            close = ui.button(tr(ui, "Close")).clicked();
        });
        if let Some(command) = selected {
            match command {
                "New" => self.ask_for(PendingAction::New),
                "Open…" => self.ask_for(PendingAction::OpenDialog),
                "Save" => {
                    self.save();
                }
                "Find…" => self.start_find(),
                "Find & Replace…" => {
                    self.start_find();
                    self.replace_open = true;
                }
                "Document outline" => self.toggle_outline(),
                "Go to line" => self.tool_panel = Some(ToolPanel::GoToLine(self.cursor_line)),
                "Insert table" => self.start_insert(InsertKind::Table),
                "Insert link" => self.start_insert(InsertKind::Link),
                "Review" => self.open_review(),
                "Solo" => self.solo.start(),
                "Settings…" => self.open_settings(ctx),
                "Export HTML…" => self.export_html_file(),
                _ => {}
            }
        } else if let Some(offset) = jump {
            self.ensure_source_visible();
            self.search_open = false;
            self.select_source((offset, offset));
        } else if !close && !modal.should_close() {
            self.tool_panel = Some(panel);
        }
    }

    pub(super) fn status_bar(&self, ui: &mut egui::Ui) {
        let persian = localization::is_persian(ui.ctx());
        let (primary, secondary) = if persian {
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
        ui.allocate_ui_with_layout(egui::vec2(ui.available_width(), 20.0), primary, |ui| {
            let palette = self.settings.palette();
            let status = if self.modified {
                "Unsaved edits"
            } else {
                "UTF-8"
            };
            ui.label(
                RichText::new(tr(ui, status))
                    .size(12.0)
                    .color(if self.modified {
                        palette.accent
                    } else {
                        palette.muted
                    }),
            );
            if let Some(path) = &self.file_path {
                ui.label(RichText::new(tr(ui, "·")).small().weak());
                ui.scope(|ui| {
                    ui.set_max_width((ui.available_width() * 0.5).min(280.0));
                    let name = path
                        .file_name()
                        .unwrap_or(path.as_os_str())
                        .to_string_lossy();
                    ui.add(egui::Label::new(RichText::new(name).size(12.0).weak()).truncate())
                        .on_hover_text(path.display().to_string());
                });
            }
            ui.with_layout(secondary, |ui| {
                if self.settings.view.at_width(ui.ctx().screen_rect().width())
                    != WorkspaceView::Read
                {
                    let position = if persian {
                        localization::persian_visual(&format!(
                            "خط {}، ستون {}",
                            self.cursor_line, self.cursor_col
                        ))
                    } else {
                        format!("Ln {}, Col {}", self.cursor_line, self.cursor_col)
                    };
                    ui.label(RichText::new(position).size(12.0).weak());
                    ui.separator();
                }
                let words = if persian {
                    localization::persian_visual(&format!("{} واژه", self.word_count))
                } else {
                    quantity_label(self.word_count, "word", "words")
                };
                ui.label(RichText::new(words).size(12.0).weak());
                if self.settings.rtl {
                    ui.separator();
                    ui.label(RichText::new(tr(ui, "RTL")).size(12.0).weak());
                }
            });
        });
    }

    pub(super) fn open_settings(&mut self, ctx: &egui::Context) {
        self.settings_previous_focus = ctx.memory(|memory| memory.focused());
        self.settings_open = true;
        self.settings_needs_focus = true;
    }

    pub(super) fn show_settings(&mut self, ctx: &egui::Context) {
        if !self.settings_open || self.confirm_discard || self.last_error.is_some() {
            return;
        }
        let id = egui::Id::new("workspace-settings");
        let frame = egui::Frame::window(&ctx.style()).inner_margin(20);
        let (primary, secondary) = if localization::is_persian(ctx) {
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
        let mut done = false;
        let modal = egui::Modal::new(id).frame(frame).show(ctx, |ui| {
            ui.set_width(SETTINGS_WIDTH.min((ctx.screen_rect().width() - 66.0).max(280.0)));
            ui.set_max_height((ctx.screen_rect().height() - 60.0).max(220.0));
            ui.allocate_ui_with_layout(egui::vec2(ui.available_width(), 34.0), primary, |ui| {
                ui.label(RichText::new(tr(ui, "Settings")).size(24.0).strong());
                ui.with_layout(secondary, |ui| {
                    let response = ui
                        .button(RichText::new(tr(ui, "Done")).strong())
                        .on_hover_text("Close Settings · Esc");
                    if self.settings_needs_focus {
                        response.request_focus();
                        self.settings_needs_focus = false;
                    }
                    done = response.clicked();
                });
            });
            ui.add_space(12.0);
            ui.separator();
            ui.allocate_ui_with_layout(egui::vec2(ui.available_width(), 27.0), primary, |ui| {
                for (page, label) in [
                    (SettingsPage::Themes, "Themes"),
                    (SettingsPage::Appearance, "Appearance"),
                    (SettingsPage::Editor, "Editor"),
                    (SettingsPage::Reading, "Reading"),
                ] {
                    ui.selectable_value(&mut self.settings_page, page, tr(ui, label));
                }
            });
            ui.separator();
            ui.style_mut().spacing.scroll = egui::style::ScrollStyle::solid();
            egui::ScrollArea::vertical()
                .auto_shrink([false, true])
                .max_height((ctx.screen_rect().height() - 164.0).max(190.0))
                .show(ui, |ui| match self.settings_page {
                    SettingsPage::Appearance => {
                        preference_row(ui, "Interface language", |ui| {
                            egui::ComboBox::from_id_salt("interface-language")
                                .selected_text(match self.settings.language {
                                    Language::English => tr(ui, "English"),
                                    Language::Persian => localization::persian_visual("فارسی"),
                                })
                                .width(120.0)
                                .show_ui(ui, |ui| {
                                    ui.selectable_value(
                                        &mut self.settings.language,
                                        Language::English,
                                        tr(ui, "English"),
                                    );
                                    ui.selectable_value(
                                        &mut self.settings.language,
                                        Language::Persian,
                                        localization::persian_visual("فارسی"),
                                    );
                                });
                        });
                        preference_row(ui, "Interface font", |ui| {
                            let label = if self.settings.ui_font.is_empty() {
                                "Default"
                            } else {
                                &self.settings.ui_font
                            };
                            let response = egui::ComboBox::from_id_salt("interface-font")
                                .selected_text(tr(ui, label))
                                .width(150.0)
                                .show_ui(ui, |ui| {
                                    ui.selectable_value(
                                        &mut self.settings.ui_font,
                                        String::new(),
                                        tr(ui, "Default"),
                                    );
                                    for family in &self.font_families {
                                        ui.selectable_value(
                                            &mut self.settings.ui_font,
                                            family.clone(),
                                            family,
                                        );
                                    }
                                })
                                .response;
                            reveal_focused_control(&response);
                        });
                        let palette = self.settings.palette();
                        ui.visuals_mut().widgets.inactive.bg_fill =
                            mix(palette.surface, palette.text, 0.45);
                        preference_row(ui, "Theme contrast", |ui| {
                            let response = ui.add(
                                egui::Slider::new(&mut self.settings.theme_contrast, -1.0..=1.0)
                                    .fixed_decimals(2),
                            );
                            reveal_focused_control(&response);
                        });
                        preference_row(ui, "Popup opacity", |ui| {
                            let response = ui.add(
                                egui::Slider::new(&mut self.settings.overlay_opacity, 0.72..=1.0)
                                    .fixed_decimals(2),
                            );
                            reveal_focused_control(&response);
                        });
                        preference_row(ui, "Background blur", |ui| {
                            let response = ui.add(
                                egui::Slider::new(&mut self.settings.overlay_blur, 0.0..=24.0)
                                    .fixed_decimals(0),
                            );
                            reveal_focused_control(&response);
                        });
                        ui.add_space(4.0);
                    }
                    SettingsPage::Themes => {
                        let system_dark = system_uses_dark_theme();
                        let current = self.settings.theme_choice();
                        if ui.button(tr(ui, "Customize colors")).clicked() {
                            self.settings.select_theme(Theme::Custom, system_dark);
                        }
                        if self.settings.theme_choice() == Theme::Custom {
                            let mut changed = false;
                            for (label, value) in [
                                ("Document", &mut self.settings.custom_colors.paper),
                                ("Toolbar", &mut self.settings.custom_colors.chrome),
                                ("Text", &mut self.settings.custom_colors.text),
                                ("Accent", &mut self.settings.custom_colors.accent),
                            ] {
                                preference_row(ui, label, |ui| {
                                    changed |= ui.color_edit_button_srgb(value).changed();
                                });
                            }
                            if ui.button(tr(ui, "Reset custom palette")).clicked() {
                                self.settings.custom_colors = CustomColors::default();
                                changed = true;
                            }
                            if changed {
                                self.settings.resolve_theme(system_dark);
                            }
                        }
                        ui.horizontal_wrapped(|ui| {
                            let width =
                                ((ui.available_width() - 4.0 * ui.spacing().item_spacing.x) / 5.0)
                                    .floor();
                            for theme in Theme::ALL {
                                if theme_option(
                                    ui,
                                    width,
                                    theme,
                                    current == theme,
                                    system_dark,
                                    &self.settings.custom_colors,
                                ) {
                                    self.settings.select_theme(theme, system_dark);
                                }
                            }
                        });
                    }
                    SettingsPage::Editor => {
                        section_title(ui, "Editor");
                        preference_row(ui, "Font", |ui| {
                            let font = egui::ComboBox::from_id_salt("settings-font")
                                .selected_text(&self.settings.font_family)
                                .width(190.0)
                                .show_ui(ui, |ui| {
                                    for family in &self.font_families {
                                        ui.selectable_value(
                                            &mut self.settings.font_family,
                                            family.clone(),
                                            family,
                                        );
                                    }
                                });
                            ui.ctx().accesskit_node_builder(font.response.id, |node| {
                                node.set_label("Editor font")
                            });
                            reveal_focused_control(&font.response);
                        });
                        preference_row(ui, "Text size", |ui| {
                            let size = egui::ComboBox::from_id_salt("settings-size")
                                .selected_text(format!("{} px", self.settings.font_size))
                                .width(86.0)
                                .show_ui(ui, |ui| {
                                    for size in [
                                        10., 11., 12., 13., 14., 15., 16., 18., 20., 22., 24., 28.,
                                        32.,
                                    ] {
                                        ui.selectable_value(
                                            &mut self.settings.font_size,
                                            size,
                                            format!("{size} px"),
                                        );
                                    }
                                });
                            ui.ctx().accesskit_node_builder(size.response.id, |node| {
                                node.set_label("Text size")
                            });
                            reveal_focused_control(&size.response);
                        });
                        toggle_row(ui, "Wrap long lines", &mut self.settings.word_wrap);
                        toggle_row(ui, "Show line numbers", &mut self.settings.line_numbers);
                    }
                    SettingsPage::Reading => {
                        toggle_row(ui, "Right-to-left alignment", &mut self.settings.rtl);
                        toggle_row(
                            ui,
                            "Link editor and preview scrolling",
                            &mut self.settings.scroll_linked,
                        );
                    }
                });
        });
        if done || modal.should_close() {
            self.settings_open = false;
            if let Some(id) = self.settings_previous_focus.take() {
                ctx.memory_mut(|memory| memory.request_focus(id));
            }
        }
    }
}

fn command_button(ui: &egui::Ui, icon: &str, label: &str) -> egui::Button<'static> {
    let mask: Option<[u16; 11]> = match icon {
        "≡" => Some([0, 0, 0x5ff, 0, 0, 0x5ff, 0, 0, 0x5ff, 0, 0]),
        "↗" => Some([0, 0x1f, 0x03, 0x05, 0x09, 0x11, 0x20, 0x40, 0x80, 0x100, 0]),
        "▧" => Some([
            0, 0x7ff, 0x401, 0x481, 0x481, 0x411, 0x429, 0x445, 0x483, 0x7ff, 0,
        ]),
        "▦" => Some([
            0, 0x7ff, 0x421, 0x421, 0x7ff, 0x421, 0x421, 0x7ff, 0x421, 0x7ff, 0,
        ]),
        _ => None,
    };
    if let Some(mask) = mask {
        let id = egui::Id::new(("formatting-icon", icon));
        let texture = ui
            .ctx()
            .data_mut(|data| data.get_temp::<egui::TextureHandle>(id))
            .unwrap_or_else(|| {
                let pixels = mask
                    .into_iter()
                    .flat_map(|row| {
                        (0..11).rev().map(move |column| {
                            if row & (1 << column) == 0 {
                                Color32::TRANSPARENT
                            } else {
                                Color32::WHITE
                            }
                        })
                    })
                    .collect();
                let texture = ui.ctx().load_texture(
                    icon,
                    egui::ColorImage {
                        size: [11, 11],
                        pixels,
                    },
                    egui::TextureOptions::LINEAR,
                );
                ui.ctx()
                    .data_mut(|data| data.insert_temp(id, texture.clone()));
                texture
            });
        let image = egui::Image::new((texture.id(), egui::vec2(11.0, 11.0)))
            .tint(ui.visuals().hyperlink_color);
        return egui::Button::image_and_text(image, RichText::new(tr(ui, label)).size(13.0));
    }
    let mut job = egui::text::LayoutJob::default();
    let text = ui.visuals().text_color();
    let mut badge = egui::TextFormat {
        font_id: FontId::proportional(14.0),
        color: ui.visuals().hyperlink_color,
        ..Default::default()
    };
    if icon == "I" {
        badge.italics = true;
    } else if icon == "S" {
        badge.strikethrough = egui::Stroke::new(1.0_f32, badge.color);
    }
    job.append(icon, 0.0, badge);
    job.append(
        &tr(ui, label),
        7.0,
        egui::TextFormat {
            font_id: FontId::proportional(13.0),
            color: text,
            ..Default::default()
        },
    );
    egui::Button::new(job)
}

fn menu_command(ui: &mut egui::Ui, label: &str, shortcut: &str) -> bool {
    if ui
        .add(egui::Button::new(tr(ui, label)).shortcut_text(shortcut))
        .clicked()
    {
        ui.close_menu();
        true
    } else {
        false
    }
}

fn section_title(ui: &mut egui::Ui, title: &str) {
    ui.add_space(11.0);
    ui.label(RichText::new(tr(ui, title)).size(15.0).strong());
    ui.add_space(4.0);
}

fn preference_row(ui: &mut egui::Ui, label: &str, control: impl FnOnce(&mut egui::Ui)) {
    let persian = localization::is_persian(ui.ctx());
    let layout = if persian {
        Layout::right_to_left(Align::Center)
    } else {
        Layout::left_to_right(Align::Center)
    };
    ui.allocate_ui_with_layout(egui::vec2(ui.available_width(), 34.0), layout, |ui| {
        ui.label(tr(ui, label));
        let layout = if persian {
            Layout::left_to_right(Align::Center)
        } else {
            Layout::right_to_left(Align::Center)
        };
        ui.with_layout(layout, control);
    });
    ui.separator();
}

fn toggle_row(ui: &mut egui::Ui, label: &str, value: &mut bool) {
    preference_row(ui, label, |ui| {
        let response = ui.checkbox(value, "");
        ui.ctx()
            .accesskit_node_builder(response.id, |node| node.set_label(label));
        reveal_focused_control(&response);
    });
}

fn reveal_focused_control(response: &egui::Response) {
    if response.gained_focus() {
        response.scroll_to_me(Some(Align::Center));
    }
}

fn theme_option(
    ui: &mut egui::Ui,
    width: f32,
    theme: Theme,
    active: bool,
    system_dark: bool,
    custom: &CustomColors,
) -> bool {
    let p = match theme {
        Theme::Custom => custom.palette(),
        _ => theme.palette(system_dark),
    };
    let (rect, response) = ui.allocate_exact_size(egui::vec2(width, 68.0), egui::Sense::click());
    response.widget_info(|| {
        egui::WidgetInfo::selected(
            egui::WidgetType::SelectableLabel,
            true,
            active,
            theme.label(),
        )
    });
    reveal_focused_control(&response);
    let fill = if response.is_pointer_button_down_on() || active {
        ui.visuals().selection.bg_fill
    } else if response.hovered() {
        ui.visuals().widgets.hovered.bg_fill
    } else {
        ui.visuals().window_fill()
    };
    let border = if active || response.has_focus() {
        egui::Stroke::new(1.5_f32, ui.visuals().selection.stroke.color)
    } else {
        ui.visuals().window_stroke
    };
    ui.painter()
        .rect(rect, 8, fill, border, egui::StrokeKind::Inside);
    let swatch = egui::Rect::from_min_max(
        rect.min + egui::vec2(9.0, 8.0),
        rect.max - egui::vec2(9.0, 24.0),
    );
    ui.painter().rect_filled(swatch, 4, p.paper);
    let rail = egui::Rect::from_min_size(swatch.min, egui::vec2(swatch.width(), 8.0));
    ui.painter().rect_filled(rail, 3, p.chrome);
    for (length, offset, color) in [
        (0.66, 14.0, p.accent),
        (0.47, 20.0, p.muted),
        (0.59, 26.0, p.border),
    ] {
        let start = swatch.min + egui::vec2(6.0, offset);
        ui.painter().line_segment(
            [start, start + egui::vec2(swatch.width() * length, 0.0)],
            egui::Stroke::new(1.5_f32, color),
        );
    }
    ui.painter().rect_stroke(
        swatch,
        4,
        egui::Stroke::new(1.0_f32, p.border),
        egui::StrokeKind::Inside,
    );
    ui.painter().text(
        egui::pos2(rect.center().x, rect.bottom() - 12.0),
        Align2::CENTER_CENTER,
        tr(ui, theme.label()),
        FontId::proportional(12.0),
        ui.visuals().text_color(),
    );
    response.clicked()
}

impl MarkdownApp {
    pub(super) fn workspace_width(&self, ctx: &egui::Context) -> f32 {
        ctx.screen_rect().width() - if self.outline_open { 202.0 } else { 0.0 }
    }

    pub(super) fn outline_panel(&mut self, ctx: &egui::Context) {
        let palette = self.settings.palette();
        let panel = egui::SidePanel::left("document-outline")
            .exact_width(202.0)
            .resizable(false)
            .frame(egui::Frame::new().fill(palette.chrome).inner_margin(10))
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.strong(tr(ui, "Outline"));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui
                            .small_button("Hide")
                            .on_hover_text("Hide outline")
                            .clicked()
                        {
                            self.outline_open = false;
                        }
                    });
                });
                ui.separator();
                if self.outline.is_empty() {
                    ui.label(RichText::new(tr(ui, "Headings appear here as you write.")).weak());
                }
                egui::ScrollArea::vertical()
                    .show(ui, |ui| {
                        let mut selected = None;
                        for (index, heading) in self.outline.iter().enumerate() {
                            ui.horizontal(|ui| {
                                ui.add_space(
                                    (heading.level.saturating_sub(1) as f32 * 9.0).min(32.0),
                                );
                                let button = egui::Button::new(heading.title.as_str())
                                    .truncate()
                                    .frame(false);
                                if ui.add(button).on_hover_text(&heading.title).clicked() {
                                    selected = Some((index, heading.range.start));
                                }
                            });
                        }
                        selected
                    })
                    .inner
            });
        if let Some((index, offset)) = panel.inner {
            self.search_open = false;
            self.preview_heading = Some(index);
            self.select_source((offset, offset));
        }
    }

    fn search_bar(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        ui.add_space(5.0);
        ui.horizontal_wrapped(|ui| {
            ui.label(tr(ui, "Find"));
            let response = ui.add(
                egui::TextEdit::singleline(&mut self.search_query)
                    .id_salt("search-field")
                    .desired_width(152.0),
            );
            if self.request_search_focus {
                response.request_focus();
                self.request_search_focus = false;
            }
            let mut changed = response.changed();
            changed |= ui
                .toggle_value(&mut self.find_options.case_sensitive, "Case")
                .changed();
            changed |= ui
                .toggle_value(&mut self.find_options.whole_word, "Whole word")
                .changed();
            changed |= ui
                .toggle_value(&mut self.find_options.regex, "Regex")
                .changed();
            if changed {
                self.search_current_match = None;
                self.compile_search();
            }
            let count = self.search_matches.len();
            if count > 0 {
                let current = self
                    .search_current_match
                    .and_then(|range| self.search_matches.binary_search(&range).ok())
                    .unwrap_or(0);
                ui.label(format!("{} / {count}", current + 1));
            } else if !self.search_query.is_empty() && self.search_error.is_none() {
                ui.weak(tr(ui, "No matches"));
            }
            if ui
                .add_enabled(count > 0, egui::Button::new(tr(ui, "Previous")))
                .clicked()
            {
                self.find_next(true);
            }
            let enter = (response.has_focus() || response.lost_focus())
                && ctx.input(|input| input.key_pressed(egui::Key::Enter));
            if ui
                .add_enabled(count > 0, egui::Button::new(tr(ui, "Next")))
                .clicked()
                || enter
            {
                self.find_next(ctx.input(|input| input.modifiers.shift) && enter);
            }
            ui.toggle_value(&mut self.replace_open, tr(ui, "Replace"));
            if ui.button(tr(ui, "Close")).clicked() {
                self.search_open = false;
                self.search_query.clear();
                self.search_current_match = None;
                self.compile_search();
            }
        });
        if let Some(error) = &self.search_error {
            ui.label(
                RichText::new(error)
                    .color(ui.visuals().error_fg_color)
                    .small(),
            );
        }
        if self.search_open && self.replace_open {
            ui.horizontal_wrapped(|ui| {
                ui.label(tr(ui, "Replace with"));
                ui.add(egui::TextEdit::singleline(&mut self.replacement).desired_width(180.0));
                let found = !self.search_matches.is_empty();
                if ui
                    .add_enabled(found, egui::Button::new(tr(ui, "Replace match")))
                    .clicked()
                {
                    self.replace_matches(false);
                }
                if ui
                    .add_enabled(found, egui::Button::new(tr(ui, "Replace all")))
                    .clicked()
                {
                    self.replace_matches(true);
                }
            });
        }
    }
}
