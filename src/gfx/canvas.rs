use crate::assets::rgba_to_pixmap;
use image::{imageops::FilterType, RgbaImage};
use tiny_skia::{
    Color, FillRule, GradientStop, LinearGradient, Mask, Paint, Path, PathBuilder,
    Pixmap, PixmapPaint, Point, SpreadMode, Stroke, Transform,
};

pub const REM: f32 = 16.0;

#[inline]
pub fn rem(v: f32) -> f32 {
    v * REM
}

pub fn hex_color(hex: &str) -> Color {
    let s = hex.trim().trim_start_matches('#');
    match s.len() {
        6 => {
            let r = u8::from_str_radix(&s[0..2], 16).unwrap_or(0);
            let g = u8::from_str_radix(&s[2..4], 16).unwrap_or(0);
            let b = u8::from_str_radix(&s[4..6], 16).unwrap_or(0);
            Color::from_rgba8(r, g, b, 255)
        }
        8 => {
            let r = u8::from_str_radix(&s[0..2], 16).unwrap_or(0);
            let g = u8::from_str_radix(&s[2..4], 16).unwrap_or(0);
            let b = u8::from_str_radix(&s[4..6], 16).unwrap_or(0);
            let a = u8::from_str_radix(&s[6..8], 16).unwrap_or(255);
            Color::from_rgba8(r, g, b, a)
        }
        3 => {
            let r = u8::from_str_radix(&s[0..1], 16).unwrap_or(0) * 17;
            let g = u8::from_str_radix(&s[1..2], 16).unwrap_or(0) * 17;
            let b = u8::from_str_radix(&s[2..3], 16).unwrap_or(0) * 17;
            Color::from_rgba8(r, g, b, 255)
        }
        _ => Color::BLACK,
    }
}

