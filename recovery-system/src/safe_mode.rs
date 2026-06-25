use log::{info, warn};
use std::fs;
use std::path::Path;
use std::process::Command;

pub struct SafeModeManager;

impl SafeModeManager {
    /// Create a "Safe Graphics Mode" boot entry
    pub fn create_safe_graphics_entry() -> Result<(), Box<dyn std::error::Error>> {
        info!("[*] Creating Safe Graphics Mode boot entry...");

        let grub_safe_config = "/etc/grub.d/15_linux_safe_mode";
        let content = r#"#!/bin/bash -e
echo "Adding Safe Graphics Mode boot entries..." >&2

CLASS="--class gnu-linux --class os"

echo "menuentry 'Linux (Safe Graphics Mode - VESA/efifb)' $CLASS {" >&2
echo "  search --no-floppy --label root --set root" >&2
echo "  echo 'Loading Linux kernel in Safe Graphics Mode'" >&2
echo "  linux /vmlinuz-linux root=/dev/mapper/root ro nomodeset" >&2
echo "  echo 'Loading initial ramdisk'" >&2
echo "  initrd /initramfs-linux.img" >&2
echo "}" >&2

echo "menuentry 'Linux (Safe Mode - ACPI Disabled)' $CLASS {" >&2
echo "  search --no-floppy --label root --set root" >&2
echo "  echo 'Loading Linux kernel with ACPI disabled'" >&2
echo "  linux /vmlinuz-linux root=/dev/mapper/root ro acpi=off nomodeset" >&2
echo "  echo 'Loading initial ramdisk'" >&2
echo "  initrd /initramfs-linux.img" >&2
echo "}" >&2

echo "menuentry 'Linux (Debug Mode - Single User)' $CLASS {" >&2
echo "  search --no-floppy --label root --set root" >&2
echo "  echo 'Loading Linux kernel in single-user mode'" >&2
echo "  linux /vmlinuz-linux root=/dev/mapper/root ro single" >&2
echo "  echo 'Loading initial ramdisk'" >&2
echo "  initrd /initramfs-linux.img" >&2
echo "}" >&2
"#;

        fs::write(grub_safe_config, content)?;
        Command::new("chmod").arg("+x").arg(grub_safe_config).status()?;

        // Regenerate GRUB
        let status = Command::new("sudo")
            .arg("grub-mkconfig")
            .arg("-o")
            .arg("/boot/grub/grub.cfg")
            .status()?;

        if status.success() {
            info!("[✓] Safe Graphics Mode boot entries created");
        } else {
            warn!("Failed to regenerate GRUB configuration");
        }

        Ok(())
    }

    /// Create systemd-boot safe mode entries
    pub fn create_systemd_boot_safe_entries() -> Result<(), Box<dyn std::error::Error>> {
        info!("[*] Creating systemd-boot Safe Mode entries...");

        let boot_dir = "/boot/loader/entries";
        if !Path::new(boot_dir).exists() {
            warn!("systemd-boot directory not found");
            return Ok(());
        }

        // Safe Graphics Mode entry
        let safe_graphics_entry = format!("{}/arch-safe-graphics.conf", boot_dir);
        let safe_graphics_content = r#"title   Arch Linux (Safe Graphics Mode)
linux   /vmlinuz-linux
initrd  /initramfs-linux.img
options root=/dev/mapper/root ro nomodeset
"#;
        fs::write(&safe_graphics_entry, safe_graphics_content)?;
        info!("[✓] Created: {}", safe_graphics_entry);

        // ACPI Disabled entry
        let acpi_disabled_entry = format!("{}/arch-acpi-disabled.conf", boot_dir);
        let acpi_disabled_content = r#"title   Arch Linux (ACPI Disabled)
linux   /vmlinuz-linux
initrd  /initramfs-linux.img
options root=/dev/mapper/root ro acpi=off nomodeset
"#;
        fs::write(&acpi_disabled_entry, acpi_disabled_content)?;
        info!("[✓] Created: {}", acpi_disabled_entry);

        // Single User Mode entry
        let single_user_entry = format!("{}/arch-single-user.conf", boot_dir);
        let single_user_content = r#"title   Arch Linux (Single User Mode)
linux   /vmlinuz-linux
initrd  /initramfs-linux.img
options root=/dev/mapper/root ro single
"#;
        fs::write(&single_user_entry, single_user_content)?;
        info!("[✓] Created: {}", single_user_entry);

        Ok(())
    }
}
