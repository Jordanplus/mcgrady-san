use serde::Deserialize;

use super::{FormationId, LoadError, SchemaV1, parse};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum Gender {
    M,
    F,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AgeStage {
    Youth,
    Prime,
    Elder,
}

/// 五圍。
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Stats {
    pub lea: u32,
    pub war: u32,
    pub int: u32,
    pub pol: u32,
    pub cha: u32,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SkillUnlock {
    pub skill_id: String,
    pub unlock_exp: u32,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ArtProfile {
    pub age_stages: Vec<AgeStage>,
    pub visual_archetype: String,
    pub face_lock_required: bool,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Officer {
    pub id: String,
    pub name_zh: String,
    /// 史書沒有記載字的武將是 `null`。
    #[serde(deserialize_with = "Option::deserialize")]
    pub courtesy_zh: Option<String>,
    pub gender: Gender,
    pub birth_year: i32,
    pub death_year: i32,
    pub stats: Stats,
    pub home_city: String,
    pub formations: Vec<FormationId>,
    pub skill_tree: Vec<SkillUnlock>,
    pub valor: u32,
    pub is_immortal_sage: bool,
    pub art_profile: ArtProfile,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Officers {
    pub schema_version: SchemaV1,
    pub officers: Vec<Officer>,
}

impl Officers {
    pub fn from_json(json: &str) -> Result<Self, LoadError> {
        parse(json)
    }
}
