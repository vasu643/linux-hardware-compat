use lazy_static::lazy_static;
use std::collections::HashMap;
use std::fs;
use std::path::Path;

lazy_static! {
    static ref PCI_VENDORS: HashMap<&'static str, &'static str> = {
        let mut m = HashMap::new();
        m.insert("10de", "NVIDIA");
        m.insert("8086", "Intel");
        m.insert("1022", "AMD");
        m.insert("1106", "VIA");
        m.insert("1039", "SiS");
        m.insert("1054", "3Com");
        m.insert("1142", "Realtek Semiconductor");
        m.insert("10ec", "Realtek");
        m.insert("1013", "Cirrus Logic");
        m.insert("14f1", "Conexant Systems");
        m.insert("10b9", "Acer Laboratories");
        m.insert("9005", "Adaptec");
        m.insert("9004", "Adaptec");
        m
    };

    static ref PCI_DEVICES: HashMap<(&'static str, &'static str), &'static str> = {
        let mut m = HashMap::new();
        // NVIDIA GPUs
        m.insert(("10de", "1c30"), "NVIDIA GeForce RTX 2070");
        m.insert(("10de", "2189"), "NVIDIA GeForce RTX 3070");
        m.insert(("10de", "2484"), "NVIDIA GeForce RTX 4070");
        m.insert(("10de", "2782"), "NVIDIA GeForce RTX 4090");
        m.insert(("10de", "0ff2"), "NVIDIA Tegra");
        m.insert(("10de", "1180"), "NVIDIA GeForce GTX 680");
        
        // Intel GPUs
        m.insert(("8086", "0412"), "Intel HD Graphics 4000");
        m.insert(("8086", "0416"), "Intel HD Graphics 4000");
        m.insert(("8086", "0a16"), "Intel Iris Pro Graphics 6200");
        m.insert(("8086", "3185"), "Intel UHD Graphics 630");
        m.insert(("8086", "9a49"), "Intel Iris Xe Graphics");
        
        // AMD GPUs
        m.insert(("1022", "6821"), "AMD Radeon R7 370");
        m.insert(("1022", "731f"), "AMD Radeon RX 5700 XT");
        m.insert(("1022", "7480"), "AMD Radeon RX 5500 XT");
        
        // Intel Network
        m.insert(("8086", "1570"), "Intel 82576 Gigabit Network Connection");
        m.insert(("8086", "0d4c"), "Intel Ethernet Connection I217-V");
        m.insert(("8086", "1502"), "Intel 82579LM Gigabit Network Connection");
        
        // Realtek Network
        m.insert(("10ec", "8111"), "Realtek RTL8111/8168 PCI Express Gigabit Ethernet");
        m.insert(("10ec", "8129"), "Realtek RTL8129 Fast Ethernet");
        m.insert(("10ec", "8169"), "Realtek RTL8169 Gigabit Ethernet");
        
        // Realtek Audio
        m.insert(("10ec", "0861"), "Realtek ALC861 Audio Codec");
        m.insert(("10ec", "0888"), "Realtek ALC888 Audio Codec");
        m.insert(("10ec", "0269"), "Realtek ALC269 Audio Codec");
        
        m
    };
}

pub fn read_sysfs_string(path: &str) -> Result<String, Box<dyn std::error::Error>> {
    let content = fs::read_to_string(path)?
        .trim()
        .to_string();
    Ok(content)
}

pub fn get_pci_vendor_name(vendor_id: &str) -> String {
    PCI_VENDORS
        .get(vendor_id)
        .map(|s| s.to_string())
        .unwrap_or_else(|| format!("Unknown ({})", vendor_id))
}

pub fn get_pci_device_name(vendor_id: &str, device_id: &str) -> String {
    PCI_DEVICES
        .get(&(vendor_id, device_id))
        .map(|s| s.to_string())
        .unwrap_or_else(|| format!("Unknown Device ({})", device_id))
}

/// Check if a device is a known gaming/professional GPU
pub fn is_discrete_gpu(vendor_id: &str, device_id: &str, class: &str) -> bool {
    if class != "0300" && class != "0380" {
        return false;
    }
    matches!(vendor_id, "10de" | "1022") // NVIDIA or AMD
}

/// Check if a device is a known Wi-Fi adapter
pub fn is_wifi_adapter(vendor_id: &str) -> bool {
    // Common Wi-Fi vendors
    matches!(
        vendor_id,
        "8086"  // Intel
        | "10ec" // Realtek
        | "14e4" // Broadcom
        | "168c" // Atheros/QCA
    )
}

/// Check if a device is audio-related
pub fn is_audio_device(class: &str) -> bool {
    class == "0401" || class == "0403"
}
