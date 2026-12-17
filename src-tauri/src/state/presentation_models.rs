use serde::{Deserialize, Serialize};

use super::theme_models::{BgFitMode, HorizontalAlign};
pub use super::presentation_deck_models::{DeckMeta, PresentationItem, Slide, SlideVideoSettings};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ElementKind {
    #[default]
    Text,
    Shape,
    Image,
    Video,
    QrCode,
    Timer,
    LiveInput,
    ProgramPreview,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ElementAnimKind {
    #[default]
    None,
    FadeIn,
    RiseUp,
    SlideLeft,
    SlideRight,
    ZoomIn,
    BlurReveal,
    TypeReveal,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ElementEmphasisKind {
    #[default]
    None,
    Pulse,
    Float,
    SubtleZoom,
    Shimmer,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum BuildTrigger {
    #[default]
    OnClick,
    WithPrevious,
    AfterPrevious,
}

fn default_anim_ms() -> u32 { 380 }
fn default_one() -> f32 { 1.0 }
fn default_font() -> String { "system".into() }
fn default_font_px() -> u32 { 44 }
fn default_font_weight() -> u32 { 600 }
fn default_color() -> String { "#ffffff".into() }
fn default_shape_kind() -> String { "rounded".into() }
fn default_fill_color() -> String { "rgba(15, 23, 42, 0.72)".into() }

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ElementMotion {
    #[serde(default)]
    pub entrance: ElementAnimKind,
    #[serde(default)]
    pub emphasis: ElementEmphasisKind,
    #[serde(default)]
    pub exit: ElementAnimKind,
    #[serde(default = "default_anim_ms")]
    pub duration_ms: u32,
    #[serde(default)]
    pub delay_ms: u32,
    #[serde(default)]
    pub reveal_step: u32,
    #[serde(default)]
    pub trigger: BuildTrigger,
    #[serde(default)]
    pub build_order: u32,
}

impl Default for ElementMotion {
    fn default() -> Self {
        Self {
            entrance: ElementAnimKind::None,
            emphasis: ElementEmphasisKind::None,
            exit: ElementAnimKind::None,
            duration_ms: default_anim_ms(),
            delay_ms: 0,
            reveal_step: 0,
            trigger: BuildTrigger::OnClick,
            build_order: 0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SlideElement {
    pub id: String,
    #[serde(default)]
    pub kind: ElementKind,
    pub x_pct: f32,
    pub y_pct: f32,
    pub w_pct: f32,
    pub h_pct: f32,
    #[serde(default)]
    pub rotation_deg: f32,
    #[serde(default = "default_one")]
    pub opacity: f32,
    #[serde(default)]
    pub z_index: i32,
    #[serde(default)]
    pub text: String,
    #[serde(default = "default_font")]
    pub font_family: String,
    #[serde(default = "default_font_px")]
    pub font_size_px: u32,
    #[serde(default = "default_font_weight")]
    pub font_weight: u32,
    #[serde(default = "default_color")]
    pub color: String,
    #[serde(default)]
    pub align: HorizontalAlign,
    #[serde(default)]
    pub bg_color: Option<String>,
    #[serde(default)]
    pub border_radius_px: u32,
    #[serde(default)]
    pub padding_px: u32,
    #[serde(default)]
    pub list_style: Option<String>,
    #[serde(default)]
    pub scroll_dir: Option<String>,
    #[serde(default = "default_shape_kind")]
    pub shape_kind: String,
    #[serde(default = "default_fill_color")]
    pub fill_color: String,
    #[serde(default)]
    pub stroke_color: Option<String>,
    #[serde(default)]
    pub stroke_width_px: f32,
    #[serde(default)]
    pub media_id: Option<String>,
    #[serde(default)]
    pub fit: BgFitMode,
    #[serde(default)]
    pub motion: ElementMotion,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub locked: bool,
    #[serde(default)]
    pub hidden: bool,
    #[serde(default)]
    pub vertical_align: Option<String>,
    #[serde(default)]
    pub line_height: Option<f32>,
    #[serde(default)]
    pub letter_spacing_em: Option<f32>,
    #[serde(default)]
    pub italic: bool,
    #[serde(default)]
    pub underline: bool,
    #[serde(default)]
    pub text_transform: Option<String>,
    #[serde(default)]
    pub text_shadow_enabled: Option<bool>,
    #[serde(default)]
    pub text_shadow_blur: Option<f32>,
    #[serde(default)]
    pub text_shadow_color: Option<String>,
    #[serde(default)]
    pub text_outline_px: Option<f32>,
    #[serde(default)]
    pub text_outline_color: Option<String>,
    #[serde(default)]
    pub backdrop_blur_px: Option<f32>,
    #[serde(default)]
    pub box_shadow: Option<String>,
    #[serde(default)]
    pub fill_gradient: Option<String>,
    #[serde(default)]
    pub img_brightness: Option<f32>,
    #[serde(default)]
    pub img_contrast: Option<f32>,
    #[serde(default)]
    pub img_saturate: Option<f32>,
    #[serde(default)]
    pub img_blur_px: Option<f32>,
    #[serde(default)]
    pub qr_value: Option<String>,
    #[serde(default)]
    pub qr_fg_color: Option<String>,
    #[serde(default)]
    pub qr_bg_color: Option<String>,
    #[serde(default)]
    pub qr_caption: Option<String>,
    #[serde(default)]
    pub timer_mode: Option<String>,
    #[serde(default)]
    pub timer_duration_sec: Option<u32>,
    #[serde(default)]
    pub timer_target_hhmm: Option<String>,
    #[serde(default)]
    pub timer_format: Option<String>,
    #[serde(default)]
    pub timer_end_text: Option<String>,
    #[serde(default)]
    pub video_loop: Option<bool>,
    #[serde(default)]
    pub video_muted: Option<bool>,
    #[serde(default)]
    pub video_playback_rate: Option<f32>,
    #[serde(default)]
    pub live_input_media_id: Option<String>,
    #[serde(default)]
    pub live_input_mirror: Option<bool>,
    #[serde(default)] pub crop_inset_pct: Option<[f32; 4]>,
    #[serde(default)] pub program_source_mode: Option<String>,
    #[serde(default)] pub stroke_dash: Option<String>,
    #[serde(default)] pub flip_x: bool,
    #[serde(default)] pub flip_y: bool,
    #[serde(default)] pub group_id: Option<String>,
}

impl Default for SlideElement {
    fn default() -> Self {
        Self {
            id: "el-1".into(),
            kind: ElementKind::Text,
            x_pct: 10.0,
            y_pct: 15.0,
            w_pct: 80.0,
            h_pct: 22.0,
            rotation_deg: 0.0,
            opacity: 1.0,
            z_index: 1,
            text: String::new(),
            font_family: default_font(),
            font_size_px: default_font_px(),
            font_weight: default_font_weight(),
            color: default_color(),
            align: HorizontalAlign::Center,
            bg_color: None,
            border_radius_px: 10,
            padding_px: 12,
            list_style: None,
            scroll_dir: None,
            shape_kind: default_shape_kind(),
            fill_color: default_fill_color(),
            stroke_color: None,
            stroke_width_px: 0.0,
            media_id: None,
            fit: BgFitMode::Contain,
            motion: ElementMotion::default(),
            name: None,
            locked: false,
            hidden: false,
            vertical_align: None,
            line_height: None,
            letter_spacing_em: None,
            italic: false,
            underline: false,
            text_transform: None,
            text_shadow_enabled: None,
            text_shadow_blur: None,
            text_shadow_color: None,
            text_outline_px: None,
            text_outline_color: None,
            backdrop_blur_px: None,
            box_shadow: None,
            fill_gradient: None,
            img_brightness: None,
            img_contrast: None,
            img_saturate: None,
            img_blur_px: None,
            qr_value: None,
            qr_fg_color: None,
            qr_bg_color: None,
            qr_caption: None,
            timer_mode: None,
            timer_duration_sec: None,
            timer_target_hhmm: None,
            timer_format: None,
            timer_end_text: None,
            video_loop: None,
            video_muted: None,
            video_playback_rate: None,
            live_input_media_id: None,
            live_input_mirror: None,
            crop_inset_pct: None, program_source_mode: None,
            stroke_dash: None, flip_x: false, flip_y: false, group_id: None,
        }
    }
}
