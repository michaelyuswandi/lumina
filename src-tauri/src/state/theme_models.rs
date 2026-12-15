use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum TextAlignMode {
    Center,
    Lower,
    Top,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum HorizontalAlign {
    Left,
    Center,
    Right,
}

impl Default for HorizontalAlign {
    fn default() -> Self {
        Self::Center
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum BgFitMode {
    Cover,
    Contain,
}

impl Default for BgFitMode {
    fn default() -> Self {
        Self::Cover
    }
}

fn default_font_family() -> String {
    "system".into()
}
fn default_transition_ms() -> u32 {
    240
}
fn default_safe_margin_pct() -> u32 {
    6
}
fn default_bg_rate() -> f32 {
    1.0
}
fn default_text_color() -> String {
    "#ffffff".into()
}
fn default_outline_color() -> String {
    "#000000".into()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SlideTheme {
    pub font_size_px: u32,
    pub scrim_opacity: f32,
    pub shadow_strength: f32,
    pub text_align: TextAlignMode,
    #[serde(default = "default_font_family")]
    pub font_family: String,
    #[serde(default = "default_transition_ms")]
    pub transition_ms: u32,
    #[serde(default = "default_safe_margin_pct")]
    pub safe_margin_pct: u32,
    #[serde(default)]
    pub bg_fit: BgFitMode,
    #[serde(default)]
    pub bg_blur_px: u32,
    #[serde(default = "default_bg_rate")]
    pub bg_playback_rate: f32,
}

impl Default for SlideTheme {
    fn default() -> Self {
        Self {
            font_size_px: 56,
            scrim_opacity: 0.42,
            shadow_strength: 0.85,
            text_align: TextAlignMode::Center,
            font_family: default_font_family(),
            transition_ms: default_transition_ms(),
            safe_margin_pct: default_safe_margin_pct(),
            bg_fit: BgFitMode::Cover,
            bg_blur_px: 0,
            bg_playback_rate: default_bg_rate(),
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum TextRenderMode {
    #[default]
    Flat,
    Kinetic,
    Stage3d,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum SlideTransitionType {
    #[default]
    Fade,
    BlurRise,
    CinemaTracking,
    StaggerLines,
    ZoomDepth,
    SlideUp,
    SweepWipe,
    Cut,
    AutoSection,
    LetterCascade,
    KineticSplit,
    ChorusEcho,
    AccentFrame,
    WordRise,
    WordBlur,
    SoftTypewriter,
    HorizonSplit,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum TextExitStyle {
    #[default]
    SoftFade,
    BlurOut,
    DriftUp,
    DriftDown,
    ZoomOut,
    Cut,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum TextIdleMotion {
    #[default]
    None,
    Breathe,
    Float,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum TextFinishStyle {
    #[default]
    Solid,
    Glow,
    Depth3d,
    ReflectiveGlass,
    Gradient,
}

fn default_glow_strength() -> f32 { 0.35 }
fn default_depth_3d_px() -> f32 { 8.0 }
fn default_perspective_tilt() -> f32 { 0.25 }
fn default_particle_amount() -> f32 { 0.45 }
fn default_tpl_transition_ms() -> u32 { 380 }
fn default_tpl_exit_ms() -> u32 { 320 }
fn default_line_stagger_ms() -> u32 { 45 }
fn default_true_flag() -> bool { true }
fn default_blend_mode() -> String { "normal".into() }

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PresentationTemplate {
    pub id: String,
    pub name: String,
    pub font_family: String,
    pub font_size_px: u32,
    pub font_weight: u32,
    #[serde(default = "default_text_color")]
    pub text_color: String,
    pub uppercase: bool,
    pub line_height: f32,
    #[serde(default)]
    pub horizontal_align: HorizontalAlign,
    pub text_align: TextAlignMode,
    pub outline_px: f32,
    #[serde(default = "default_outline_color")]
    pub outline_color: String,
    pub shadow_strength: f32,
    pub scrim_opacity: f32,
    pub safe_margin_pct: u32,
    pub lower_third_bg: bool,
    pub background_media_id: Option<String>,
    pub background_preset: String,
    #[serde(default)]
    pub render_mode: TextRenderMode,
    #[serde(default)]
    pub transition_type: SlideTransitionType,
    #[serde(default)]
    pub text_finish: TextFinishStyle,
    #[serde(default = "default_glow_strength")]
    pub glow_strength: f32,
    #[serde(default = "default_depth_3d_px")]
    pub depth_3d_px: f32,
    #[serde(default = "default_perspective_tilt")]
    pub perspective_tilt: f32,
    #[serde(default = "default_particle_amount")]
    pub particle_amount: f32,
    #[serde(default = "default_true_flag")]
    pub video_reactive: bool,
    #[serde(default = "default_blend_mode")]
    pub blend_mode: String,
    #[serde(default = "default_tpl_transition_ms")]
    pub transition_ms: u32,
    #[serde(default = "default_line_stagger_ms")]
    pub line_stagger_ms: u32,
    #[serde(default)]
    pub exit_style: TextExitStyle,
    #[serde(default = "default_tpl_exit_ms")]
    pub exit_ms: u32,
    #[serde(default)]
    pub idle_motion: TextIdleMotion,
    #[serde(default)]
    pub bg_blur_px: Option<u32>,
    #[serde(default)]
    pub bg_playback_rate: Option<f32>,
    #[serde(default)]
    pub bg_transition_ms: Option<u32>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SongStyleOverride {
    pub font_family: Option<String>,
    pub font_size_px: Option<u32>,
    #[serde(default)]
    pub font_weight: Option<u32>,
    pub text_color: Option<String>,
    pub uppercase: Option<bool>,
    pub line_height: Option<f32>,
    pub horizontal_align: Option<HorizontalAlign>,
    pub text_align: Option<TextAlignMode>,
    pub outline_px: Option<f32>,
    #[serde(default)]
    pub outline_color: Option<String>,
    #[serde(default)]
    pub shadow_strength: Option<f32>,
    pub scrim_opacity: Option<f32>,
    #[serde(default)]
    pub lower_third_bg: Option<bool>,
    #[serde(default)]
    pub render_mode: Option<TextRenderMode>,
    #[serde(default)]
    pub transition_type: Option<SlideTransitionType>,
    #[serde(default)]
    pub transition_ms: Option<u32>,
    #[serde(default)]
    pub text_finish: Option<TextFinishStyle>,
    #[serde(default)]
    pub glow_strength: Option<f32>,
    #[serde(default)]
    pub depth_3d_px: Option<f32>,
    #[serde(default)]
    pub perspective_tilt: Option<f32>,
    #[serde(default)]
    pub blend_mode: Option<String>,
    #[serde(default)]
    pub line_stagger_ms: Option<u32>,
    #[serde(default)]
    pub exit_style: Option<TextExitStyle>,
    #[serde(default)]
    pub exit_ms: Option<u32>,
    #[serde(default)]
    pub idle_motion: Option<TextIdleMotion>,
    #[serde(default)]
    pub bg_blur_px: Option<u32>,
    #[serde(default)]
    pub bg_playback_rate: Option<f32>,
    #[serde(default)]
    pub bg_transition_ms: Option<u32>,
}
