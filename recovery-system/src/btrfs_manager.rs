use log::{info, warn, error};
use std::fs;
use std::path::Path;
use std::process::Command;
use chrono::Local;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SnapshotMetadata {
    pub name: String,
    pub timestamp: String,
    pub description: String,
    pub kernel_version: String,
    pub trigger: String, // "pre-driver-update", "manual", etc.
}

pub struct BtrfsManager {
    mount_point: String,
}

impl BtrfsManager {
    pub fn new(mount_point: &str) -> Self {
        BtrfsManager {
            mount_point: mount_point.to_string(),
        }
    }

    /// Check if the root filesystem is Btrfs
    pub fn is_btrfs_root() -> bool {
        if let Ok(output) = Command::new("stat")
            .arg("-f")
            .arg("-c")
            .arg("%T")
            .arg("/")
            .output()
        {
            let fstype = String::from_utf8_lossy(&output.stdout).trim().to_string();
            fstype == "btrfs"
        } else {
            false
        }
    }

    /// Create a Btrfs snapshot before package updates
    pub fn create_snapshot(&self, reason: &str) -> Result<String, Box<dyn std::error::Error>> {
        if !Self::is_btrfs_root() {
            warn!("Root filesystem is not Btrfs, skipping snapshot");
            return Ok("skipped".to_string());
        }

        info!("[*] Creating Btrfs snapshot for: {}", reason);

        let timestamp = Local::now().format("%Y%m%d_%H%M%S").to_string();
        let snapshot_name = format!("hwcompat_snapshot_{}", timestamp);
        let snapshot_path = format!("/@snapshots/{}", snapshot_name);

        // Create snapshots directory if it doesn't exist
        let snapshots_dir = format!("{}/@snapshots", self.mount_point);
        if !Path::new(&snapshots_dir).exists() {
            fs::create_dir_all(&snapshots_dir)?;
        }

        // Create snapshot using btrfs subvolume snapshot
        let status = Command::new("sudo")
            .arg("btrfs")
            .arg("subvolume")
            .arg("snapshot")
            .arg("-r") // Read-only snapshot
            .arg(format!("{}/@", self.mount_point))
            .arg(format!("{}/{}", self.mount_point, snapshot_path))
            .status()?;

        if !status.success() {
            error!("Failed to create Btrfs snapshot");
            return Err("Snapshot creation failed".into());
        }

        info!("[✓] Snapshot created: {}", snapshot_name);

        // Save metadata
        let metadata = SnapshotMetadata {
            name: snapshot_name.clone(),
            timestamp,
            description: reason.to_string(),
            kernel_version: Self::get_kernel_version()?,
            trigger: "pre-driver-update".to_string(),
        };

        self.save_snapshot_metadata(&snapshot_name, &metadata)?;

        Ok(snapshot_name)
    }

    /// List all available snapshots
    pub fn list_snapshots(&self) -> Result<Vec<SnapshotMetadata>, Box<dyn std::error::Error>> {
        info!("[*] Listing Btrfs snapshots...");

        let snapshots_dir = format!("{}/@snapshots", self.mount_point);
        if !Path::new(&snapshots_dir).exists() {
            return Ok(Vec::new());
        }

        let mut snapshots = Vec::new();

        for entry in fs::read_dir(&snapshots_dir)? {
            let entry = entry?;
            let path = entry.path();
            let filename = entry.file_name();
            let filename_str = filename.to_string_lossy();

            if filename_str.starts_with("hwcompat_snapshot_") {
                if let Ok(metadata) = self.read_snapshot_metadata(&filename_str.to_string()) {
                    snapshots.push(metadata);
                }
            }
        }

        snapshots.sort_by(|a, b| b.timestamp.cmp(&a.timestamp));
        info!("[✓] Found {} snapshots", snapshots.len());
        Ok(snapshots)
    }

    /// Rollback to a specific snapshot
    pub fn rollback_to_snapshot(&self, snapshot_name: &str) -> Result<(), Box<dyn std::error::Error>> {
        if !Self::is_btrfs_root() {
            return Err("Root filesystem is not Btrfs".into());
        }

        info!("[*] Rolling back to snapshot: {}", snapshot_name);

        let snapshot_path = format!("{}/@snapshots/{}", self.mount_point, snapshot_name);
        if !Path::new(&snapshot_path).exists() {
            return Err(format!("Snapshot not found: {}", snapshot_path).into());
        }

        // This requires a reboot, so we just create the boot entry
        self.add_rollback_boot_entry(snapshot_name)?;

        info!("[✓] Rollback entry added. Reboot to apply.");
        Ok(())
    }

    /// Add a GRUB boot entry for snapshot rollback
    fn add_rollback_boot_entry(&self, snapshot_name: &str) -> Result<(), Box<dyn std::error::Error>> {
        info!("[*] Adding rollback boot entry for: {}", snapshot_name);

        let grub_config = "/etc/grub.d/10_linux_snapshots";
        let content = format!(
            r#"#!/bin/bash -e
echo "Adding Btrfs snapshot boot entries..." >&2

CLASS="--class snapshot --class btrfs"

echo "menuentry 'Rollback to {} (Btrfs Snapshot)' $CLASS {{" >&2
echo "  search --no-floppy --label root --set root" >&2
echo "  echo 'Loading Btrfs snapshot: {}'" >&2
echo "  linux /vmlinuz-linux root=/dev/mapper/root ro rootflags=subvol=@snapshots/{}" >&2
echo "  echo 'Loading initial ramdisk'" >&2
echo "  initrd /initramfs-linux.img" >&2
echo "}" >&2
"#,
            snapshot_name, snapshot_name, snapshot_name
        );

        fs::write(grub_config, content)?;
        Command::new("chmod").arg("+x").arg(grub_config).status()?;

        // Regenerate GRUB configuration
        let status = Command::new("sudo")
            .arg("grub-mkconfig")
            .arg("-o")
            .arg("/boot/grub/grub.cfg")
            .status()?;

        if !status.success() {
            warn!("Failed to regenerate GRUB configuration");
        } else {
            info!("[✓] GRUB configuration updated");
        }

        Ok(())
    }

    /// Save snapshot metadata to JSON
    fn save_snapshot_metadata(
        &self,
        snapshot_name: &str,
        metadata: &SnapshotMetadata,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let metadata_dir = "/var/lib/hwcompat/snapshots";
        fs::create_dir_all(metadata_dir)?;

        let metadata_file = format!("{}/{}.json", metadata_dir, snapshot_name);
        let json = serde_json::to_string_pretty(metadata)?;
        fs::write(&metadata_file, json)?;

        info!("[✓] Snapshot metadata saved: {}", metadata_file);
        Ok(())
    }

    /// Read snapshot metadata from JSON
    fn read_snapshot_metadata(&self, snapshot_name: &str) -> Result<SnapshotMetadata, Box<dyn std::error::Error>> {
        let metadata_file = format!("/var/lib/hwcompat/snapshots/{}.json", snapshot_name);
        let json = fs::read_to_string(&metadata_file)?;
        let metadata: SnapshotMetadata = serde_json::from_str(&json)?;
        Ok(metadata)
    }

    /// Get current kernel version
    fn get_kernel_version() -> Result<String, Box<dyn std::error::Error>> {
        let output = Command::new("uname").arg("-r").output()?;
        Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
    }
}
