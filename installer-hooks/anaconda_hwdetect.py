#!/usr/bin/env python3
# Anaconda module hook for hardware detection during installation
# This hooks into anaconda's spoke system

from pyanaconda.ui.gui.spokes import NormalSpoke
from pyanaconda.ui.common import FirstbootSpokeMixIn
from gi.repository import Gtk
import json
import os
import subprocess
import logging

log = logging.getLogger(__name__)


class HardwareDetectionSpoke(FirstbootSpokeMixIn, NormalSpoke):
    """Anaconda GUI spoke for hardware detection and driver selection"""

    builderObjects = ["hardwareDetectionWindow"]
    mainWidgetName = "hardwareDetectionWindow"
    uiFile = "spokes/hardwareDetection.glade"
    helpFile = "HardwareDetection.xml"
    category = "hardware"
    icon = "dialog-information"
    title = "Hardware Detection"

    def __init__(self, *args, **kwargs):
        NormalSpoke.__init__(self, *args, **kwargs)
        self.inventory = {}
        self.detected_drivers = []
        self.selected_drivers = []

    def initialize(self):
        """Initialize the hardware detection spoke"""
        NormalSpoke.initialize(self)
        log.info("Initializing hardware detection spoke")

        try:
            # Run hardware detection
            self.detect_hardware()
            self.populate_driver_list()
            self.setup_ui()
        except Exception as e:
            log.error(f"Hardware detection error: {e}")

    def detect_hardware(self):
        """Run hwdetectd to detect hardware"""
        log.info("Running hardware detection...")

        os.makedirs("/var/lib/hwdetect", exist_ok=True)

        try:
            result = subprocess.run(
                ["/usr/libexec/hwdetectd"],
                capture_output=True,
                text=True,
                timeout=30,
            )

            if result.returncode == 0:
                with open("/var/lib/hwdetect/state.json", "r") as f:
                    self.inventory = json.load(f)
                log.info("Hardware detection completed")
            else:
                log.error(f"hwdetectd failed: {result.stderr}")
        except Exception as e:
            log.error(f"Hardware detection exception: {e}")

    def populate_driver_list(self):
        """Parse inventory and populate available drivers"""
        log.info("Populating driver list...")

        driver_map = {
            "10de": ("NVIDIA", "nvidia-driver-latest-dkms"),
            "1022": ("AMD", "amdgpu-dkms"),
            "8086": ("Intel", "intel-media-driver"),
            "10ec": ("Realtek", "alsa-ucm-conf"),
        }

        for device in self.inventory.get("devices", []):
            vendor_id = device.get("vendor_id")
            if vendor_id in driver_map:
                name, package = driver_map[vendor_id]
                self.detected_drivers.append(
                    {
                        "name": f"{name} ({device.get('device', 'Unknown')})",
                        "package": package,
                        "vendor_id": vendor_id,
                        "selected": True,  # Pre-select recommended drivers
                    }
                )

    def setup_ui(self):
        """Setup the GUI elements"""
        log.info("Setting up UI...")

        # Create liststore for drivers
        store = Gtk.ListStore(bool, str, str)  # selected, name, package

        for driver in self.detected_drivers:
            store.append(
                [
                    driver["selected"],
                    driver["name"],
                    driver["package"],
                ]
            )

        # Create treeview
        self.driver_view = self.builder.get_object("driverTreeView")
        if self.driver_view:
            self.driver_view.set_model(store)
            # Add columns...

    def apply(self):
        """Apply the selected driver installations"""
        log.info("Applying driver selections...")

        self.selected_drivers = []
        if self.driver_view and self.driver_view.get_model():
            for row in self.driver_view.get_model():
                if row[0]:  # If selected
                    self.selected_drivers.append(row[2])  # package name

        # Store in kickstart data
        self.data.addons.hardwareDetection = {
            "drivers": self.selected_drivers,
            "inventory": self.inventory,
        }

        log.info(f"Selected drivers: {self.selected_drivers}")

    @property
    def ready(self):
        """Return True when spoke is ready"""
        return True

    @property
    def completed(self):
        """Return True when spoke is completed"""
        return len(self.detected_drivers) >= 0  # Always allow proceeding

    @property
    def mandatory(self):
        """Return True if this spoke is mandatory"""
        return False

    @property
    def status(self):
        """Return the current status message"""
        if not self.detected_drivers:
            return "No special drivers detected"
        return f"Detected {len(self.detected_drivers)} driver(s)"
