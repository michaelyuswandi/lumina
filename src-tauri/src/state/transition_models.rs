use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum MotionTransitionKind {
    Cut,
    #[default]
    Fade,
    Crossfade,
    Zoom,
    Push,
    Wipe,
    Door,
    BlurFade,
    Ripple,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum TransitionDirection {
    #[default]
    Left,
    Right,
    Up,
    Down,
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
}

fn default_tx_ms() -> u32 {
    360
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TransitionSpec {
    #[serde(default)]
    pub kind: MotionTransitionKind,
    #[serde(default = "default_tx_ms")]
    pub duration_ms: u32,
    #[serde(default)]
    pub direction: TransitionDirection,
}

impl Default for TransitionSpec {
    fn default() -> Self {
        Self {
            kind: MotionTransitionKind::Fade,
            duration_ms: default_tx_ms(),
            direction: TransitionDirection::Left,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TransitionFavorite {
    pub id: String,
    pub name: String,
    pub spec: TransitionSpec,
}

fn default_lyrics_tx() -> TransitionSpec {
    TransitionSpec { kind: MotionTransitionKind::Fade, duration_ms: 240, direction: TransitionDirection::Left }
}
fn default_scripture_tx() -> TransitionSpec {
    TransitionSpec { kind: MotionTransitionKind::Fade, duration_ms: 300, direction: TransitionDirection::Left }
}
fn default_presentations_tx() -> TransitionSpec {
    TransitionSpec { kind: MotionTransitionKind::Crossfade, duration_ms: 480, direction: TransitionDirection::Left }
}
fn default_media_tx() -> TransitionSpec {
    TransitionSpec { kind: MotionTransitionKind::Crossfade, duration_ms: 600, direction: TransitionDirection::Left }
}
fn default_live_input_tx() -> TransitionSpec {
    TransitionSpec { kind: MotionTransitionKind::Cut, duration_ms: 150, direction: TransitionDirection::Left }
}
fn default_song_change_tx() -> TransitionSpec {
    TransitionSpec { kind: MotionTransitionKind::Fade, duration_ms: 800, direction: TransitionDirection::Left }
}
fn default_song_change_gap_ms() -> u32 {
    180
}
fn default_background_tx() -> TransitionSpec {
    TransitionSpec { kind: MotionTransitionKind::Crossfade, duration_ms: 1000, direction: TransitionDirection::Left }
}

pub fn default_transition_favorites() -> Vec<TransitionFavorite> {
    vec![
        TransitionFavorite {
            id: "fav-quick-fade".into(),
            name: "Quick Lyrics Fade".into(),
            spec: TransitionSpec { kind: MotionTransitionKind::Fade, duration_ms: 240, direction: TransitionDirection::Left },
        },
        TransitionFavorite {
            id: "fav-worship-cross".into(),
            name: "Worship Crossfade".into(),
            spec: TransitionSpec { kind: MotionTransitionKind::Crossfade, duration_ms: 1200, direction: TransitionDirection::Left },
        },
        TransitionFavorite {
            id: "fav-announce-wipe".into(),
            name: "Announcement Wipe".into(),
            spec: TransitionSpec { kind: MotionTransitionKind::Wipe, duration_ms: 650, direction: TransitionDirection::Left },
        },
        TransitionFavorite {
            id: "fav-sermon-push".into(),
            name: "Sermon Push".into(),
            spec: TransitionSpec { kind: MotionTransitionKind::Push, duration_ms: 500, direction: TransitionDirection::Left },
        },
        TransitionFavorite {
            id: "fav-cinema-blur".into(),
            name: "Cinema Blur Fade".into(),
            spec: TransitionSpec { kind: MotionTransitionKind::BlurFade, duration_ms: 700, direction: TransitionDirection::Left },
        },
    ]
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TransitionConfig {
    #[serde(default = "default_lyrics_tx")]
    pub lyrics: TransitionSpec,
    #[serde(default = "default_scripture_tx")]
    pub scripture: TransitionSpec,
    #[serde(default = "default_presentations_tx")]
    pub presentations: TransitionSpec,
    #[serde(default = "default_media_tx")]
    pub media: TransitionSpec,
    #[serde(default = "default_live_input_tx")]
    pub live_input: TransitionSpec,
    #[serde(default = "default_song_change_tx")]
    pub song_change: TransitionSpec,
    #[serde(default = "default_song_change_gap_ms")]
    pub song_change_gap_ms: u32,
    #[serde(default = "default_background_tx")]
    pub background: TransitionSpec,
    #[serde(default = "default_transition_favorites")]
    pub favorites: Vec<TransitionFavorite>,
}

impl Default for TransitionConfig {
    fn default() -> Self {
        Self {
            lyrics: default_lyrics_tx(),
            scripture: default_scripture_tx(),
            presentations: default_presentations_tx(),
            media: default_media_tx(),
            live_input: default_live_input_tx(),
            song_change: default_song_change_tx(),
            song_change_gap_ms: default_song_change_gap_ms(),
            background: default_background_tx(),
            favorites: default_transition_favorites(),
        }
    }
}
