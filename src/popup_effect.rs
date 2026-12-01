use eframe::{egui, egui_glow::CallbackFn, glow};
use glow::HasContext as _;
use std::{
    num::NonZeroU32,
    sync::{Arc, Mutex},
};

#[derive(Default)]
pub struct PopupEffect(Arc<Mutex<Vec<BlurTarget>>>);

struct BlurTarget {
    texture: glow::Texture,
    frame: glow::Framebuffer,
    size: [i32; 2],
}

impl PopupEffect {
    pub fn paint(&self, ctx: &egui::Context, radius: f32) {
        let radius = radius.clamp(0.0, 24.0);
        if radius < 1.0 {
            return;
        }
        let screen = ctx.screen_rect();
        let areas = ctx.memory(|memory| {
            memory
                .areas()
                .visible_layer_ids()
                .into_iter()
                .filter(|layer| {
                    matches!(
                        layer.order,
                        egui::Order::Middle | egui::Order::Foreground | egui::Order::Tooltip
                    )
                })
                .filter_map(|layer| {
                    memory
                        .area_rect(layer.id)
                        .map(|rect| (layer, rect.intersect(screen)))
                })
                .filter(|(_, rect)| rect.width() > 20.0 && rect.height() > 12.0)
                .collect::<Vec<_>>()
        });
        ctx.graphics_mut(|graphics| {
            for (layer, rect) in areas {
                let Some(list) = graphics.get_mut(layer) else {
                    continue;
                };
                if list.is_empty() {
                    continue;
                }
                let cache = self.0.clone();
                let effect = egui::epaint::Shape::Callback(egui::PaintCallback {
                    rect,
                    callback: Arc::new(CallbackFn::new(move |info, painter| {
                        if let Ok(mut cache) = cache.lock() {
                            paint_blur(painter.gl(), &mut cache, info, radius);
                        }
                    })),
                });
                let mut painted = egui::layers::PaintList::default();
                painted.add(rect, effect);
                for entry in list.all_entries() {
                    painted.add(entry.clip_rect, entry.shape.clone());
                }
                *list = painted;
            }
        });
    }

    pub fn release(&mut self, gl: &glow::Context) {
        if let Ok(mut targets) = self.0.lock() {
            for target in targets.drain(..) {
                // These objects were allocated by this same renderer.
                unsafe {
                    gl.delete_framebuffer(target.frame);
                    gl.delete_texture(target.texture);
                }
            }
        }
    }
}

fn paint_blur(
    gl: &glow::Context,
    cache: &mut Vec<BlurTarget>,
    info: egui::PaintCallbackInfo,
    radius: f32,
) {
    let area = info.viewport_in_pixels();
    let mut size = [area.width_px, area.height_px];
    if size[0] < 4 || size[1] < 4 {
        return;
    }
    let bounds = (
        area.left_px,
        area.from_bottom_px,
        area.left_px + size[0],
        area.from_bottom_px + size[1],
    );
    // The egui callback runs on the active GL thread. Restore framebuffer bindings before returning.
    unsafe {
        let framebuffer = |binding| {
            NonZeroU32::new(gl.get_parameter_i32(binding) as u32).map(glow::NativeFramebuffer)
        };
        let read = framebuffer(glow::READ_FRAMEBUFFER_BINDING);
        let draw = framebuffer(glow::DRAW_FRAMEBUFFER_BINDING);
        let scissor = gl.is_enabled(glow::SCISSOR_TEST);
        gl.disable(glow::SCISSOR_TEST);
        let mut from = bounds;
        let steps = (1.0 + radius * info.pixels_per_point / 2.0).clamp(2.0, 24.0);
        let mut remaining = steps;
        let mut index = 0;
        let mut from_frame = draw;
        while remaining > 1.1 && size[0] >= 4 && size[1] >= 4 {
            let factor = remaining.min(2.0);
            size = size.map(|dimension| (dimension as f32 / factor).round().max(1.0) as i32);
            let Some(target) = target(gl, cache, index, size) else {
                break;
            };
            gl.bind_framebuffer(glow::READ_FRAMEBUFFER, from_frame);
            gl.bind_framebuffer(glow::DRAW_FRAMEBUFFER, Some(target.frame));
            gl.blit_framebuffer(
                from.0,
                from.1,
                from.2,
                from.3,
                0,
                0,
                size[0],
                size[1],
                glow::COLOR_BUFFER_BIT,
                glow::LINEAR,
            );
            from_frame = Some(target.frame);
            from = (0, 0, size[0], size[1]);
            remaining /= factor;
            index += 1;
        }
        if index > 0 {
            gl.bind_framebuffer(glow::READ_FRAMEBUFFER, from_frame);
            gl.bind_framebuffer(glow::DRAW_FRAMEBUFFER, draw);
            gl.blit_framebuffer(
                from.0,
                from.1,
                from.2,
                from.3,
                bounds.0,
                bounds.1,
                bounds.2,
                bounds.3,
                glow::COLOR_BUFFER_BIT,
                glow::LINEAR,
            );
        }
        gl.bind_framebuffer(glow::READ_FRAMEBUFFER, read);
        gl.bind_framebuffer(glow::DRAW_FRAMEBUFFER, draw);
        if scissor {
            gl.enable(glow::SCISSOR_TEST);
        }
    }
}

unsafe fn target<'a>(
    gl: &glow::Context,
    cache: &'a mut Vec<BlurTarget>,
    index: usize,
    size: [i32; 2],
) -> Option<&'a BlurTarget> {
    if index == cache.len() {
        let frame = gl.create_framebuffer().ok()?;
        let texture = match gl.create_texture() {
            Ok(texture) => texture,
            Err(_) => {
                gl.delete_framebuffer(frame);
                return None;
            }
        };
        cache.push(BlurTarget {
            frame,
            texture,
            size: [0, 0],
        });
    }
    let target = cache.get_mut(index)?;
    if target.size != size {
        gl.bind_texture(glow::TEXTURE_2D, Some(target.texture));
        gl.tex_parameter_i32(
            glow::TEXTURE_2D,
            glow::TEXTURE_MIN_FILTER,
            glow::LINEAR as i32,
        );
        gl.tex_parameter_i32(
            glow::TEXTURE_2D,
            glow::TEXTURE_MAG_FILTER,
            glow::LINEAR as i32,
        );
        gl.tex_image_2d(
            glow::TEXTURE_2D,
            0,
            glow::RGBA8 as i32,
            size[0],
            size[1],
            0,
            glow::RGBA,
            glow::UNSIGNED_BYTE,
            glow::PixelUnpackData::Slice(None),
        );
        gl.bind_framebuffer(glow::DRAW_FRAMEBUFFER, Some(target.frame));
        gl.framebuffer_texture_2d(
            glow::DRAW_FRAMEBUFFER,
            glow::COLOR_ATTACHMENT0,
            glow::TEXTURE_2D,
            Some(target.texture),
            0,
        );
        if gl.check_framebuffer_status(glow::DRAW_FRAMEBUFFER) != glow::FRAMEBUFFER_COMPLETE {
            return None;
        }
        target.size = size;
    }
    Some(target)
}
