use serde::{Deserialize, Serialize};

use super::presentation_models::{ElementAnimKind, ElementKind, ElementMotion, SlideElement};
use super::theme_models::{BgFitMode, HorizontalAlign};
use super::transition_models::{MotionTransitionKind, TransitionDirection, TransitionSpec};

fn default_true() -> bool {
    true
}

fn default_prop_enter() -> TransitionSpec {
    TransitionSpec {
        kind: MotionTransitionKind::Fade,
        duration_ms: 320,
        direction: TransitionDirection::Left,
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PropRouting {
    #[serde(default = "default_true")]
    pub show_on_projector: bool,
    #[serde(default = "default_true")]
    pub show_on_stream: bool,
    #[serde(default)]
    pub show_on_stage: bool,
    #[serde(default)]
    pub screen_ids: Vec<String>,
}

impl Default for PropRouting {
    fn default() -> Self {
        Self {
            show_on_projector: true,
            show_on_stream: true,
            show_on_stage: false,
            screen_ids: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PropOverridePolicy {
    #[serde(default)]
    pub hide_on_clear_text: bool,
    #[serde(default = "default_true")]
    pub hide_on_logo: bool,
    #[serde(default = "default_true")]
    pub hide_on_blackout: bool,
}

impl Default for PropOverridePolicy {
    fn default() -> Self {
        Self {
            hide_on_clear_text: false,
            hide_on_logo: true,
            hide_on_blackout: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PropItem {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub category: String,
    #[serde(default)]
    pub elements: Vec<SlideElement>,
    #[serde(default = "default_prop_enter")]
    pub enter_transition: TransitionSpec,
    #[serde(default)]
    pub exit_transition: Option<TransitionSpec>,
    #[serde(default)]
    pub auto_clear_sec: Option<u32>,
    #[serde(default)]
    pub mutex_group: Option<String>,
    #[serde(default)]
    pub z_order: i32,
    #[serde(default)]
    pub routing: PropRouting,
    #[serde(default)]
    pub override_policy: PropOverridePolicy,
    #[serde(default)]
    pub hotkey: Option<String>,
    #[serde(default)]
    pub updated_at_ms: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ActivePropState {
    pub prop_id: String,
    pub activated_at_epoch_ms: u64,
    #[serde(default)]
    pub expires_at_epoch_ms: Option<u64>,
    pub activation_seq: u64,
}

pub fn default_props() -> Vec<PropItem> {
    vec![
        PropItem {
            id: "prop-logo-bug".into(),
            name: "Stream Logo Bug".into(),
            category: "Branding".into(),
            elements: vec![
                SlideElement {
                    id: "pel-logo-bg".into(),
                    kind: ElementKind::Shape,
                    x_pct: 80.0,
                    y_pct: 4.5,
                    w_pct: 16.0,
                    h_pct: 8.5,
                    shape_kind: "pill".into(),
                    fill_color: "rgba(15, 23, 42, 0.72)".into(),
                    stroke_color: Some("rgba(255, 255, 255, 0.22)".into()),
                    stroke_width_px: 1.5,
                    backdrop_blur_px: Some(8.0),
                    z_index: 1,
                    ..SlideElement::default()
                },
                SlideElement {
                    id: "pel-logo-txt".into(),
                    kind: ElementKind::Text,
                    x_pct: 80.0,
                    y_pct: 4.5,
                    w_pct: 16.0,
                    h_pct: 8.5,
                    text: "LIVE • GEREJA".into(),
                    font_size_px: 20,
                    font_weight: 700,
                    color: "#f8fafc".into(),
                    align: HorizontalAlign::Center,
                    padding_px: 6,
                    z_index: 2,
                    ..SlideElement::default()
                },
            ],
            enter_transition: default_prop_enter(),
            exit_transition: None,
            auto_clear_sec: None,
            mutex_group: Some("corner-bug".into()),
            z_order: 10,
            routing: PropRouting {
                show_on_projector: false,
                show_on_stream: true,
                show_on_stage: false,
                screen_ids: Vec::new(),
            },
            override_policy: PropOverridePolicy {
                hide_on_clear_text: false,
                hide_on_logo: true,
                hide_on_blackout: true,
            },
            hotkey: Some("Alt+1".into()),
            updated_at_ms: 0,
        },
        PropItem {
            id: "prop-countdown".into(),
            name: "Pre-Service Countdown".into(),
            category: "Countdown".into(),
            elements: vec![
                SlideElement {
                    id: "pel-cd-box".into(),
                    kind: ElementKind::Shape,
                    x_pct: 69.0,
                    y_pct: 77.0,
                    w_pct: 27.0,
                    h_pct: 17.0,
                    shape_kind: "rounded".into(),
                    border_radius_px: 14,
                    fill_color: "rgba(9, 13, 22, 0.84)".into(),
                    stroke_color: Some("rgba(255, 255, 255, 0.18)".into()),
                    stroke_width_px: 1.5,
                    backdrop_blur_px: Some(10.0),
                    z_index: 1,
                    ..SlideElement::default()
                },
                SlideElement {
                    id: "pel-cd-lbl".into(),
                    kind: ElementKind::Text,
                    x_pct: 70.0,
                    y_pct: 78.5,
                    w_pct: 25.0,
                    h_pct: 5.5,
                    text: "IBADAH SEGERA DIMULAI".into(),
                    font_size_px: 15,
                    font_weight: 700,
                    color: "#93c5fd".into(),
                    align: HorizontalAlign::Center,
                    padding_px: 2,
                    z_index: 2,
                    ..SlideElement::default()
                },
                SlideElement {
                    id: "pel-cd-timer".into(),
                    kind: ElementKind::Timer,
                    x_pct: 70.0,
                    y_pct: 83.5,
                    w_pct: 25.0,
                    h_pct: 9.5,
                    font_family: "geometric".into(),
                    font_size_px: 44,
                    font_weight: 800,
                    color: "#ffffff".into(),
                    timer_mode: Some("countdown".into()),
                    timer_duration_sec: Some(300),
                    timer_format: Some("mm:ss".into()),
                    timer_end_text: Some("00:00".into()),
                    z_index: 3,
                    ..SlideElement::default()
                },
            ],
            enter_transition: TransitionSpec {
                kind: MotionTransitionKind::Push,
                duration_ms: 420,
                direction: TransitionDirection::Up,
            },
            exit_transition: Some(TransitionSpec {
                kind: MotionTransitionKind::Fade,
                duration_ms: 350,
                direction: TransitionDirection::Down,
            }),
            auto_clear_sec: None,
            mutex_group: None,
            z_order: 20,
            routing: PropRouting::default(),
            override_policy: PropOverridePolicy {
                hide_on_clear_text: false,
                hide_on_logo: false,
                hide_on_blackout: true,
            },
            hotkey: Some("Alt+2".into()),
            updated_at_ms: 0,
        },
        PropItem {
            id: "prop-qr-offering".into(),
            name: "QR Offering / Info".into(),
            category: "Notice".into(),
            elements: vec![
                SlideElement {
                    id: "pel-qr-card".into(),
                    kind: ElementKind::QrCode,
                    x_pct: 4.0,
                    y_pct: 62.0,
                    w_pct: 17.0,
                    h_pct: 31.0,
                    bg_color: Some("#ffffff".into()),
                    fill_color: "#ffffff".into(),
                    border_radius_px: 14,
                    padding_px: 10,
                    fit: BgFitMode::Contain,
                    qr_value: Some("https://example.org/giving".into()),
                    qr_fg_color: Some("#0f172a".into()),
                    qr_bg_color: Some("#ffffff".into()),
                    qr_caption: Some("Scan Persembahan".into()),
                    motion: ElementMotion {
                        entrance: ElementAnimKind::ZoomIn,
                        duration_ms: 320,
                        ..ElementMotion::default()
                    },
                    z_index: 1,
                    ..SlideElement::default()
                },
            ],
            enter_transition: TransitionSpec {
                kind: MotionTransitionKind::Zoom,
                duration_ms: 340,
                direction: TransitionDirection::Left,
            },
            exit_transition: Some(TransitionSpec {
                kind: MotionTransitionKind::Fade,
                duration_ms: 280,
                direction: TransitionDirection::Left,
            }),
            auto_clear_sec: Some(30),
            mutex_group: Some("corner-info".into()),
            z_order: 30,
            routing: PropRouting::default(),
            override_policy: PropOverridePolicy::default(),
            hotkey: Some("Alt+3".into()),
            updated_at_ms: 0,
        },
    ]
}
