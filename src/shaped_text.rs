use crate::contains_rtl_script;
use cosmic_text::{
    Align, Attrs, Buffer, Color, Family, FontSystem, Metrics, Shaping, Style, SwashCache, Weight,
    Wrap,
};
use eframe::egui::{self, Color32, Rect, Stroke};
use egui_cosmic_text::{atlas::TextureAtlas, draw::draw_run, util::measure_height};

#[derive(Clone)]
pub enum TextFamily {
    Named(String),
    Proportional,
    Monospace,
}

#[derive(Clone)]
pub struct TextSpan {
    pub text: String,
    pub family: TextFamily,
    pub color: Color32,
    pub strong: bool,
    pub emphasis: bool,
    pub underline: bool,
    pub strikethrough: bool,
    pub code_background: bool,
    pub link: Option<String>,
}

pub struct LinkRegion {
    pub span_index: usize,
    pub row: usize,
    pub text: String,
    pub destination: String,
    pub rect: Rect,
}

pub struct ShapedTextOutput {
    pub response: egui::Response,
    pub links: Vec<LinkRegion>,
}

pub struct TextShaper {
    font_system: FontSystem,
    swash_cache: SwashCache,
    atlas: Option<TextureAtlas>,
}

impl Default for TextShaper {
    fn default() -> Self {
        Self {
            font_system: FontSystem::new(),
            swash_cache: SwashCache::new(),
            atlas: None,
        }
    }
}

