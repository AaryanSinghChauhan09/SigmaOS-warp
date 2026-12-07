#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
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
        if !(8..=72).contains(&size) {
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
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add_profile(&mut self, profile: WarpProfile) -> Result<(), WarpError> {
        if self.profiles.contains_key(&profile.name) {
            return Err(WarpError::DuplicateProfile(profile.name));
        }
        self.profiles.insert(profile.name.clone(), profile);
        Ok(())
    }

    pub fn get_profile(&self, name: &str) -> Result<&WarpProfile, WarpError> {
        self.profiles
            .get(name)
            .ok_or_else(|| WarpError::ProfileNotFound(name.to_string()))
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
        mgr.add_profile(WarpProfile::new("default").unwrap())
            .unwrap();

        // Act
        let result = mgr.add_profile(WarpProfile::new("default").unwrap());

        // Assert
        assert_eq!(
            result,
            Err(WarpError::DuplicateProfile("default".to_string()))
        );
    }

    #[test]
    fn test_empty_profile_name_rejected() {
        // Arrange / Act
        let result = WarpProfile::new("  ");

        // Assert
        assert_eq!(result, Err(WarpError::EmptyProfileName));
    }

    #[test]
    fn test_profile_not_found() {
        // Arrange
        let mgr = WarpProfileManager::new();

        // Act
        let result = mgr.get_profile("nonexistent");

        // Assert
        assert_eq!(
            result,
            Err(WarpError::ProfileNotFound("nonexistent".to_string()))
        );
    }

    #[test]
    fn test_font_size_valid_range() {
        // Arrange
        let mut profile = WarpProfile::new("test").unwrap();

        // Act / Assert
        assert!(profile.set_font_size(8).is_ok());
        assert!(profile.set_font_size(72).is_ok());
        assert!(profile.set_font_size(14).is_ok());
    }

    #[test]
    fn test_font_size_invalid_high() {
        // Arrange
        let mut profile = WarpProfile::new("test").unwrap();

        // Act
        let result = profile.set_font_size(73);

        // Assert
        assert_eq!(result, Err(WarpError::InvalidFontSize(73)));
    }

    #[test]
    fn test_profile_names() {
        // Arrange
        let mut mgr = WarpProfileManager::new();
        mgr.add_profile(WarpProfile::new("profile1").unwrap())
            .unwrap();
        mgr.add_profile(WarpProfile::new("profile2").unwrap())
            .unwrap();

        // Act
        let names = mgr.profile_names();

        // Assert
        assert_eq!(names.len(), 2);
        assert!(names.contains(&"profile1"));
        assert!(names.contains(&"profile2"));
    }

    #[test]
    fn test_default_color_scheme() {
        // Arrange / Act
        let scheme = WarpColorScheme::default();

        // Assert
        assert_eq!(scheme.background, "#1a1b26");
        assert_eq!(scheme.foreground, "#c0caf5");
    }

    #[test]
    fn test_profile_env_vars() {
        // Arrange
        let mut profile = WarpProfile::new("test").unwrap();
        profile
            .env_vars
            .insert("TERM".to_string(), "xterm-256color".to_string());
        profile
            .env_vars
            .insert("EDITOR".to_string(), "vim".to_string());

        // Assert
        assert_eq!(profile.env_vars.len(), 2);
        assert_eq!(
            profile.env_vars.get("TERM"),
            Some(&"xterm-256color".to_string())
        );
    }

    #[test]
    fn test_profile_working_directory() {
        // Arrange
        let mut profile = WarpProfile::new("test").unwrap();
        profile.working_directory = Some("/home/user/projects".to_string());

        // Assert
        assert_eq!(
            profile.working_directory,
            Some("/home/user/projects".to_string())
        );
    }
}
