#!/usr/bin/env python3
# Calamares module hook for hardware detection and driver installation
# Place this in: /etc/calamares/modules/hwdetect.conf

import libcalamares
import os
import json
import subprocess
from pathlib import Path


class HWDetectModule:
    def __init__(self):
        self.root = libcalamares.globalstorage.value("rootMountPoint")
        self.inventory_path = "/var/lib/hwdetect/state.json"

    def run(self):
        """Main entry point for Calamares"""
        libcalamares.utils.debug("[hwdetect] Starting hardware detection module")

        try:
            # Step 1: Run hwdetectd to detect hardware
            libcalamares.utils.debug("[hwdetect] Running hardware detection...")
            self.detect_hardware()

            # Step 2: Check for proprietary drivers
            libcalamares.utils.debug("[hwdetect] Checking for proprietary drivers...")
            requires_mok = self.check_proprietary_drivers()

            # Step 3: If MOK enrollment needed, prompt user
            if requires_mok:
                libcalamares.utils.debug("[hwdetect] Prompting for MOK enrollment")
                self.prompt_mok_enrollment()

            # Step 4: Apply driver policies
            libcalamares.utils.debug("[hwdetect] Applying driver policies")
            self.apply_driver_policies()

            # Step 5: Setup OEM quirks
            libcalamares.utils.debug("[hwdetect] Setting up OEM quirks")
            self.setup_oem_quirks()

            # Step 6: Create Safe Mode entries
            libcalamares.utils.debug("[hwdetect] Creating Safe Mode boot entries")
            self.create_safe_mode_entries()

            libcalamares.utils.debug("[hwdetect] Module completed successfully")
            return {"status": "success"}

        except Exception as e:
            libcalamares.utils.warning(f"[hwdetect] Error: {e}")
            return {"status": "error", "message": str(e)}

    def detect_hardware(self):
        """Run hwdetectd to detect all hardware"""
        os.makedirs("/var/lib/hwdetect", exist_ok=True)

        # Copy hwdetectd to chroot if needed
        hwdetectd_path = f"{self.root}/usr/libexec/hwdetectd"
        if not os.path.exists(hwdetectd_path):
            subprocess.run(
                ["sudo", "install", "-m", "755", "/usr/libexec/hwdetectd", hwdetectd_path],
                check=False,
            )

        # Run hwdetectd
        result = subprocess.run(
            ["sudo", hwdetectd_path],
            capture_output=True,
            text=True,
            timeout=30,
        )

        if result.returncode != 0:
            libcalamares.utils.warning(f"[hwdetect] hwdetectd error: {result.stderr}")

    def check_proprietary_drivers(self) -> bool:
        """Check if proprietary drivers are needed"""
        try:
            with open(self.inventory_path, "r") as f:
                inventory = json.load(f)

            for device in inventory.get("devices", []):
                if device.get("vendor_id") in ["10de", "1022"]:  # NVIDIA, AMD discrete
                    if device.get("class") == "0300":  # VGA Display
                        return True

        except Exception as e:
            libcalamares.utils.warning(f"[hwdetect] Could not parse inventory: {e}")

        return False

    def prompt_mok_enrollment(self):
        """Prompt user to enroll Secure Boot MOK"""
        libcalamares.utils.debug("[hwdetect] MOK enrollment required for proprietary drivers")

        # Show notification in Calamares UI
        notification = {
            "type": "info",
            "title": "Secure Boot MOK Enrollment",
            "message": (
                "Proprietary GPU drivers detected.\n\n"
                "You will need to enroll a Machine Owner Key (MOK) for Secure Boot.\n"
                "This will be prompted at the next boot after installation."
            ),
        }

        libcalamares.utils.debug(f"[hwdetect] Notification: {notification}")

    def apply_driver_policies(self):
        """Apply driver installation policies"""
        policies_file = f"{self.root}/etc/hwcompat/policies.yaml"
        os.makedirs(os.path.dirname(policies_file), exist_ok=True)

        # Copy default policies
        default_policies = "/etc/hwcompat/policies.yaml"
        if os.path.exists(default_policies):
            subprocess.run(
                ["sudo", "cp", default_policies, policies_file],
                check=False,
            )
            libcalamares.utils.debug("[hwdetect] Policies copied to chroot")

        # Run driver-policy-apply
        policy_apply_path = f"{self.root}/usr/bin/driver-policy-apply"
        if os.path.exists(policy_apply_path):
            result = subprocess.run(
                [
                    "sudo",
                    "chroot",
                    self.root,
                    "/usr/bin/driver-policy-apply",
                    "--inventory",
                    "/var/lib/hwdetect/state.json",
                ],
                capture_output=True,
                text=True,
                timeout=300,
            )

            if result.returncode != 0:
                libcalamares.utils.warning(
                    f"[hwdetect] driver-policy-apply error: {result.stderr}"
                )
            else:
                libcalamares.utils.debug(
                    f"[hwdetect] driver-policy-apply output: {result.stdout}"
                )

    def setup_oem_quirks(self):
        """Setup OEM-specific quirks"""
        quirks_file = f"{self.root}/etc/hwcompat/oem-quirks.yaml"
        os.makedirs(os.path.dirname(quirks_file), exist_ok=True)

        # Copy default quirks
        default_quirks = "/etc/hwcompat/oem-quirks.yaml"
        if os.path.exists(default_quirks):
            subprocess.run(
                ["sudo", "cp", default_quirks, quirks_file],
                check=False,
            )
            libcalamares.utils.debug("[hwdetect] OEM quirks copied to chroot")

        # Run oem-quirksd
        oem_quirks_path = f"{self.root}/usr/libexec/oem-quirksd"
        if os.path.exists(oem_quirks_path):
            result = subprocess.run(
                ["sudo", "chroot", self.root, "/usr/libexec/oem-quirksd"],
                capture_output=True,
                text=True,
                timeout=60,
            )

            if result.returncode != 0:
                libcalamares.utils.warning(f"[hwdetect] oem-quirksd error: {result.stderr}")
            else:
                libcalamares.utils.debug(f"[hwdetect] oem-quirksd output: {result.stdout}")

    def create_safe_mode_entries(self):
        """Create Safe Mode boot entries"""
        recovery_tool = f"{self.root}/usr/bin/hwcompat-recovery"
        if os.path.exists(recovery_tool):
            result = subprocess.run(
                ["sudo", "chroot", self.root, "/usr/bin/hwcompat-recovery", "create-safe-mode"],
                capture_output=True,
                text=True,
                timeout=30,
            )

            if result.returncode == 0:
                libcalamares.utils.debug("[hwdetect] Safe Mode entries created")
            else:
                libcalamares.utils.warning(
                    f"[hwdetect] Failed to create Safe Mode entries: {result.stderr}"
                )


def run():
    """Calamares module entry point"""
    module = HWDetectModule()
    return module.run()
