mod vulkan_probe;
use vulkan_probe::{check_host, HostCaps};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let mut caps = HostCaps { ram_gb: 32, vram_gb: 16, vk_minor: 3 };
    let mut i = 1;
    while i + 1 < args.len() {
        match args[i].as_str() {
            "--ram" => { caps.ram_gb = args[i + 1].parse().unwrap_or(32); i += 1; }
            "--vram" => { caps.vram_gb = args[i + 1].parse().unwrap_or(16); i += 1; }
            _ => {}
        }
        i += 1;
    }
    println!(
        "leonida-gta6 | vk=1.{} | ram={}GB | vram={}GB -> {}",
        caps.vk_minor, caps.ram_gb, caps.vram_gb, check_host(caps)
    );
}
