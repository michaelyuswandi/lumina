use serde::{Deserialize, Serialize};

use super::layout_models::ScreenLayout;
use super::models::OutputPlacement;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ScreenRole {
    Main,
    Singer,
    Backstage,
    Obs,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ScreenTransport {
    Display,
    Web,
    Ndi,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ObsBgMode {
    Transparent,
    ChromaGreen,
    ChromaBlue,
    SolidBlack,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ScreenContentMode {
    Full,
    LyricsBg,
    MediaOnly,
    BgOnly,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SliceRegion {
    pub x_pct: f32,
    pub y_pct: f32,
    pub w_pct: f32,
    pub h_pct: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OutputScreen {
    pub id: String,
    pub name: String,
    pub role: ScreenRole,
    pub transport: ScreenTransport,
    pub enabled: bool,
    #[serde(default)]
    pub display_id: Option<String>,
    pub placement: OutputPlacement,
    #[serde(default = "default_true_flag")]
    pub follow_overrides: bool,
    #[serde(default = "default_obs_bg")]
    pub obs_bg_mode: ObsBgMode,
    #[serde(default = "default_true_flag")]
    pub obs_lower_third: bool,
    #[serde(default = "default_true_flag")]
    pub obs_show_media: bool,
    #[serde(default = "default_font_scale")]
    pub font_scale_pct: u16,
    #[serde(default)]
    pub layout: Option<ScreenLayout>,
    #[serde(default)]
    pub ndi_stream_name: Option<String>,
    #[serde(default = "default_ndi_fps")]
    pub ndi_fps: u8,
    #[serde(default)]
    pub canvas_width: Option<u16>,
    #[serde(default)]
    pub canvas_height: Option<u16>,
    #[serde(default)]
    pub slice_region: Option<SliceRegion>,
    #[serde(default)]
    pub pack_mode: Option<String>,
    #[serde(default)]
    pub content_mode: Option<ScreenContentMode>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WebServerStatus {
    pub running: bool,
    pub port: u16,
    pub lan_ips: Vec<String>,
    pub active_clients: usize,
    pub error: Option<String>,
}

impl Default for WebServerStatus {
    fn default() -> Self {
        Self {
            running: false,
            port: 4242,
            lan_ips: vec![],
            active_clients: 0,
            error: None,
        }
    }
}

fn default_true_flag() -> bool {
    true
}

fn default_obs_bg() -> ObsBgMode {
    ObsBgMode::Transparent
}

fn default_font_scale() -> u16 {
    100
}

fn default_ndi_fps() -> u8 {
    30
}

pub fn default_screens(main_placement: OutputPlacement, stage_placement: OutputPlacement) -> Vec<OutputScreen> {
    vec![
        OutputScreen {
            id: "main".into(),
            name: "Main Audience".into(),
            role: ScreenRole::Main,
            transport: ScreenTransport::Display,
            enabled: false,
            display_id: None,
            placement: main_placement,
            follow_overrides: true,
            obs_bg_mode: ObsBgMode::Transparent,
            obs_lower_third: true,
            obs_show_media: true,
            font_scale_pct: 100,
            layout: None,
            ndi_stream_name: None,
            ndi_fps: 30,
            canvas_width: None,
            canvas_height: None,
            slice_region: None,
            pack_mode: None,
            content_mode: None,
        },
        OutputScreen {
            id: "singer".into(),
            name: "Singer Stage".into(),
            role: ScreenRole::Singer,
            transport: ScreenTransport::Display,
            enabled: false,
            display_id: None,
            placement: stage_placement,
            follow_overrides: false,
            obs_bg_mode: ObsBgMode::SolidBlack,
            obs_lower_third: false,
            obs_show_media: false,
            font_scale_pct: 100,
            layout: None,
            ndi_stream_name: None,
            ndi_fps: 30,
            canvas_width: None,
            canvas_height: None,
            slice_region: None,
            pack_mode: None,
            content_mode: None,
        },
        OutputScreen {
            id: "backstage".into(),
            name: "Backstage TV".into(),
            role: ScreenRole::Backstage,
            transport: ScreenTransport::Web,
            enabled: false,
            display_id: None,
            placement: OutputPlacement::Windowed,
            follow_overrides: false,
            obs_bg_mode: ObsBgMode::SolidBlack,
            obs_lower_third: false,
            obs_show_media: false,
            font_scale_pct: 100,
            layout: None,
            ndi_stream_name: None,
            ndi_fps: 30,
            canvas_width: None,
            canvas_height: None,
            slice_region: None,
            pack_mode: None,
            content_mode: None,
        },
        OutputScreen {
            id: "obs".into(),
            name: "OBS Stream".into(),
            role: ScreenRole::Obs,
            transport: ScreenTransport::Web,
            enabled: false,
            display_id: None,
            placement: OutputPlacement::Windowed,
            follow_overrides: true,
            obs_bg_mode: ObsBgMode::Transparent,
            obs_lower_third: true,
            obs_show_media: true,
            font_scale_pct: 100,
            layout: None,
            ndi_stream_name: None,
            ndi_fps: 30,
            canvas_width: None,
            canvas_height: None,
            slice_region: None,
            pack_mode: None,
            content_mode: None,
        },
    ]
}
