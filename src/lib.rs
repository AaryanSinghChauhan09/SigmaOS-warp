#![forbid(unsafe_code)]

use std::collections::BTreeMap;
use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum WarpError {
    #[error("profile name cannot be empty")]
    EmptyProfileName,
    #[error("duplicate profile '{0}'")]
    DuplicateProfile(String),
    #[error("profile '{0}' not found")]
    ProfileNotFound(String),
    #[error("invalid font size {0}: must be between 8 and 72")]
    InvalidFontSize(u8),
}

/// Warp terminal color scheme.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WarpColorScheme {
    pub background: String,
    pub foreground: String,
    pub cursor: String,
    pub selection: String,
}

impl Default for WarpColorScheme {
    fn default() -> Self {
        Self {
            background: "#1a1b26".to_string(),
            foreground: "#c0caf5".to_string(),
            cursor: "#c0caf5".to_string(),
            selection: "#283457".to_string(),
        }
    }
}

/// A Warp terminal profile.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WarpProfile {
    pub name: String,
    pub font_family: String,
    pub font_size: u8,
    pub theme: String,
    pub color_scheme: WarpColorScheme,
    pub env_vars: BTreeMap<String, String>,
    pub working_directory: Option<String>,
}

impl WarpProfile {
    pub fn new(name: impl Into<String>) -> Result<Self, WarpError> {
        let name = name.into();
        if name.trim().is_empty() {
            return Err(WarpError::EmptyProfileName);
        }
        Ok(Self {
            name,
            font_family: "JetBrainsMono Nerd Font".to_string(),
            font_size: 14,
            theme: "dark".to_string(),
            color_scheme: WarpColorScheme::default(),
            env_vars: BTreeMap::new(),
            working_directory: None,
        })
    }

    pub fn set_font_size(&mut self, size: u8) -> Result<(), WarpError> {
        if size < 8 || size > 72 {
            return Err(WarpError::InvalidFontSize(size));
        }
        self.font_size = size;
        Ok(())
    }
}

/// Manager for Warp terminal profiles.
#[derive(Debug, Default, Clone, Serialize, Deserialize)]
pub struct WarpProfileManager {
    profiles: BTreeMap<String, WarpProfile>,
}

impl WarpProfileManager {
    pub fn new() -> Self { Self::default() }

    pub fn add_profile(&mut self, profile: WarpProfile) -> Result<(), WarpError> {
        if self.profiles.contains_key(&profile.name) {
            return Err(WarpError::DuplicateProfile(profile.name));
        }
        self.profiles.insert(profile.name.clone(), profile);
        Ok(())
    }

    pub fn get_profile(&self, name: &str) -> Result<&WarpProfile, WarpError> {
        self.profiles.get(name).ok_or_else(|| WarpError::ProfileNotFound(name.to_string()))
    }

    pub fn profile_names(&self) -> Vec<&str> {
        self.profiles.keys().map(String::as_str).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_add_and_retrieve_profile_aaa() {
        // Arrange
        let mut mgr = WarpProfileManager::new();
        let profile = WarpProfile::new("sigma-dev").unwrap();
        mgr.add_profile(profile).unwrap();

        // Act
        let retrieved = mgr.get_profile("sigma-dev").unwrap();

        // Assert
        assert_eq!(retrieved.name, "sigma-dev");
        assert_eq!(retrieved.font_size, 14);
    }

    #[test]
    fn test_invalid_font_size_rejected_aaa() {
        // Arrange
        let mut profile = WarpProfile::new("test").unwrap();

        // Act
        let result = profile.set_font_size(5);

        // Assert
        assert_eq!(result, Err(WarpError::InvalidFontSize(5)));
    }

    #[test]
    fn test_duplicate_profile_rejected_aaa() {
        // Arrange
        let mut mgr = WarpProfileManager::new();
        mgr.add_profile(WarpProfile::new("default").unwrap()).unwrap();

        // Act
        let result = mgr.add_profile(WarpProfile::new("default").unwrap());

        // Assert
        assert_eq!(result, Err(WarpError::DuplicateProfile("default".to_string())));
    }
}
