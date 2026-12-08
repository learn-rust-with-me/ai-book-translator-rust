//! A declarative, bounded layout for dashboard sections, not executable code.
use serde::{Deserialize, Serialize};
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Section {
    Progress,
    Mcp,
    Tunnel,
    Pdf,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Layout {
    pub sections: Vec<Section>,
}
impl Default for Layout {
    fn default() -> Self {
        Self {
            sections: vec![
                Section::Progress,
                Section::Mcp,
                Section::Tunnel,
                Section::Pdf,
            ],
        }
    }
}
impl Layout {
    pub fn parse(s: &str) -> Result<Self, String> {
        if s.len() > 8192 {
            return Err("Layout too large".into());
        }
        let l: Self = serde_json::from_str(s).map_err(|e| e.to_string())?;
        if l.sections.len() != 4
            || Self::default()
                .sections
                .iter()
                .any(|x| !l.sections.contains(x))
        {
            return Err("Each of the four sections must appear once".into());
        }
        Ok(l)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reject_duplicate() {
        assert!(Layout::parse(r#"{"sections":["progress","progress","mcp","pdf"]}"#).is_err());
    }
}
