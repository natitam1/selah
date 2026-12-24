//! Secure Linux Secret Service (`oo7`) credential storage for YouVersion keys and tokens.
//!
//! Resolution order for the YouVersion Platform App Key (which YouVersion documents as a
//! non-secret client identifier safe to include in source code):
//! 1. `YVP_APP_KEY` environment variable (runtime override)
//! 2. Linux Secret Service (`oo7`) keyring (`selah key set <KEY>`)
//! 3. `SELAH_YVP_APP_KEY` build-time environment variable (`option_env!`)
//! 4. Built-in default non-commercial App Key for zero-setup out-of-the-box access

use std::collections::HashMap;

use anyhow::Result;

const KEYRING_ATTR_APP: &str = "app";
const KEYRING_ATTR_KIND: &str = "kind";
const APP_NAME: &str = "selah";
const KIND_YVP_APP_KEY: &str = "yvp_app_key";

/// Default non-commercial YouVersion Platform App Key (not a secret per YouVersion docs).
/// Users can override this at runtime with `YVP_APP_KEY` or `selah key set <KEY>`.
const DEFAULT_PUBLIC_APP_KEY: &str = "qYpHVUNL7GZZcsWskxmXgzyls8KG90LcJahfAMDGc42pyfid";

/// Returns the built-in App Key (preferring `SELAH_YVP_APP_KEY` at build time if provided).
#[must_use]
pub fn bundled_app_key() -> Option<&'static str> {
    option_env!("SELAH_YVP_APP_KEY")
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .or(Some(DEFAULT_PUBLIC_APP_KEY))
}

/// Identifies where the active App Key came from without exposing the key value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppKeySource {
    EnvVar,
    Keyring,
    BuildTime,
}

impl AppKeySource {
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Self::EnvVar => "YVP_APP_KEY environment variable",
            Self::Keyring => "Linux Secret Service keyring (oo7)",
            Self::BuildTime => "built-in default App Key",
        }
    }
}

/// Loads the YouVersion Platform App Key and reports its source.
pub async fn load_app_key_with_source() -> Option<(String, AppKeySource)> {
    if let Ok(env_key) = std::env::var("YVP_APP_KEY") {
        let trimmed = env_key.trim();
        if !trimmed.is_empty() {
            return Some((trimmed.to_string(), AppKeySource::EnvVar));
        }
    }

    if let Ok(keyring) = oo7::Keyring::new().await {
        let attrs = HashMap::from([
            (KEYRING_ATTR_APP, APP_NAME),
            (KEYRING_ATTR_KIND, KIND_YVP_APP_KEY),
        ]);
        if let Ok(items) = keyring.search_items(&attrs).await
            && let Some(first) = items.first()
            && let Ok(secret) = first.secret().await
            && let Ok(key) = String::from_utf8(secret.as_bytes().to_vec())
        {
            let trimmed = key.trim();
            if !trimmed.is_empty() {
                return Some((trimmed.to_string(), AppKeySource::Keyring));
            }
        }
    }

    bundled_app_key().map(|k| (k.to_string(), AppKeySource::BuildTime))
}

/// Loads the YouVersion Platform App Key from env var, OS keyring, or build-time config.
pub async fn load_app_key() -> Option<String> {
    load_app_key_with_source().await.map(|(k, _)| k)
}

/// Saves the YouVersion Platform App Key into the Linux Secret Service keyring.
pub async fn save_app_key(app_key: &str) -> Result<()> {
    let keyring = oo7::Keyring::new().await?;
    let attrs = HashMap::from([
        (KEYRING_ATTR_APP, APP_NAME),
        (KEYRING_ATTR_KIND, KIND_YVP_APP_KEY),
    ]);
    keyring
        .create_item(
            "Selah YouVersion Platform App Key",
            &attrs,
            app_key.trim().as_bytes(),
            true,
        )
        .await?;
    Ok(())
}

/// Deletes the stored YouVersion Platform App Key from the Linux Secret Service keyring.
pub async fn delete_app_key() -> Result<()> {
    let keyring = oo7::Keyring::new().await?;
    let attrs = HashMap::from([
        (KEYRING_ATTR_APP, APP_NAME),
        (KEYRING_ATTR_KIND, KIND_YVP_APP_KEY),
    ]);
    keyring.delete(&attrs).await?;
    Ok(())
}
