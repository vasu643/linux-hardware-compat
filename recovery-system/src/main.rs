use clap::{Parser, Subcommand};
use log::info;
use recovery_system::{BtrfsManager, SafeModeManager, PacmanHook, DnfPlugin};

#[derive(Parser, Debug)]
#[command(name = "hwcompat-recovery")]
#[command(about = "Hardware Compatibility Recovery & Snapshot Manager", long_about = None)]
struct Args {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand, Debug)]
enum Commands {
    /// Create a Btrfs snapshot before driver updates
    Snapshot {
        #[arg(short, long, default_value = "Manual snapshot")]
        reason: String,
    },

    /// List all available snapshots
    List,

    /// Rollback to a specific snapshot
    Rollback {
        #[arg(help = "Snapshot name to rollback to")]
        snapshot: String,
    },

    /// Create Safe Graphics Mode boot entries
    CreateSafeMode,

    /// Setup package manager hooks
    SetupHooks,

    /// Check Btrfs root filesystem
    CheckBtrfs,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    env_logger::init();

    let args = Args::parse();
    info!("hwcompat-recovery v0.1.0");

    let manager = BtrfsManager::new("/");

    match args.command {
        Commands::Snapshot { reason } => {
            info!("Creating snapshot with reason: {}", reason);
            let snapshot_name = manager.create_snapshot(&reason)?;
            println!("✓ Snapshot created: {}", snapshot_name);
        }

        Commands::List => {
            let snapshots = manager.list_snapshots()?;
            if snapshots.is_empty() {
                println!("No snapshots found");
            } else {
                println!("\nAvailable Snapshots:\n");
                for (idx, snap) in snapshots.iter().enumerate() {
                    println!(
                        "{}. {} ({})",
                        idx + 1,
                        snap.name,
                        snap.timestamp
                    );
                    println!("   Kernel: {}", snap.kernel_version);
                    println!("   Reason: {}\n", snap.description);
                }
            }
        }

        Commands::Rollback { snapshot } => {
            info!("Rolling back to snapshot: {}", snapshot);
            manager.rollback_to_snapshot(&snapshot)?;
            println!("✓ Rollback prepared. Reboot your system to apply.");
        }

        Commands::CreateSafeMode => {
            info!("Creating Safe Mode boot entries");
            SafeModeManager::create_safe_graphics_entry()?;
            SafeModeManager::create_systemd_boot_safe_entries()?;
            println!("✓ Safe Mode boot entries created");
            println!("  - Safe Graphics Mode (VESA/efifb)");
            println!("  - ACPI Disabled Mode");
            println!("  - Single User Mode");
        }

        Commands::SetupHooks => {
            info!("Setting up package manager hooks");
            println!("[*] Setting up pacman hook...");
            match PacmanHook::create_pacman_hook() {
                Ok(_) => println!("✓ Pacman hook created"),
                Err(e) => println!("✗ Pacman hook failed: {}", e),
            }
            println!("\n[*] Setting up DNF plugin...");
            match DnfPlugin::create_dnf_plugin() {
                Ok(_) => println!("✓ DNF plugin created"),
                Err(e) => println!("✗ DNF plugin failed: {}", e),
            }
        }

        Commands::CheckBtrfs => {
            if BtrfsManager::is_btrfs_root() {
                println!("✓ Root filesystem is Btrfs");
                println!("  Snapshots are supported and enabled");
            } else {
                println!("✗ Root filesystem is NOT Btrfs");
                println!("  Snapshots will not be created");
                println!("  Consider using: sudo btrfs-convert / (requires backup)");
            }
        }
    }

    Ok(())
}
