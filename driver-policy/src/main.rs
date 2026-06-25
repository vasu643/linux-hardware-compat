use clap::Parser;
use log::info;
use std::fs;

#[derive(Parser, Debug)]
#[command(name = "driver-policy-apply")]
#[command(about = "Apply hardware-specific driver policies", long_about = None)]
struct Args {
    #[arg(short, long, help = "Path to hwdetectd state.json")]
    inventory: String,

    #[arg(short, long, help = "Path to policy ruleset YAML")]
    ruleset: Option<String>,

    #[arg(short, long, help = "Perform a dry run without executing actions")]
    dry_run: bool,

    #[arg(short, long, help = "Output policy matches as JSON")]
    json_output: Option<String>,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    env_logger::init();

    let args = Args::parse();
    info!("driver-policy-apply v0.1.0 starting...");

    // Load hardware inventory from hwdetectd
    info!("[*] Loading hardware inventory from: {}", args.inventory);
    let inventory_json = fs::read_to_string(&args.inventory)?;
    let inventory: serde_json::Value = serde_json::from_str(&inventory_json)?;
    
    let devices: Vec<driver_policy::DeviceInfo> = serde_json::from_value(
        inventory["devices"].clone()
    )?;
    info!("[✓] Loaded {} devices", devices.len());

    // Initialize policy engine
    let mut engine = driver_policy::PolicyEngine::new();

    // Load policies
    let ruleset_path = args.ruleset.unwrap_or_else(|| "/etc/hwcompat/policies.yaml".to_string());
    match engine.load_policies(&ruleset_path) {
        Ok(_) => info!("[✓] Policies loaded successfully"),
        Err(e) => {
            log::warn!("Could not load policies: {}. Using defaults.", e);
            // Policies will be empty, but we continue
        }
    }

    // Find matching policies
    let matches = engine.find_matching_policies(&devices);
    info!("[✓] Found {} matching policy rules", matches.len());

    // Output JSON if requested
    if let Some(json_path) = args.json_output {
        let json_output = serde_json::json!({
            "matches": matches.iter().map(|(name, _)| name).collect::<Vec<_>>(),
            "dry_run": args.dry_run,
            "timestamp": chrono::Local::now().to_rfc3339(),
        });
        fs::write(&json_path, serde_json::to_string_pretty(&json_output)?)?;
        info!("[✓] JSON output written to: {}", json_path);
    }

    // Execute actions
    if args.dry_run {
        info!("[DRY RUN] Would execute {} policy actions", matches.len());
    }
    engine.execute_actions(matches, args.dry_run).await?;

    info!("[✓] driver-policy-apply completed successfully");
    Ok(())
}
