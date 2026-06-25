#!/bin/bash
# Installation script for hardware compatibility layer
# Run this with: sudo bash install.sh

set -e

echo "[*] Installing Linux Hardware Compatibility Layer..."

# Build all components
echo "[*] Building components..."
make build

# Create necessary directories
echo "[*] Creating system directories..."
sudo mkdir -p /var/lib/hwdetect
sudo mkdir -p /etc/hwcompat
sudo mkdir -p /usr/libexec

# Install binaries
echo "[*] Installing binaries..."
sudo install -m 755 hwdetectd/target/release/hwdetectd /usr/libexec/hwdetectd
sudo install -m 755 driver-policy/target/release/driver-policy-apply /usr/bin/driver-policy-apply
sudo install -m 755 oem-quirks/target/release/oem-quirksd /usr/libexec/oem-quirksd

# Install configuration files
echo "[*] Installing configuration files..."
sudo install -m 644 driver-policy/policies.yaml /etc/hwcompat/policies.yaml
sudo install -m 644 oem-quirks/oem-quirks.yaml /etc/hwcompat/oem-quirks.yaml

# Install systemd services
echo "[*] Installing systemd services..."
sudo install -m 644 hwdetectd/hwdetectd.service /etc/systemd/system/hwdetectd.service
sudo install -m 644 driver-policy/driver-policy-apply.service /etc/systemd/system/driver-policy-apply.service
sudo install -m 644 oem-quirks/oem-quirksd.service /etc/systemd/system/oem-quirksd.service

# Enable services
echo "[*] Enabling systemd services..."
sudo systemctl daemon-reload
sudo systemctl enable hwdetectd.service
sudo systemctl enable driver-policy-apply.service
sudo systemctl enable oem-quirksd.service

echo "[✓] Installation complete!"
echo ""
echo "Next steps:"
echo "  1. Review policy rulesets: /etc/hwcompat/policies.yaml"
echo "  2. Review OEM quirks: /etc/hwcompat/oem-quirks.yaml"
echo "  3. Reboot to start services: sudo reboot"
echo ""
echo "To manually start services:"
echo "  sudo systemctl start hwdetectd"
echo "  sudo systemctl start driver-policy-apply"
echo "  sudo systemctl start oem-quirksd"
