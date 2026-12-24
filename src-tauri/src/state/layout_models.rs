use serde::{Deserialize, Serialize};

use super::theme_models::{HorizontalAlign, TextAlignMode};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum WidgetKind {
    CurrentSlide,
    NextSlide,
    Clock,
    Timer,
    Alert,
    Schedule,
    Status,
    Notes,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StageWidget {
    pub id: String,
    pub kind: WidgetKind,
    pub label: String,
    #[serde(default = "def_true")]
    pub visible: bool,
    pub x_pct: f32,
    pub y_pct: f32,
    pub w_pct: f32,
    pub h_pct: f32,
    #[serde(default = "def_font")]
    pub font_size_px: u16,
    #[serde(default = "def_weight")]
    pub font_weight: u16,
    #[serde(default = "def_text")]
    pub text_color: String,
    #[serde(default = "def_accent")]
    pub accent_color: String,
    #[serde(default = "def_bg")]
    pub bg_color: String,
    #[serde(default = "def_bg_op")]
    pub bg_opacity: f32,
    #[serde(default = "def_border")]
    pub border_color: String,
    #[serde(default = "def_bw")]
    pub border_width_px: u8,
    #[serde(default = "def_radius")]
    pub border_radius_px: u16,
    #[serde(default = "def_pad")]
    pub padding_px: u16,
    #[serde(default)]
    pub align_h: HorizontalAlign,
    #[serde(default = "def_align_v")]
    pub align_v: TextAlignMode,
    #[serde(default = "def_true")]
    pub show_section_tag: bool,
    #[serde(default)]
    pub max_lines: u16,
    #[serde(default = "def_true")]
    pub use_24h: bool,
    #[serde(default = "def_true")]
    pub show_seconds: bool,
    #[serde(default)]
    pub show_date: bool,
    #[serde(default = "def_warn_sec")]
    pub timer_warn_sec: u16,
    #[serde(default = "def_warn_clr")]
    pub warn_color: String,
    #[serde(default = "def_exp_clr")]
    pub expired_color: String,
    #[serde(default = "def_max_items")]
    pub max_items: u8,
    #[serde(default)]
    pub hide_on_blackout: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScreenLayout {
    #[serde(default = "def_preset")]
    pub preset_id: String,
    #[serde(default = "def_stage_bg")]
    pub bg_color: String,
    #[serde(default)]
    pub safe_top_pct: f32,
    #[serde(default)]
    pub safe_right_pct: f32,
    #[serde(default)]
    pub safe_bottom_pct: f32,
    #[serde(default)]
    pub safe_left_pct: f32,
    #[serde(default = "def_lt_op")]
    pub lower_third_bg_opacity: f32,
    #[serde(default = "def_lt_rad")]
    pub lower_third_radius_px: u16,
    #[serde(default = "def_obs_shadow")]
    pub obs_shadow_px: u16,
    #[serde(default = "def_true")]
    pub lower_third_auto_fit: bool,
    #[serde(default = "def_lt_max_h")]
    pub lower_third_max_height_pct: f32,
    #[serde(default)]
    pub lower_third_compact_lines: bool,
    #[serde(default = "def_true")]
    pub lower_third_clean_subtitle: bool,
    #[serde(default = "def_lt_outline")]
    pub lower_third_outline_px: f32,
    #[serde(default)]
    pub widgets: Vec<StageWidget>,
}

fn def_true() -> bool { true }
fn def_font() -> u16 { 36 }
fn def_weight() -> u16 { 600 }
fn def_text() -> String { "#f8fafc".into() }
fn def_accent() -> String { "#93c5fd".into() }
fn def_bg() -> String { "#0e1015".into() }
fn def_bg_op() -> f32 { 0.92 }
fn def_border() -> String { "#232732".into() }
fn def_bw() -> u8 { 1 }
fn def_radius() -> u16 { 8 }
fn def_pad() -> u16 { 14 }
fn def_align_v() -> TextAlignMode { TextAlignMode::Top }
fn def_warn_sec() -> u16 { 120 }
fn def_warn_clr() -> String { "#fbbf24".into() }
fn def_exp_clr() -> String { "#f87171".into() }
fn def_max_items() -> u8 { 5 }
fn def_preset() -> String { "custom".into() }
fn def_stage_bg() -> String { "#07080b".into() }
fn def_lt_op() -> f32 { 0.0 }
fn def_lt_rad() -> u16 { 10 }
fn def_obs_shadow() -> u16 { 3 }
fn def_lt_max_h() -> f32 { 24.0 }
fn def_lt_outline() -> f32 { 4.0 }

pub fn sanitize_layout(mut l: ScreenLayout) -> ScreenLayout {
    l.safe_top_pct = l.safe_top_pct.clamp(0.0, 15.0);
    l.safe_right_pct = l.safe_right_pct.clamp(0.0, 15.0);
    l.safe_bottom_pct = l.safe_bottom_pct.clamp(0.0, 15.0);
    l.safe_left_pct = l.safe_left_pct.clamp(0.0, 15.0);
    l.lower_third_bg_opacity = l.lower_third_bg_opacity.clamp(0.0, 1.0);
    l.lower_third_radius_px = l.lower_third_radius_px.min(28);
    l.obs_shadow_px = l.obs_shadow_px.min(20);
    l.lower_third_max_height_pct = l.lower_third_max_height_pct.clamp(14.0, 45.0);
    l.lower_third_outline_px = l.lower_third_outline_px.clamp(0.0, 10.0);
    l.widgets.truncate(16);
    for w in &mut l.widgets {
        w.w_pct = w.w_pct.clamp(8.0, 100.0);
        w.h_pct = w.h_pct.clamp(4.0, 100.0);
        w.x_pct = w.x_pct.clamp(0.0, (100.0 - w.w_pct).max(0.0));
        w.y_pct = w.y_pct.clamp(0.0, (100.0 - w.h_pct).max(0.0));
        w.font_size_px = w.font_size_px.clamp(10, 180);
        w.font_weight = w.font_weight.clamp(300, 900);
        w.bg_opacity = w.bg_opacity.clamp(0.0, 1.0);
        w.border_width_px = w.border_width_px.min(6);
        w.border_radius_px = w.border_radius_px.min(32);
        w.padding_px = w.padding_px.min(36);
        w.max_items = w.max_items.clamp(1, 12);
    }
    l
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sanitize_layout_clamps_margins_sizes_and_widgets() {
        let json = r##"{
            "presetId": "preacher",
            "bgColor": "#000000",
            "safeTopPct": 42.0,
            "safeLeftPct": -4.0,
            "lowerThirdBgOpacity": 1.8,
            "lowerThirdRadiusPx": 99,
            "obsShadowPx": 50,
            "widgets": [{
                "id": "tmr",
                "kind": "timer",
                "label": "Sermon Timer",
                "xPct": 95.0,
                "yPct": 98.0,
                "wPct": 30.0,
                "hPct": 2.0,
                "fontSizePx": 300,
                "fontWeight": 1200,
                "bgOpacity": -0.5,
                "maxItems": 99
            }]
        }"##;
        let parsed: ScreenLayout = serde_json::from_str(json).unwrap();
        let clean = sanitize_layout(parsed);
        assert_eq!(clean.safe_top_pct, 15.0);
        assert_eq!(clean.safe_left_pct, 0.0);
        assert_eq!(clean.lower_third_bg_opacity, 1.0);
        assert_eq!(clean.lower_third_radius_px, 28);
        assert_eq!(clean.obs_shadow_px, 20);
        let w = &clean.widgets[0];
        assert_eq!(w.w_pct, 30.0);
        assert_eq!(w.h_pct, 4.0);
        assert_eq!(w.x_pct, 70.0);
        assert_eq!(w.y_pct, 96.0);
        assert_eq!(w.font_size_px, 180);
        assert_eq!(w.font_weight, 900);
        assert_eq!(w.bg_opacity, 0.0);
        assert_eq!(w.max_items, 12);
    }
}
