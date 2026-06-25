#!/usr/bin/env python3
"""
Live ISO Pre-Installation Hook

Runs on the live ISO before the installer starts to:
1. Detect hardware offline
2. Prepare driver packages for installation
3. Warn about potential issues
"""

import os
import json
import subprocess
import logging
from pathlib import Path

log = logging.getLogger(__name__)


def run_live_detection():
    """Run hardware detection on live ISO"""
    log.info("[hwdetect] Starting live ISO hardware detection...")

    os.makedirs("/var/lib/hwdetect", exist_ok=True)

    try:
        # Run hwdetectd
        result = subprocess.run(
            ["/usr/libexec/hwdetectd"],
            capture_output=True,
            text=True,
            timeout=30,
        )

        if result.returncode != 0:
            log.error(f"hwdetectd failed: {result.stderr}")
            return False

        # Read inventory
        with open("/var/lib/hwdetect/state.json", "r") as f:
            inventory = json.load(f)

        # Check for problematic devices
        _check_problematic_devices(inventory)

        # Pre-cache driver packages on ISO
        _prepare_driver_packages(inventory)

        log.info("[hwdetect] Live detection completed")
        return True

    except Exception as e:
        log.error(f"[hwdetect] Live detection error: {e}")
        return False


def _check_problematic_devices(inventory):
    """Warn about devices with known issues"""
    problematic = []

    for device in inventory.get("devices", []):
        vendor_id = device.get("vendor_id")
        device_id = device.get("device_id")

        # Check for known problematic combinations
        if vendor_id == "10de" and device.get("class") == "0300":
            if not device.get("driver_module"):
                problematic.append(
                    f"NVIDIA GPU ({device_id}) without kernel driver - will require proprietary driver"
                )

        # Other problematic devices...

    if problematic:
        log.warning("[hwdetect] Found potentially problematic devices:")
        for issue in problematic:
            log.warning(f"  - {issue}")


def _prepare_driver_packages(inventory):
    """Prepare driver packages for installation"""
    log.info("[hwdetect] Preparing driver packages...")

    driver_packages = set()

    for device in inventory.get("devices", []):
        vendor_id = device.get("vendor_id")
        class_id = device.get("class")

        # Map devices to packages
        if vendor_id == "10de" and class_id == "0300":
            driver_packages.add("nvidia-driver-latest-dkms")
        elif vendor_id == "1022" and class_id == "0300":
            driver_packages.add("amdgpu-dkms")
        elif vendor_id == "8086" and class_id == "0300":
            driver_packages.add("intel-media-driver")
        elif vendor_id == "10ec" and class_id == "0401":
            driver_packages.add("alsa-ucm-conf")

    # Create package list for installer
    package_file = "/var/lib/hwdetect/required-packages.txt"
    with open(package_file, "w") as f:
        for pkg in sorted(driver_packages):
            f.write(f"{pkg}\n")

    log.info(f"[hwdetect] Prepared {len(driver_packages)} driver packages")


if __name__ == "__main__":
    logging.basicConfig(level=logging.INFO)
    run_live_detection()
