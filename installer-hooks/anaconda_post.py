#!/usr/bin/env python3
# Post-installation script for Anaconda
# Installs drivers and applies quirks after system extraction

import os
import json
import subprocess
import logging

log = logging.getLogger(__name__)


def run(ks, storage, payload, data, instClass):
    """Anaconda post-installation hook"""
    log.info("[hwdetect] Running post-installation hardware setup")

    root = ks.anaconda.rootMountPoint
    inventory_file = "/var/lib/hwdetect/state.json"

    try:
        # Read hardware inventory
        with open(inventory_file, "r") as f:
            inventory = json.load(f)
        log.info("[hwdetect] Hardware inventory loaded")

        # Install hwcompat tools to chroot
        _install_hwcompat_tools(root)

        # Apply driver policies
        _apply_driver_policies(root, inventory)

        # Apply OEM quirks
        _apply_oem_quirks(root)

        # Create Safe Mode entries
        _create_safe_mode_entries(root)

        # Setup package manager hooks
        _setup_package_hooks(root)

        log.info("[hwdetect] Post-installation setup completed successfully")

    except Exception as e:
        log.error(f"[hwdetect] Post-installation error: {e}")


def _install_hwcompat_tools(root):
    """Copy hwcompat tools to chroot"""
    log.info("[hwdetect] Installing hwcompat tools...")

    tools = [
        ("/usr/bin/driver-policy-apply", f"{root}/usr/bin/"),
        ("/usr/libexec/hwdetectd", f"{root}/usr/libexec/"),
        ("/usr/libexec/oem-quirksd", f"{root}/usr/libexec/"),
        ("/usr/bin/hwcompat-recovery", f"{root}/usr/bin/"),
    ]

    for src, dst in tools:
        if os.path.exists(src):
            subprocess.run(["sudo", "cp", src, dst], check=False)
            log.info(f"[hwdetect] Installed {src}")


def _apply_driver_policies(root, inventory):
    """Apply driver installation policies"""
    log.info("[hwdetect] Applying driver policies...")

    policy_tool = f"{root}/usr/bin/driver-policy-apply"
    if os.path.exists(policy_tool):
        cmd = [
            "sudo",
            "chroot",
            root,
            "/usr/bin/driver-policy-apply",
            "--inventory",
            "/var/lib/hwdetect/state.json",
        ]

        result = subprocess.run(cmd, capture_output=True, text=True, timeout=600)
        if result.returncode != 0:
            log.warning(f"[hwdetect] Policy application failed: {result.stderr}")
        else:
            log.info("[hwdetect] Driver policies applied successfully")


def _apply_oem_quirks(root):
    """Apply OEM-specific quirks"""
    log.info("[hwdetect] Applying OEM quirks...")

    quirks_tool = f"{root}/usr/libexec/oem-quirksd"
    if os.path.exists(quirks_tool):
        result = subprocess.run(
            ["sudo", "chroot", root, "/usr/libexec/oem-quirksd"],
            capture_output=True,
            text=True,
            timeout=120,
        )

        if result.returncode == 0:
            log.info("[hwdetect] OEM quirks applied successfully")
        else:
            log.warning(f"[hwdetect] OEM quirks failed: {result.stderr}")


def _create_safe_mode_entries(root):
    """Create Safe Mode boot entries"""
    log.info("[hwdetect] Creating Safe Mode boot entries...")

    recovery_tool = f"{root}/usr/bin/hwcompat-recovery"
    if os.path.exists(recovery_tool):
        result = subprocess.run(
            ["sudo", "chroot", root, "/usr/bin/hwcompat-recovery", "create-safe-mode"],
            capture_output=True,
            text=True,
            timeout=60,
        )

        if result.returncode == 0:
            log.info("[hwdetect] Safe Mode entries created")
        else:
            log.warning(f"[hwdetect] Safe Mode creation failed: {result.stderr}")


def _setup_package_hooks(root):
    """Setup package manager hooks for automatic snapshots"""
    log.info("[hwdetect] Setting up package manager hooks...")

    recovery_tool = f"{root}/usr/bin/hwcompat-recovery"
    if os.path.exists(recovery_tool):
        result = subprocess.run(
            ["sudo", "chroot", root, "/usr/bin/hwcompat-recovery", "setup-hooks"],
            capture_output=True,
            text=True,
            timeout=60,
        )

        if result.returncode == 0:
            log.info("[hwdetect] Package manager hooks configured")
        else:
            log.warning(f"[hwdetect] Hook setup failed: {result.stderr}")
