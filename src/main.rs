//! Validate the packaged local integration without starting a desktop.
use serde_json::{Value, json};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let plugin: Value = serde_json::from_str(include_str!("../plugins/kosh-tools/plugin.json"))?;
    let mcp: Value = serde_json::from_str(include_str!("../plugins/kosh-tools/mcp.json"))?;
    let catalog: Value = serde_json::from_str(include_str!("../.agents/plugins/marketplace.json"))?;
    let version = env!("CARGO_PKG_VERSION");
    semver::Version::parse(version)?;
    if plugin["name"] != "kosh-tools"
        || plugin["version"] != version
        || catalog["plugins"][0]["name"] != plugin["name"]
        || catalog["plugins"][0]["source"]["path"] != "./plugins/kosh-tools"
        || mcp["mcpServers"] != json!({"kosh":{"type":"stdio","command":"kosh","args":["--stdio"]}})
    {
        return Err("Packaged editor command or metadata mismatch".into());
    }
    println!("Kosh Tools {version} uses kosh --stdio");
    Ok(())
}
