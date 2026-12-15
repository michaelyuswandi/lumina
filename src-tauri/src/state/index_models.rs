use serde::{Deserialize, Serialize};

use super::models::ProjectionSnapshot;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum MediaCategoryTag {
    MotionBg,
    Karaoke,
    SermonClip,
    Countdown,
}

impl Default for MediaCategoryTag {
    fn default() -> Self {
        Self::MotionBg
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum MediaBrightness {
    Dark,
    Medium,
    Bright,
}

impl Default for MediaBrightness {
    fn default() -> Self {
        Self::Dark
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum WorshipMood {
    Worship,
    Praise,
    Solemn,
    Celebration,
}

impl Default for WorshipMood {
    fn default() -> Self {
        Self::Worship
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum WorshipTempo {
    Slow,
    Medium,
    Fast,
}

impl Default for WorshipTempo {
    fn default() -> Self {
        Self::Medium
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MediaIndexTag {
    #[serde(default)]
    pub category: MediaCategoryTag,
    #[serde(default)]
    pub mood: WorshipMood,
    #[serde(default)]
    pub tempo: WorshipTempo,
    #[serde(default)]
    pub themes: Vec<String>,
    #[serde(default)]
    pub palette: String,
    #[serde(default)]
    pub brightness: MediaBrightness,
    #[serde(default)]
    pub indexed_at_ms: u64,
    #[serde(default)]
    pub source: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SongIndexTag {
    #[serde(default)]
    pub mood: WorshipMood,
    #[serde(default)]
    pub tempo: WorshipTempo,
    #[serde(default)]
    pub themes: Vec<String>,
    #[serde(default)]
    pub palette: String,
    #[serde(default)]
    pub seasonal: Option<String>,
    #[serde(default)]
    pub indexed_at_ms: u64,
    #[serde(default)]
    pub source: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AutoMatchReport {
    pub matched_videos: usize,
    pub matched_shaders: usize,
    pub skipped: usize,
    pub snapshot: ProjectionSnapshot,
}
