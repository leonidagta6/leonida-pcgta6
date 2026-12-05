# leonida-gta6

Architecture notes, **Vulkan** pipeline telemetry, and host readiness diagnostics for **Project Leonida**—the static recompilation and x86-64 compatibility layer lineage preceding VIctory.

> [!IMPORTANT]
> This repository contains only open-source Rust host-diagnostic utilities and Vulkan configuration templates. Zero game assets, console executables, or copyrighted files are included.

<p align="center">
<img width="759" height="404" alt="image" src="https://github.com/user-attachments/assets/4647cd37-733c-453d-858c-372b35a2940a" />
<img width="741" height="414" alt="image" src="https://github.com/user-attachments/assets/f948d2a0-6673-4efa-aa03-de72d8d4878e" />



## Static Recompilation & Vulkan Notes

| Stage | Component | Role |
| --- | --- | --- |
| **Host ABI** | `src/vulkan_probe.rs` | Validates Vulkan 1.3 extensions, descriptor indexing, and VRAM budget |
| **Memory Map** | `configs/leonida_vk.toml` | Configures split RAM/VRAM staging pools and shader-cache paths |
| **Build Runner** | `src/main.rs` | Prints pass/warn diagnostics for NVIDIA RTX and AMD RDNA GPUs |

<p align="center">
  <img width="1280" height="719" alt="images2" src="https://github.com/user-attachments/assets/49172962-e88a-43fb-b194-96e7612858fc" />


![Uploading image.png…]()


## Running the Vulkan Readiness Check (Rust)

```bash
cargo run --release -- --ram 32 --vram 16 --vk 1.3
```
![Uploading image.png…]()
