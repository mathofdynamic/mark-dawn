use cosmic_text::{Affinity, Align, Buffer, Cursor, LayoutRun};
use egui::{pos2, vec2, Rect};
use unicode_segmentation::UnicodeSegmentation;

/// Returns the caret rectangle in the same physical coordinates as the glyphs.
pub fn cursor_pos(buf: &Buffer, cursor: Cursor) -> Option<Rect> {
    let line = buf.lines.get(cursor.line)?;
    let width = buf.size().0;
    let rect = |x: f32, run: &LayoutRun| {
        let x = width.map_or(x, |width| x.min((width - 1.0).max(0.0)));
        Rect::from_min_size(pos2(x, run.line_top), vec2(1.0, run.line_height))
    };
    let mut alternate = None;
    for run in buf
        .layout_runs()
        .skip_while(|run| run.line_i < cursor.line)
        .take_while(|run| run.line_i == cursor.line)
    {
        if run.glyphs.is_empty() {
            let width = width.unwrap_or(0.0);
            let x = match line.align() {
                Some(Align::Right | Align::End) => width,
                Some(Align::Center) => width * 0.5,
                _ => 0.0,
            };
            alternate.get_or_insert(rect(x, &run));
        }
        for glyph in run.glyphs {
            let (start, end) = if glyph.level.is_rtl() {
                (glyph.x + glyph.w, glyph.x)
            } else {
                (glyph.x, glyph.x + glyph.w)
            };
            let edge = if cursor.index == glyph.start {
                Some((start, Affinity::After))
            } else if cursor.index == glyph.end {
                Some((end, Affinity::Before))
            } else {
                None
            };
            if let Some((x, affinity)) = edge {
                if affinity == cursor.affinity {
                    return Some(rect(x, &run));
                }
                alternate.get_or_insert(rect(x, &run));
            } else if glyph.start < cursor.index && cursor.index < glyph.end {
                let cluster = &run.text[glyph.start..glyph.end];
                let before = cluster
                    .grapheme_indices(true)
                    .take_while(|(index, _)| glyph.start + index < cursor.index)
                    .count();
                let total = cluster.graphemes(true).count().max(1);
                return Some(rect(
                    start + (end - start) * before as f32 / total as f32,
                    &run,
                ));
            }
        }
    }
    alternate
}
fn end_cursor(run: &LayoutRun) -> Option<Cursor> {
    match run.rtl {
        true => {
            // |..
            run.glyphs
                .first()
                .map(|glyph| Cursor::new_with_affinity(run.line_i, glyph.start, Affinity::After))
        }
        false => {
            // ..|
            run.glyphs
                .last()
                .map(|glyph| Cursor::new_with_affinity(run.line_i, glyph.end, Affinity::Before))
        }
    }
}

#[derive(Debug)]
pub struct LineSelection {
    x_left: f32,
    x_width: f32,
    line_top: f32,
    line_height: f32,
    end_of_line_included: bool,
}

impl LineSelection {
    pub fn new(run: &LayoutRun, (start, end): (Cursor, Cursor)) -> Option<Self> {
        run.highlight(start, end)
            .or_else(|| {
                // Highlight function is based on glyphs, so it won't return anything even if
                // it's within the selection.
                // Affinity messes up with 0 indexes sometimes
                let buffer_line_range = start.line..=end.line;
                if run.glyphs.is_empty() && buffer_line_range.contains(&run.line_i) {
                    (0.0, 0.0).into()
                } else {
                    None
                }
            })
            .map(|(x_left, x_width)| {
                let end_of_line_included = match end_cursor(run) {
                    None => true,
                    Some(end_cursor) => end_cursor <= end,
                };
                LineSelection {
                    x_left,
                    x_width,
                    line_top: run.line_top,
                    line_height: run.line_height,
                    end_of_line_included,
                }
            })
    }

    pub fn end_of_line_included(&self) -> bool {
        self.end_of_line_included
    }

    /// In **physical pixels**
    pub fn x_left_and_width(&self) -> (f32, f32) {
        (self.x_left, self.x_width)
    }

    /// In **physical pixels**
    pub fn line_top(&self) -> f32 {
        self.line_top
    }

    /// In **physical pixels**
    pub fn line_height(&self) -> f32 {
        self.line_height
    }
}
