use crate::gfx::canvas::{rounded_rect_path, Canvas, FitMode};
use tiny_skia::{Color, FillRule, Paint, Pixmap, PixmapPaint, Transform};

/// Compute box widths for a 3-pass box blur approximating Gaussian blur of standard deviation `sigma`.
fn boxes_for_gauss(sigma: f32, n: usize) -> Vec<usize> {
    if sigma <= 0.0 {
        return vec![1; n];
    }
    let w_ideal = ((12.0 * sigma * sigma / n as f32) + 1.0).sqrt();
    let mut wl = w_ideal.floor() as usize;
    if wl.is_multiple_of(2) {
        wl = wl.saturating_sub(1);
    }
    let wl = wl.max(1);
    let wu = wl + 2;
    let m_ideal = (12.0 * sigma * sigma
        - (n * wl * wl) as f32
        - (4 * n * wl) as f32
        - (3 * n) as f32)
        / (-4_isize * wl as isize - 4) as f32;
    let m = m_ideal.round().clamp(0.0, n as f32) as usize;
    (0..n).map(|i| if i < m { wl } else { wu }).collect()
}

fn box_blur_h_rgba(src: &[u8], dst: &mut [u8], w: usize, h: usize, radius: usize) {
    if radius == 0 || w == 0 || h == 0 {
        dst.copy_from_slice(src);
        return;
    }
    let iarr = 1.0 / (radius + radius + 1) as f32;
    let r = radius as isize;
    let wi = w as isize;

    for y in 0..h {
        let row = y * w * 4;
        let mut acc = [0.0_f32; 4];
        for kx in -r..=r {
            let cx = kx.clamp(0, wi - 1) as usize;
            let idx = row + cx * 4;
            acc[0] += src[idx] as f32;
            acc[1] += src[idx + 1] as f32;
            acc[2] += src[idx + 2] as f32;
            acc[3] += src[idx + 3] as f32;
        }
        for x in 0..w {
            let out_idx = row + x * 4;
            dst[out_idx] = (acc[0] * iarr).round().clamp(0.0, 255.0) as u8;
            dst[out_idx + 1] = (acc[1] * iarr).round().clamp(0.0, 255.0) as u8;
            dst[out_idx + 2] = (acc[2] * iarr).round().clamp(0.0, 255.0) as u8;
            dst[out_idx + 3] = (acc[3] * iarr).round().clamp(0.0, 255.0) as u8;

            let left = (x as isize - r).clamp(0, wi - 1) as usize;
            let right = (x as isize + r + 1).clamp(0, wi - 1) as usize;
            let l_idx = row + left * 4;
            let r_idx = row + right * 4;
            acc[0] += src[r_idx] as f32 - src[l_idx] as f32;
            acc[1] += src[r_idx + 1] as f32 - src[l_idx + 1] as f32;
            acc[2] += src[r_idx + 2] as f32 - src[l_idx + 2] as f32;
            acc[3] += src[r_idx + 3] as f32 - src[l_idx + 3] as f32;
        }
    }
}

fn box_blur_v_rgba(src: &[u8], dst: &mut [u8], w: usize, h: usize, radius: usize) {
    if radius == 0 || w == 0 || h == 0 {
        dst.copy_from_slice(src);
        return;
    }
    let iarr = 1.0 / (radius + radius + 1) as f32;
    let r = radius as isize;
    let hi = h as isize;
    let stride = w * 4;

    for x in 0..w {
        let col = x * 4;
        let mut acc = [0.0_f32; 4];
        for ky in -r..=r {
            let cy = ky.clamp(0, hi - 1) as usize;
            let idx = cy * stride + col;
            acc[0] += src[idx] as f32;
            acc[1] += src[idx + 1] as f32;
            acc[2] += src[idx + 2] as f32;
            acc[3] += src[idx + 3] as f32;
        }
        for y in 0..h {
            let out_idx = y * stride + col;
            dst[out_idx] = (acc[0] * iarr).round().clamp(0.0, 255.0) as u8;
            dst[out_idx + 1] = (acc[1] * iarr).round().clamp(0.0, 255.0) as u8;
            dst[out_idx + 2] = (acc[2] * iarr).round().clamp(0.0, 255.0) as u8;
            dst[out_idx + 3] = (acc[3] * iarr).round().clamp(0.0, 255.0) as u8;

            let top = (y as isize - r).clamp(0, hi - 1) as usize;
            let bot = (y as isize + r + 1).clamp(0, hi - 1) as usize;
            let t_idx = top * stride + col;
            let b_idx = bot * stride + col;
            acc[0] += src[b_idx] as f32 - src[t_idx] as f32;
            acc[1] += src[b_idx + 1] as f32 - src[t_idx + 1] as f32;
            acc[2] += src[b_idx + 2] as f32 - src[t_idx + 2] as f32;
            acc[3] += src[b_idx + 3] as f32 - src[t_idx + 3] as f32;
        }
    }
}

