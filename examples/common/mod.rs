use std::env;
use vpanel::{VPanel, Version};

pub fn panel() -> Result<VPanel, &'static str> {
    // Require an explicit destination before sending a real credential.
    let url = env::var("API_URL").map_err(|_| "Set API_URL to the vPanel API root")?;
    let key = env::var("API_KEY").map_err(|_| "Set API_KEY before running this example")?;
    if key.trim().is_empty() {
        return Err("API_KEY is empty");
    }
    Ok(VPanel::new(&url, &key, Version::V1))
}