pub fn with_alpha(c: Color, alpha: f32) -> Color {
    Color::from_rgba(c.red(), c.green(), c.blue(), (c.alpha() * alpha).clamp(0.0, 1.0))
        .unwrap_or(c)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FitMode {
    Stretch,
    Contain,
    Cover,
}

pub fn rounded_rect_path(x: f32, y: f32, w: f32, h: f32, radii: [f32; 4]) -> Option<Path> {
    if w <= 0.0 || h <= 0.0 {
        return None;
    }
    let max_r = (w * 0.5).min(h * 0.5);
    let [tl, tr, br, bl] = radii.map(|r| r.clamp(0.0, max_r));
    let k = 0.552_284_8_f32; // 4*(sqrt(2)-1)/3

    let mut pb = PathBuilder::new();
    pb.move_to(x + tl, y);
    pb.line_to(x + w - tr, y);
    if tr > 0.0 {
        pb.cubic_to(
            x + w - tr * (1.0 - k),
            y,
            x + w,
            y + tr * (1.0 - k),
            x + w,
            y + tr,
        );
    }
    pb.line_to(x + w, y + h - br);
    if br > 0.0 {
        pb.cubic_to(
            x + w,
            y + h - br * (1.0 - k),
            x + w - br * (1.0 - k),
            y + h,
            x + w - br,
            y + h,
        );
    }
    pb.line_to(x + bl, y + h);
    if bl > 0.0 {
        pb.cubic_to(
            x + bl * (1.0 - k),
            y + h,
            x,
            y + h - bl * (1.0 - k),
            x,
            y + h - bl,
        );
    }
    pb.line_to(x, y + tl);
    if tl > 0.0 {
        pb.cubic_to(
            x,
            y + tl * (1.0 - k),
            x + tl * (1.0 - k),
            y,
            x + tl,
            y,
        );
    }
    pb.close();
    pb.finish()
}

pub fn pixmap_to_rgba(pm: &Pixmap) -> RgbaImage {
    let w = pm.width();
    let h = pm.height();
    let mut out = vec![0u8; (w * h * 4) as usize];
    for (s, d) in pm.data().as_chunks::<4>().0.iter().zip(out.chunks_exact_mut(4)) {
        let a = s[3];
        if a == 0 {
            d.fill(0);
        } else if a == 255 {
            d[0] = s[0];
            d[1] = s[1];
            d[2] = s[2];
            d[3] = 255;
        } else {
            let af = a as f32 / 255.0;
            d[0] = (s[0] as f32 / af).round().min(255.0) as u8;
            d[1] = (s[1] as f32 / af).round().min(255.0) as u8;
            d[2] = (s[2] as f32 / af).round().min(255.0) as u8;
            d[3] = a;
        }
    }
    RgbaImage::from_raw(w, h, out).expect("rgba dimensions")
}

pub fn resize_pixmap_hq(src: &Pixmap, target_w: u32, target_h: u32) -> Pixmap {
    let tw = target_w.max(1);
    let th = target_h.max(1);
    if src.width() == tw && src.height() == th {
        return src.clone();
    }
    let rgba = pixmap_to_rgba(src);
    let resized = image::imageops::resize(&rgba, tw, th, FilterType::CatmullRom);
    rgba_to_pixmap(&resized)
}

pub fn tint_alpha_mask(src: &Pixmap, color: Color) -> Pixmap {
    let mut pm = Pixmap::new(src.width(), src.height()).expect("pixmap alloc");
    let cr = (color.red() * 255.0).round() as u32;
    let cg = (color.green() * 255.0).round() as u32;
    let cb = (color.blue() * 255.0).round() as u32;
    let ca = color.alpha();

    for (s, d) in src.data().as_chunks::<4>().0.iter().zip(pm.data_mut().chunks_exact_mut(4)) {
        let a = ((s[3] as f32) * ca).round().clamp(0.0, 255.0) as u32;
        if a == 0 {
            d.fill(0);
        } else {
            d[0] = ((cr * a + 127) / 255) as u8;
            d[1] = ((cg * a + 127) / 255) as u8;
            d[2] = ((cb * a + 127) / 255) as u8;
            d[3] = a as u8;
        }
    }
    pm
}

pub fn brightness_pixmap(src: &Pixmap, factor: f32) -> Pixmap {
    let mut pm = src.clone();
    for d in pm.data_mut().as_chunks_mut::<4>().0 {
        d[0] = ((d[0] as f32 * factor).round().clamp(0.0, d[3] as f32)) as u8;
        d[1] = ((d[1] as f32 * factor).round().clamp(0.0, d[3] as f32)) as u8;
        d[2] = ((d[2] as f32 * factor).round().clamp(0.0, d[3] as f32)) as u8;
    }
    pm
}

pub fn apply_gradient_masks(
    src: &Pixmap,
    vertical_stops: &[(f32, f32)],
    horizontal_stops: &[(f32, f32)],
) -> Pixmap {
    let w = src.width() as usize;
    let h = src.height() as usize;
    let mut pm = src.clone();
    let sample_stops = |stops: &[(f32, f32)], t: f32| -> f32 {
        if stops.is_empty() {
            return 1.0;
        }
        if t <= stops[0].0 {
            return stops[0].1;
        }
        for pair in stops.windows(2) {
            let (t0, a0) = pair[0];
            let (t1, a1) = pair[1];
            if t <= t1 {
                let f = if (t1 - t0).abs() < 1e-6 {
                    0.0
                } else {
                    (t - t0) / (t1 - t0)
                };
                return a0 + (a1 - a0) * f;
            }
        }
        stops.last().unwrap().1
    };

    let row_factors: Vec<f32> = (0..h)
        .map(|y| {
            let ty = if h <= 1 { 0.0 } else { y as f32 / (h - 1) as f32 };
            sample_stops(vertical_stops, ty)
        })
        .collect();
    let col_factors: Vec<f32> = (0..w)
        .map(|x| {
            let tx = if w <= 1 { 0.0 } else { x as f32 / (w - 1) as f32 };
            sample_stops(horizontal_stops, tx)
        })
        .collect();

    let data = pm.data_mut();
    for y in 0..h {
        let rf = row_factors[y];
        let row_start = y * w * 4;
        for x in 0..w {
            let factor = (rf * col_factors[x]).clamp(0.0, 1.0);
            if factor < 0.999 {
                let idx = row_start + x * 4;
                data[idx] = (data[idx] as f32 * factor).round() as u8;
                data[idx + 1] = (data[idx + 1] as f32 * factor).round() as u8;
                data[idx + 2] = (data[idx + 2] as f32 * factor).round() as u8;
                data[idx + 3] = (data[idx + 3] as f32 * factor).round() as u8;
            }
        }
    }
    pm
}

pub struct Canvas {
    pub pixmap: Pixmap,
}

impl Canvas {
    pub fn new(width: u32, height: u32) -> Self {
        let pixmap = Pixmap::new(width.max(1), height.max(1)).expect("failed to allocate canvas");
        Self { pixmap }
    }

    pub fn width(&self) -> f32 {
        self.pixmap.width() as f32
    }

    pub fn height(&self) -> f32 {
        self.pixmap.height() as f32
    }

    pub fn fill(&mut self, color: Color) {
        self.pixmap.fill(color);
    }

    pub fn fill_rounded_rect_radii(
        &mut self,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        radii: [f32; 4],
        color: Color,
        transform: Transform,
    ) {
        let Some(path) = rounded_rect_path(x, y, w, h, radii) else {
            return;
        };
        let mut paint = Paint::default();
        paint.set_color(color);
        paint.anti_alias = true;
        self.pixmap
            .fill_path(&path, &paint, FillRule::Winding, transform, None);
    }

    pub fn fill_rounded_rect(&mut self, x: f32, y: f32, w: f32, h: f32, radius: f32, color: Color) {
        self.fill_rounded_rect_radii(x, y, w, h, [radius; 4], color, Transform::identity());
    }

    pub fn stroke_rounded_rect_radii(
        &mut self,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        radii: [f32; 4],
        stroke_width: f32,
        color: Color,
        transform: Transform,
    ) {
        let inset = if stroke_width <= 1.5 { 0.5 } else { 0.0 };
        let Some(path) = rounded_rect_path(
            x + inset,
            y + inset,
            (w - inset * 2.0).max(0.0),
            (h - inset * 2.0).max(0.0),
            radii,
        ) else {
            return;
        };
        let mut paint = Paint::default();
        paint.set_color(color);
        paint.anti_alias = true;
        let stroke = Stroke {
            width: stroke_width,
            ..Stroke::default()
        };
        self.pixmap.stroke_path(&path, &paint, &stroke, transform, None);
    }

    pub fn stroke_rounded_rect(
        &mut self,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        radius: f32,
        stroke_width: f32,
        color: Color,
    ) {
        self.stroke_rounded_rect_radii(
            x,
            y,
            w,
            h,
            [radius; 4],
            stroke_width,
            color,
            Transform::identity(),
        );
    }

    pub fn fill_rect(&mut self, x: f32, y: f32, w: f32, h: f32, color: Color) {
        self.fill_rounded_rect_radii(x, y, w, h, [0.0; 4], color, Transform::identity());
    }

    pub fn draw_dashed_line(&mut self, x: f32, y: f32, width: f32, height: f32, color: Color) {
        let dash = 14.0_f32;
        let gap = 6.0_f32;
        let step = dash + gap;
        let mut cur = 0.0_f32;
        while cur < width {
            let dw = dash.min(width - cur);
            self.fill_rect(x + cur, y, dw, height, color);
            cur += step;
        }
    }

    pub fn draw_linear_gradient_v(
        &mut self,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        stops: Vec<GradientStop>,
    ) {
        let Some(path) = rounded_rect_path(x, y, w, h, [0.0; 4]) else {
            return;
        };
        let Some(shader) = LinearGradient::new(
            Point::from_xy(x, y),
            Point::from_xy(x, y + h),
            stops,
            SpreadMode::Pad,
            Transform::identity(),
        ) else {
            return;
        };
        let paint = Paint {
            shader,
            anti_alias: true,
            ..Paint::default()
        };
        self.pixmap
            .fill_path(&path, &paint, FillRule::Winding, Transform::identity(), None);
    }

    pub fn draw_polyline_filled_and_stroked(
        &mut self,
        points: &[(f32, f32)],
        fill_color: Color,
        stroke_color: Color,
        stroke_width: f32,
        transform: Transform,
    ) {
        if points.len() < 2 {
            return;
        }
        let mut pb = PathBuilder::new();
        pb.move_to(points[0].0, points[0].1);
        for &(px, py) in &points[1..] {
            pb.line_to(px, py);
        }
        if let Some(path) = pb.finish() {
            let mut fill_paint = Paint::default();
            fill_paint.set_color(fill_color);
            fill_paint.anti_alias = true;
            self.pixmap
                .fill_path(&path, &fill_paint, FillRule::Winding, transform, None);

            let mut stroke_paint = Paint::default();
            stroke_paint.set_color(stroke_color);
            stroke_paint.anti_alias = true;
            let stroke = Stroke {
                width: stroke_width,
                ..Stroke::default()
            };
            self.pixmap
                .stroke_path(&path, &stroke_paint, &stroke, transform, None);
        }
    }

    pub fn compute_fit_rect(
        src_w: f32,
        src_h: f32,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        fit: FitMode,
    ) -> (f32, f32, f32, f32) {
        match fit {
            FitMode::Stretch => (x, y, w, h),
            FitMode::Contain => {
                let scale = (w / src_w).min(h / src_h);
                let dw = src_w * scale;
                let dh = src_h * scale;
                (x + (w - dw) * 0.5, y + (h - dh) * 0.5, dw, dh)
            }
            FitMode::Cover => {
                let scale = (w / src_w).max(h / src_h);
                let dw = src_w * scale;
                let dh = src_h * scale;
                (x + (w - dw) * 0.5, y + (h - dh) * 0.5, dw, dh)
            }
        }
    }

    pub fn draw_pixmap_rect(
        &mut self,
        src: &Pixmap,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        fit: FitMode,
        opacity: f32,
        transform: Transform,
        clip: Option<&Mask>,
    ) {
        if w <= 0.0 || h <= 0.0 || opacity <= 0.0 {
            return;
        }
        let sw = src.width() as f32;
        let sh = src.height() as f32;
        let (dx, dy, dw, dh) = Self::compute_fit_rect(sw, sh, x, y, w, h, fit);

        let needs_hq = dw < sw * 0.85 || dh < sh * 0.85;
        let owned_scaled;
        let draw_src = if needs_hq {
            owned_scaled = resize_pixmap_hq(src, dw.round().max(1.0) as u32, dh.round().max(1.0) as u32);
            &owned_scaled
        } else {
            src
        };

        let sx = dw / draw_src.width() as f32;
        let sy = dh / draw_src.height() as f32;
        let img_tf = transform.pre_translate(dx, dy).pre_scale(sx, sy);

        let paint = PixmapPaint {
            opacity,
            quality: tiny_skia::FilterQuality::Bilinear,
            ..PixmapPaint::default()
        };

        if fit == FitMode::Cover && clip.is_none()
            && let Some(clip_path) = rounded_rect_path(x, y, w, h, [0.0; 4]) {
                let mut mask = Mask::new(self.pixmap.width(), self.pixmap.height()).unwrap();
                mask.fill_path(&clip_path, FillRule::Winding, true, transform);
                self.pixmap
                    .draw_pixmap(0, 0, draw_src.as_ref(), &paint, img_tf, Some(&mask));
                return;
            }

        self.pixmap
            .draw_pixmap(0, 0, draw_src.as_ref(), &paint, img_tf, clip);
    }

    pub fn draw_pixmap_rounded_clipped(
        &mut self,
        src: &Pixmap,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        radius: f32,
        fit: FitMode,
        opacity: f32,
        transform: Transform,
    ) {
        let Some(clip_path) = rounded_rect_path(x, y, w, h, [radius; 4]) else {
            return;
        };
        let mut mask = Mask::new(self.pixmap.width(), self.pixmap.height()).unwrap();
        mask.fill_path(&clip_path, FillRule::Winding, true, transform);
        self.draw_pixmap_rect(src, x, y, w, h, fit, opacity, transform, Some(&mask));
    }

    pub fn draw_alpha_mask_tinted(
        &mut self,
        src: &Pixmap,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        color: Color,
        fit: FitMode,
        transform: Transform,
    ) {
        let (dx, dy, dw, dh) =
            Self::compute_fit_rect(src.width() as f32, src.height() as f32, x, y, w, h, fit);
        let scaled = resize_pixmap_hq(src, dw.round().max(1.0) as u32, dh.round().max(1.0) as u32);
        let tinted = tint_alpha_mask(&scaled, color);
        let paint = PixmapPaint::default();
        let tf = transform.pre_translate(dx, dy);
        self.pixmap.draw_pixmap(0, 0, tinted.as_ref(), &paint, tf, None);
    }

    #[allow(dead_code)]
    pub fn draw_rect_unused_placeholder(&mut self) {}
}
