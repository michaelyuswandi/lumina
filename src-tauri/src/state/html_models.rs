use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HtmlNavState {
    pub seq: u64,
    pub action: String,
    #[serde(default)]
    pub slide_index: Option<usize>,
    #[serde(default)]
    pub x_pct: Option<f32>,
    #[serde(default)]
    pub y_pct: Option<f32>,
    #[serde(default)]
    pub key: Option<String>,
    #[serde(default)]
    pub url: Option<String>,
    #[serde(default)]
    pub total_slides: usize,
    #[serde(default)]
    pub current_slide: usize,
    #[serde(default)]
    pub active_media_id: Option<String>,
    #[serde(default)]
    pub browser_window: bool,
}
