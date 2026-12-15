/// Fast Porter-Duff Source-Over RGBA alpha compositor for NDI output.
/// Composites a transparent/semi-transparent UI overlay (lyrics, lower-third, props)
/// directly onto an opaque video frame buffer before sending to NDI.

pub fn blend_overlay_onto_video(
    video_rgba: &[u8],
    overlay_rgba: &[u8],
    out: &mut Vec<u8>,
) {
    let len = video_rgba.len();
    if out.len() != len {
        out.resize(len, 0);
    }
    if overlay_rgba.len() != len {
        out.copy_from_slice(video_rgba);
        return;
    }

    for i in (0..len).step_by(4) {
        let oa = overlay_rgba[i + 3] as u32;
        if oa == 0 {
            out[i] = video_rgba[i];
            out[i + 1] = video_rgba[i + 1];
            out[i + 2] = video_rgba[i + 2];
            out[i + 3] = video_rgba[i + 3];
        } else if oa == 255 {
            out[i] = overlay_rgba[i];
            out[i + 1] = overlay_rgba[i + 1];
            out[i + 2] = overlay_rgba[i + 2];
            out[i + 3] = 255;
        } else {
            let inv = 255 - oa;
            let vr = video_rgba[i] as u32;
            let vg = video_rgba[i + 1] as u32;
            let vb = video_rgba[i + 2] as u32;
            let va = video_rgba[i + 3] as u32;
            let or = overlay_rgba[i] as u32;
            let og = overlay_rgba[i + 1] as u32;
            let ob = overlay_rgba[i + 2] as u32;

            out[i] = ((or * oa + vr * inv + 127) / 255) as u8;
            out[i + 1] = ((og * oa + vg * inv + 127) / 255) as u8;
            out[i + 2] = ((ob * oa + vb * inv + 127) / 255) as u8;
            out[i + 3] = (oa + (va * inv + 127) / 255).min(255) as u8;
        }
    }
}

/// Returns true if any pixel in an RGBA buffer has non-zero alpha.
pub fn has_visible_pixels(rgba: &[u8]) -> bool {
    rgba.chunks_exact(4).any(|px| px[3] > 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blends_transparent_opaque_and_semi_transparent_pixels() {
        let video = vec![
            100, 150, 200, 255, // pixel 0: fully transparent overlay -> keeps video
            100, 150, 200, 255, // pixel 1: fully opaque overlay -> takes overlay
            0, 0, 200, 255,     // pixel 2: ~50% red overlay over blue video
        ];
        let overlay = vec![
            255, 0, 0, 0,
            10, 20, 30, 255,
            200, 0, 0, 128,
        ];
        let mut out = Vec::new();
        blend_overlay_onto_video(&video, &overlay, &mut out);

        assert_eq!(&out[0..4], &[100, 150, 200, 255]);
        assert_eq!(&out[4..8], &[10, 20, 30, 255]);
        assert!((out[8] as i32 - 100).abs() <= 1);
        assert_eq!(out[9], 0);
        assert!((out[10] as i32 - 100).abs() <= 1);
        assert_eq!(out[11], 255);
    }

    #[test]
    fn detects_visible_pixels() {
        assert!(!has_visible_pixels(&[0, 0, 0, 0, 255, 255, 255, 0]));
        assert!(has_visible_pixels(&[0, 0, 0, 0, 10, 20, 30, 1]));
    }
}