impl TextShaper {
    pub fn render(
        &mut self,
        ui: &mut egui::Ui,
        spans: &[TextSpan],
        width: f32,
        font_size: f32,
        body_font: &str,
        align: Option<Align>,
    ) -> ShapedTextOutput {
        let text = spans
            .iter()
            .map(|span| span.text.as_str())
            .collect::<String>();
        if text.is_empty() {
            let (_, response) =
                ui.allocate_exact_size(egui::vec2(width, 0.0), egui::Sense::hover());
            return ShapedTextOutput {
                response,
                links: Vec::new(),
            };
        }

        let pixels_per_point = ui.ctx().pixels_per_point();
        let physical_font_size = font_size * pixels_per_point;
        let default_attrs = Attrs::new()
            .family(Family::Name(body_font))
            .color(Color::rgb(212, 212, 212));
        let has_rtl = contains_rtl_script(&text);
        let direction_prefix = if has_rtl { "\u{200e}" } else { "" };
        let attrs: Vec<_> = spans
            .iter()
            .map(|span| {
                let family = match &span.family {
                    TextFamily::Named(name) => Family::Name(name),
                    TextFamily::Proportional => Family::SansSerif,
                    TextFamily::Monospace => Family::Monospace,
                };
                Attrs::new()
                    .family(family)
                    .weight(if span.strong {
                        Weight::BOLD
                    } else {
                        Weight::NORMAL
                    })
                    .style(if span.emphasis {
                        Style::Italic
                    } else {
                        Style::Normal
                    })
                    .color(Color::rgba(
                        span.color.r(),
                        span.color.g(),
                        span.color.b(),
                        span.color.a(),
                    ))
            })
            .collect();
        let mut rich_spans = Vec::with_capacity(spans.len() + usize::from(has_rtl));
        if has_rtl {
            rich_spans.push((direction_prefix, default_attrs));
        }
        rich_spans.extend(
            spans
                .iter()
                .zip(&attrs)
                .map(|(span, attrs)| (span.text.as_str(), *attrs)),
        );
        let mut buffer = Buffer::new(
            &mut self.font_system,
            Metrics::relative(physical_font_size, 1.45),
        );
        buffer.set_rich_text(
            &mut self.font_system,
            rich_spans,
            default_attrs,
            Shaping::Advanced,
        );
        let align = if has_rtl && align.is_none() {
            Some(Align::Right)
        } else {
            align
        };
        for line in &mut buffer.lines {
            line.set_align(align);
        }
        let physical_width = (width * pixels_per_point).max(1.0);
        buffer.set_size(&mut self.font_system, Some(physical_width), None);
        if has_rtl && clips_visible_glyphs(&buffer, physical_width) {
            // Word wrapping can place part of a mixed-direction run outside the line.
            buffer.set_wrap(&mut self.font_system, Wrap::Glyph);
        }
        let height = (measure_height(&buffer) / pixels_per_point).max(font_size * 1.45);
        let (rect, response) =
            ui.allocate_exact_size(egui::vec2(width, height), egui::Sense::hover());
        let mut painter = ui.painter_at(rect);
        let mut links = Vec::new();
        let mut span_ranges = Vec::with_capacity(spans.len());
        let mut byte_offset = direction_prefix.len();
        for span in spans {
            let end = byte_offset + span.text.len();
            span_ranges.push(byte_offset..end);
            byte_offset = end;
        }
        let line_starts = line_byte_offsets(&buffer);

        for run in buffer.layout_runs() {
            let line_start = line_starts.get(run.line_i).copied().unwrap_or(0);
            for (span_index, span) in spans.iter().enumerate() {
                let Some(span_range) = span_ranges.get(span_index) else {
                    continue;
                };
                let mut bounds: Option<Rect> = None;
                for glyph in run.glyphs {
                    let glyph_start = line_start + glyph.start;
                    let glyph_end = line_start + glyph.end;
                    if glyph_start >= span_range.end || glyph_end <= span_range.start {
                        continue;
                    }
                    let glyph_rect = Rect::from_min_max(
                        egui::pos2(
                            rect.left() + glyph.x / pixels_per_point,
                            rect.top() + run.line_top / pixels_per_point,
                        ),
                        egui::pos2(
                            rect.left() + (glyph.x + glyph.w) / pixels_per_point,
                            rect.top() + (run.line_top + run.line_height) / pixels_per_point,
                        ),
                    );
                    bounds = Some(bounds.map_or(glyph_rect, |existing| existing.union(glyph_rect)));
                }
                let Some(bounds) = bounds.map(|bounds| bounds.intersect(rect)) else {
                    continue;
                };
                if bounds.width() <= 0.0 || bounds.height() <= 0.0 {
                    continue;
                }
                if span.code_background {
                    painter.rect_filled(bounds, 2.0, ui.visuals().code_bg_color);
                }
                let underline = span.underline || span.link.is_some();
                if underline {
                    let y = (rect.top()
                        + (run.line_top + run.line_height * 0.88) / pixels_per_point)
                        .min(rect.bottom());
                    painter.line_segment(
                        [egui::pos2(bounds.left(), y), egui::pos2(bounds.right(), y)],
                        Stroke::new(1.0_f32, span.color),
                    );
                }
                if span.strikethrough {
                    let y = rect.top() + (run.line_top + run.line_height * 0.52) / pixels_per_point;
                    painter.line_segment(
                        [egui::pos2(bounds.left(), y), egui::pos2(bounds.right(), y)],
                        Stroke::new(1.0_f32, span.color),
                    );
                }
                if let Some(destination) = &span.link {
                    links.push(LinkRegion {
                        span_index,
                        row: run.line_i,
                        text: span.text.clone(),
                        destination: destination.clone(),
                        rect: bounds.expand2(egui::vec2(2.0, 1.0)),
                    });
                }
            }
        }

        for run in buffer.layout_runs() {
            let atlas = self
                .atlas
                .get_or_insert_with(|| TextureAtlas::new(ui.ctx().clone(), Color32::WHITE));
            draw_run(
                &run,
                &mut self.font_system,
                &mut self.swash_cache,
                atlas,
                &mut painter,
                rect,
            );
        }
        if let Some(atlas) = self.atlas.as_mut() {
            atlas.trim();
        }
        ShapedTextOutput { response, links }
    }
}

fn clips_visible_glyphs(buffer: &Buffer, width: f32) -> bool {
    buffer.layout_runs().any(|run| {
        run.glyphs.iter().any(|glyph| {
            (glyph.x < -0.5 || glyph.x + glyph.w > width + 0.5)
                && run.text[glyph.start..glyph.end]
                    .chars()
                    .any(|ch| !ch.is_whitespace() && ch != '\u{200e}')
        })
    })
}

fn line_byte_offsets(buffer: &Buffer) -> Vec<usize> {
    let mut offsets = Vec::with_capacity(buffer.lines.len());
    let mut offset = 0;
    for line in &buffer.lines {
        offsets.push(offset);
        offset += line.text().len() + line.ending().as_str().len();
    }
    offsets
}