pub fn blur_pixmap_inplace(pm: &mut Pixmap, sigma: f32) {
    if sigma <= 0.3 {
        return;
    }
    let w = pm.width() as usize;
    let h = pm.height() as usize;
    let boxes = boxes_for_gauss(sigma, 3);
    let mut tmp = vec![0u8; w * h * 4];
    let data = pm.data_mut();
    for bw in boxes {
        let r = (bw - 1) / 2;
        if r > 0 {
            box_blur_h_rgba(data, &mut tmp, w, h, r);
            box_blur_v_rgba(&tmp, data, w, h, r);
        }
    }
}

/// CSS `blur(r)` has standard deviation sigma = r / 2.0 (or in Skia/Blink blur-radius = 2 * sigma).
pub fn draw_rounded_box_shadow(
    dst: &mut Canvas,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    radius: f32,
    offset_x: f32,
    offset_y: f32,
    css_blur_radius: f32,
    color: Color,
    transform: Transform,
) {
    let sigma = (css_blur_radius * 0.5).max(0.0);
    let pad = (sigma * 3.0).ceil() + 2.0;
    let pw = (w + pad * 2.0).ceil().max(1.0) as u32;
    let ph = (h + pad * 2.0).ceil().max(1.0) as u32;
    let mut pm = Pixmap::new(pw, ph).expect("shadow pixmap");
    if let Some(path) = rounded_rect_path(pad, pad, w, h, [radius; 4]) {
        let mut paint = Paint::default();
        paint.set_color(color);
        paint.anti_alias = true;
        pm.fill_path(&path, &paint, FillRule::Winding, Transform::identity(), None);
    }
    blur_pixmap_inplace(&mut pm, sigma);

    let paint = PixmapPaint::default();
    let tf = transform.pre_translate(x + offset_x - pad, y + offset_y - pad);
    dst.pixmap.draw_pixmap(0, 0, pm.as_ref(), &paint, tf, None);
}

pub fn draw_drop_shadow(
    dst: &mut Canvas,
    src: &Pixmap,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    offset_x: f32,
    offset_y: f32,
    css_blur_radius: f32,
    color: Color,
    fit: FitMode,
    transform: Transform,
) {
    let sigma = (css_blur_radius * 0.5).max(0.0);
    let pad = (sigma * 3.0).ceil() + 2.0;
    let (dx, dy, dw, dh) =
        Canvas::compute_fit_rect(src.width() as f32, src.height() as f32, x, y, w, h, fit);
    let pw = (dw + pad * 2.0).ceil().max(1.0) as u32;
    let ph = (dh + pad * 2.0).ceil().max(1.0) as u32;

    let mut shadow_canvas = Canvas::new(pw, ph);
    shadow_canvas.draw_alpha_mask_tinted(
        src,
        pad,
        pad,
        dw,
        dh,
        color,
        FitMode::Stretch,
        Transform::identity(),
    );
    blur_pixmap_inplace(&mut shadow_canvas.pixmap, sigma);

    let paint = PixmapPaint::default();
    let tf = transform.pre_translate(dx + offset_x - pad, dy + offset_y - pad);
    dst.pixmap
        .draw_pixmap(0, 0, shadow_canvas.pixmap.as_ref(), &paint, tf, None);
}
