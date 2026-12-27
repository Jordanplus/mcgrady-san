use serde::Deserialize;

use super::{LoadError, SchemaV1, parse};

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FameBand {
    pub min_fame: u32,
    pub max_fame: u32,
    pub commands: u32,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GeneralRank {
    pub id: String,
    pub name_zh: String,
    pub max_troops: u32,
    pub required_valor: u32,
    pub unique_per_faction: bool,
    /// 只是考據註記，`P1-3c` 會從資料移除。
    #[serde(default)]
    pub verified_in_video: bool,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Ranks {
    pub schema_version: SchemaV1,
    pub fame_commands: Vec<FameBand>,
    pub general_ranks: Vec<GeneralRank>,
}

impl Ranks {
    pub fn from_json(json: &str) -> Result<Self, LoadError> {
        parse(json)
    }
}
