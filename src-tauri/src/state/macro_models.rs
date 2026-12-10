use serde::{Deserialize, Serialize};

use crate::luxora::models::LuxoraCue;

use super::models::OverrideMode;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum MacroStep {
    SetOverride { mode: OverrideMode },
    Audio { action: String, media_id: Option<String> },
    SetTemplate { template_id: String },
    StageTimer { action: String, duration_sec: Option<u32> },
    StageAlert { active: bool, text: Option<String> },
    PreviewSection { section_title: String, auto_live: bool },
    SetProp { prop_id: String, active: bool },
    ClearAllProps { #[serde(default)] group_filter: Option<String> },
    LuxoraCue { cue: LuxoraCue },
    Video { action: String },
    GoLiveItem { item_id: String },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ActionMacro {
    pub id: String,
    pub name: String,
    pub color: String,
    #[serde(default)]
    pub icon: String,
    #[serde(default)]
    pub steps: Vec<MacroStep>,
}

pub fn default_action_macros() -> Vec<ActionMacro> {
    vec![
        ActionMacro {
            id: "mac-preservice".into(),
            name: "Pre-Service".into(),
            color: "#d97706".into(),
            icon: "⏳".into(),
            steps: vec![
                MacroStep::SetOverride { mode: OverrideMode::Logo },
                MacroStep::StageTimer { action: "start".into(), duration_sec: Some(600) },
                MacroStep::Audio { action: "play".into(), media_id: None },
            ],
        },
        ActionMacro {
            id: "mac-worship".into(),
            name: "Worship".into(),
            color: "#2563eb".into(),
            icon: "🎵".into(),
            steps: vec![
                MacroStep::Audio { action: "fadeOut".into(), media_id: None },
                MacroStep::StageTimer { action: "reset".into(), duration_sec: Some(0) },
                MacroStep::StageAlert { active: false, text: None },
                MacroStep::SetOverride { mode: OverrideMode::Live },
            ],
        },
        ActionMacro {
            id: "mac-sermon".into(),
            name: "Sermon".into(),
            color: "#16a34a".into(),
            icon: "📖".into(),
            steps: vec![
                MacroStep::SetOverride { mode: OverrideMode::ClearText },
                MacroStep::StageTimer { action: "start".into(), duration_sec: Some(2700) },
                MacroStep::StageAlert { active: false, text: None },
            ],
        },
        ActionMacro {
            id: "mac-closing".into(),
            name: "Closing".into(),
            color: "#dc2626".into(),
            icon: "✨".into(),
            steps: vec![
                MacroStep::SetOverride { mode: OverrideMode::Logo },
                MacroStep::Audio { action: "play".into(), media_id: None },
                MacroStep::StageAlert { active: false, text: None },
            ],
        },
    ]
}
