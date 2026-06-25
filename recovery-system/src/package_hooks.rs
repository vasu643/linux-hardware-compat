use log::{info, warn};
use std::fs;
use std::path::Path;
use std::process::Command;

pub struct PacmanHook;

impl PacmanHook {
    /// Generate pacman pre-transaction hook for snapshots
    pub fn create_pacman_hook() -> Result<(), Box<dyn std::error::Error>> {
        info!("[*] Creating pacman pre-transaction hook...");

        let hook_dir = "/etc/pacman.d/hooks";
        fs::create_dir_all(hook_dir)?;

        let hook_file = format!("{}/hwcompat-snapshots.hook", hook_dir);
        let content = r#"[Trigger]
Type = Package
Operation = Upgrade
Target = linux
Target = linux-firmware
Target = nvidia-dkms
Target = nvidia-utils
Target = intel-media-driver
Target = amdgpu-dkms
Target = alsa-ucm-conf

[Action]
Description = Creating Btrfs snapshot before driver update
When = PreTransaction
Exec = /usr/libexec/hwcompat-snapshot-hook
Depends = btrfs-progs
"#;

        fs::write(&hook_file, content)?;
        info!("[✓] Pacman hook created: {}", hook_file);

        // Create the hook script
        let hook_script = "/usr/libexec/hwcompat-snapshot-hook";
        let script_content = r#"#!/bin/bash
set -e

logger -t hwcompat-snapshot "Creating pre-update Btrfs snapshot..."
btrfs subvolume snapshot -r / /@snapshots/before_update_$(date +%Y%m%d_%H%M%S)
logger -t hwcompat-snapshot "Snapshot created successfully"
"#;

        fs::write(hook_script, script_content)?;
        Command::new("chmod").arg("+x").arg(hook_script).status()?;
        info!("[✓] Hook script created: {}", hook_script);

        Ok(())
    }
}

pub struct DnfPlugin;

impl DnfPlugin {
    /// Generate DNF plugin for snapshots (Python)
    pub fn create_dnf_plugin() -> Result<(), Box<dyn std::error::Error>> {
        info!("[*] Creating DNF plugin for snapshots...");

        let plugin_dir = "/usr/lib/python3.11/site-packages/dnf-plugins/hwcompat.py";
        let plugin_content = r#"#!/usr/bin/env python3
import dnf
import dnf.plugins
import logging
import subprocess
from datetime import datetime

logger = logging.getLogger(__name__)

class HwcompatPlugin(dnf.plugins.Plugin):
    name = 'hwcompat'

    def __init__(self, base, cli):
        super(HwcompatPlugin, self).__init__(base, cli)
        base.registerPackageAction(self.pre_resolve, 'pre_resolve')

    def pre_resolve(self):
        """Create Btrfs snapshot before package resolution"""
        logger.info("hwcompat: Checking for driver/firmware packages...")
        
        driver_packages = [
            'nvidia-driver-latest-dkms',
            'linux-firmware',
            'alsa-ucm-conf',
            'amdgpu-dkms',
        ]
        
        # Check if any driver packages are being updated
        for pkg in self.base.transaction.install_set:
            if pkg.name in driver_packages:
                logger.info("hwcompat: Driver/firmware update detected, creating snapshot...")
                try:
                    timestamp = datetime.now().strftime("%Y%m%d_%H%M%S")
                    result = subprocess.run([
                        'sudo', 'btrfs', 'subvolume', 'snapshot', '-r',
                        '/', f'/@snapshots/before_dnf_update_{timestamp}'
                    ], check=True, capture_output=True)
                    logger.info("hwcompat: Btrfs snapshot created successfully")
                except subprocess.CalledProcessError as e:
                    logger.warning(f"hwcompat: Failed to create snapshot: {e}")
                except Exception as e:
                    logger.warning(f"hwcompat: Snapshot error: {e}")
                break
"#;

        fs::create_dir_all("/usr/lib/python3.11/site-packages/dnf-plugins")?;
        fs::write(plugin_dir, plugin_content)?;
        Command::new("chmod").arg("+x").arg(plugin_dir).status()?;
        info!("[✓] DNF plugin created: {}", plugin_dir);

        Ok(())
    }
}
