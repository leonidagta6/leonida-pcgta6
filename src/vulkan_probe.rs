#[derive(Debug, Clone, Copy)]
pub struct HostCaps {
    pub ram_gb: u32,
    pub vram_gb: u32,
    pub vk_minor: u32,
}

pub fn check_host(caps: HostCaps) -> &'static str {
    if caps.vk_minor >= 3 && caps.ram_gb >= 32 && caps.vram_gb >= 12 {
        "READY"
    } else {
        "LIMITED"
    }
}
