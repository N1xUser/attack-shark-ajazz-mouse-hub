//! Profile persistence (JSON in the OS config dir). The original app stored
//! binary `ms_1\pro.data` / `macro.data`; JSON keeps profiles portable.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use x6_protocol::Profile;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProfileEntry {
    pub id: String,
    pub profile: Profile,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StoreData {
    pub active: String,
    pub profiles: Vec<ProfileEntry>,
    /// Last profile successfully written to the device; used to send only
    /// the sections that changed.
    #[serde(default)]
    pub last_applied: Option<Profile>,
}

impl Default for StoreData {
    fn default() -> Self {
        Self {
            active: "p1".into(),
            profiles: vec![ProfileEntry { id: "p1".into(), profile: Profile::default() }],
            last_applied: None,
        }
    }
}

pub struct Store {
    path: PathBuf,
    pub data: StoreData,
}

impl Store {
    pub fn load(dir: PathBuf) -> Self {
        let path = dir.join("profiles.json");
        let data = std::fs::read_to_string(&path)
            .ok()
            .and_then(|s| serde_json::from_str::<StoreData>(&s).ok())
            .filter(|d| !d.profiles.is_empty())
            .unwrap_or_default();
        Self { path, data }
    }

    pub fn save(&self) -> Result<(), String> {
        if let Some(dir) = self.path.parent() {
            std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
        }
        // Write beside the destination so replacement stays on the same volume.
        let tmp = self.path.with_extension("json.tmp");
        let json = serde_json::to_string_pretty(&self.data).map_err(|e| e.to_string())?;
        std::fs::write(&tmp, json).map_err(|e| e.to_string())?;
        std::fs::rename(&tmp, &self.path).map_err(|e| e.to_string())
    }

    pub fn get(&self, id: &str) -> Option<&Profile> {
        self.data.profiles.iter().find(|e| e.id == id).map(|e| &e.profile)
    }

    pub fn next_id(&self) -> String {
        (1..)
            .map(|n| format!("p{n}"))
            .find(|id| self.get(id).is_none())
            .unwrap()
    }
}
