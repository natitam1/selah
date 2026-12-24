//! Secure Linux Secret Service (`oo7`) credential storage for YouVersion keys and tokens.

use std::collections::HashMap;

use anyhow::Result;

const KEYRING_ATTR_APP: &str = "app";
const KEYRING_ATTR_KIND: &str = "kind";
const APP_NAME: &str = "selah";
const KIND_YVP_APP_KEY: &str = "yvp_app_key";

/// Loads the YouVersion Platform App Key from `YVP_APP_KEY` env var first,
/// then from the Linux Secret Service keyring.
pub async fn load_app_key() -> Option<String> {
    if let Ok(env_key) = std::env::var("YVP_APP_KEY") {
        let trimmed = env_key.trim();
        if !trimmed.is_empty() {
            return Some(trimmed.to_string());
        }
    }

    let keyring = oo7::Keyring::new().await.ok()?;
    let attrs = HashMap::from([
        (KEYRING_ATTR_APP, APP_NAME),
        (KEYRING_ATTR_KIND, KIND_YVP_APP_KEY),
    ]);
    let items = keyring.search_items(&attrs).await.ok()?;
    let first = items.first()?;
    let secret = first.secret().await.ok()?;
    String::from_utf8(secret.as_bytes().to_vec())
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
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
