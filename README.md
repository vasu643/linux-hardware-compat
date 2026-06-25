# Next-Generation Linux Hardware Compatibility Platform

A comprehensive Linux distribution enhancement system designed to match Windows 11's out-of-the-box hardware compatibility.

## Architecture Overview

- **hwdetectd**: Hardware detection daemon (Rust)
- **driver-policy-apply**: Driver policy engine (CLI tool)
- **oem-quirksd**: Firmware and vendor-specific quirks daemon
- **Safe-Mode & Rollback**: Btrfs snapshot recovery system
- **Installer Hooks**: Calamares/Anaconda integration

## Project Structure

```
linux-hardware-compat/
├── build/              # Build system and Docker
├── hwdetectd/          # Hardware detection daemon (Rust)
├── driver-policy/      # Driver policy engine
├── oem-quirks/         # OEM firmware quirks daemon
├── installer-hooks/    # Calamares/Anaconda hooks
├── recovery-system/    # Safe mode and rollback
└── Makefile
```

## Building

See `Makefile` for build targets and `build/docker-compose.yml` for isolated build environments.
