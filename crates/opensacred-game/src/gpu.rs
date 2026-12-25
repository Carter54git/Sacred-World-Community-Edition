//! GPU adapter selection and startup diagnostics ([`wgpu_settings`], [`GpuPlugin`]): prefers the
//! primary display GPU on multi-discrete Windows systems, honors `--gpu` and `settings.toml`'s
//! `[graphics] gpu` (with `WGPU_ADAPTER_NAME` taking precedence natively in Bevy), and logs all
//! enumerated adapters alongside the chosen [`RenderAdapterInfo`].

use std::collections::HashSet;

use bevy::prelude::*;
use bevy::render::renderer::{RenderAdapterInfo, RenderInstance};
use bevy::render::settings::{Backends, WgpuSettings};
use bevy::render::{RenderApp, RenderStartup};

/// A hardware display adapter discovered from Windows display registry entries.
#[cfg(any(windows, test))]
#[derive(Clone, Debug, PartialEq, Eq)]
struct DisplayAdapter {
    /// Human-readable adapter description (`DriverDesc`), matching wgpu's adapter name.
    name: String,
    /// Dedicated video memory in bytes (`HardwareInformation.qwMemorySize` or `MemorySize`).
    vram_bytes: u64,
    /// Whether this adapter drives the primary Windows display (`\Device\Video0`).
    primary_display: bool,
}

/// Builds Bevy's [`WgpuSettings`] for this run: uses `--gpu` when given, then `settings.toml`'s
/// `[graphics] gpu` when non-empty, and otherwise selects the preferred display GPU on Windows
/// multi-GPU systems (leaving `adapter_name` as `None` on single-GPU and non-Windows hosts; Bevy
/// always lets `WGPU_ADAPTER_NAME` override `adapter_name`).
pub fn wgpu_settings(cli_gpu: Option<&str>, settings_gpu: &str) -> WgpuSettings {
    let adapter_name = chosen_adapter_name(cli_gpu, settings_gpu, auto_preferred_adapter);
    WgpuSettings {
        adapter_name,
        ..WgpuSettings::default()
    }
}

/// Resolves the desired `adapter_name` in priority order: CLI `--gpu`, `settings.toml`
/// `[graphics] gpu`, then automatic multi-GPU selection (`auto`).
fn chosen_adapter_name(
    cli_gpu: Option<&str>,
    settings_gpu: &str,
    auto: impl FnOnce() -> Option<String>,
) -> Option<String> {
    cli_gpu
        .map(str::trim)
        .filter(|name| !name.is_empty())
        .map(str::to_owned)
        .or_else(|| {
            let trimmed = settings_gpu.trim();
            (!trimmed.is_empty()).then(|| trimmed.to_owned())
        })
        .or_else(auto)
}

/// Parses a Windows registry VRAM size stored as an 8-byte little-endian `REG_QWORD` or 4-byte
/// `REG_DWORD`/`REG_BINARY`.
#[cfg(any(windows, test))]
fn parse_vram_bytes(bytes: &[u8]) -> Option<u64> {
    if let Ok(wide) = <[u8; 8]>::try_from(bytes) {
        Some(u64::from_le_bytes(wide))
    } else if let Ok(narrow) = <[u8; 4]>::try_from(bytes) {
        Some(u64::from(u32::from_le_bytes(narrow)))
    } else {
        None
    }
}

/// Selects a preferred adapter name when multiple distinct hardware GPUs are installed, returning
/// `None` on single-GPU systems so `wgpu` uses its default selection.
///
/// On multi-discrete desktop systems (for example a display GPU paired with secondary compute
/// GPUs), prefers the primary display adapter when its dedicated VRAM is at least half of the
/// largest installed GPU's VRAM; otherwise (for example a hybrid laptop whose integrated GPU
/// drives the panel alongside a discrete GPU) prefers the adapter with the most dedicated VRAM.
#[cfg(any(windows, test))]
fn pick_multi_gpu_adapter(adapters: &[DisplayAdapter]) -> Option<String> {
    let mut unique: Vec<DisplayAdapter> = Vec::new();
    for adapter in adapters {
        let name = adapter.name.trim();
        if name.is_empty() || adapter.vram_bytes == 0 {
            continue;
        }
        if let Some(existing) = unique
            .iter_mut()
            .find(|existing| existing.name.eq_ignore_ascii_case(name))
        {
            existing.vram_bytes = existing.vram_bytes.max(adapter.vram_bytes);
            existing.primary_display |= adapter.primary_display;
        } else {
            unique.push(DisplayAdapter {
                name: name.to_owned(),
                vram_bytes: adapter.vram_bytes,
                primary_display: adapter.primary_display,
            });
        }
    }
    if unique.len() < 2 {
        return None;
    }
    let max_vram = unique.iter().map(|a| a.vram_bytes).max().unwrap_or(0);
    if let Some(primary) = unique
        .iter()
        .find(|a| a.primary_display && a.vram_bytes >= max_vram / 2)
    {
        return Some(primary.name.clone());
    }
    unique
        .into_iter()
        .max_by_key(|a| (a.vram_bytes, a.primary_display))
        .map(|a| a.name)
}

/// Automatic preferred adapter name for multi-GPU Windows systems; `None` on single-GPU systems.
#[cfg(windows)]
fn auto_preferred_adapter() -> Option<String> {
    let adapters = read_windows_display_adapters();
    pick_multi_gpu_adapter(&adapters)
}

/// Non-Windows platforms leave adapter selection to `wgpu` unless `--gpu` or `[graphics] gpu` is
/// configured.
#[cfg(not(windows))]
fn auto_preferred_adapter() -> Option<String> {
    None
}

/// Reads hardware display adapters and their dedicated VRAM from the Windows registry, marking the
/// adapter behind `\Device\Video0` as the primary display.
#[cfg(windows)]
fn read_windows_display_adapters() -> Vec<DisplayAdapter> {
    use winreg::RegKey;
    use winreg::enums::HKEY_LOCAL_MACHINE;

    let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
    let read_entry = |key: &RegKey, primary_display: bool| -> Option<DisplayAdapter> {
        let name: String = key.get_value("DriverDesc").ok()?;
        let vram_bytes = key
            .get_raw_value("HardwareInformation.qwMemorySize")
            .ok()
            .and_then(|v| parse_vram_bytes(&v.bytes))
            .or_else(|| {
                key.get_raw_value("HardwareInformation.MemorySize")
                    .ok()
                    .and_then(|v| parse_vram_bytes(&v.bytes))
            })
            .unwrap_or(0);
        Some(DisplayAdapter {
            name,
            vram_bytes,
            primary_display,
        })
    };

    let mut adapters = Vec::new();
    if let Ok(devicemap) = hklm.open_subkey("HARDWARE\\DEVICEMAP\\VIDEO")
        && let Ok(video0) = devicemap.get_value::<String, _>("\\Device\\Video0")
    {
        let prefix = "\\registry\\machine\\";
        let lower = video0.to_ascii_lowercase();
        if lower.starts_with(prefix)
            && let Some(subpath) = video0.get(prefix.len()..)
            && let Ok(key) = hklm.open_subkey(subpath)
            && let Some(adapter) = read_entry(&key, true)
        {
            adapters.push(adapter);
        }
    }

    if let Ok(class_key) = hklm.open_subkey(
        "SYSTEM\\CurrentControlSet\\Control\\Class\\{4d36e968-e325-11ce-bfc1-08002be10318}",
    ) {
        for subkey_name in class_key.enum_keys().flatten() {
            if subkey_name.len() == 4
                && subkey_name.chars().all(|c| c.is_ascii_digit())
                && let Ok(key) = class_key.open_subkey(&subkey_name)
                && let Some(adapter) = read_entry(&key, false)
            {
                adapters.push(adapter);
            }
        }
    }
    adapters
}

/// Logs all adapters enumerated by `wgpu` along with the selected adapter, and notes when multiple
/// distinct discrete GPUs are present so the user knows how to override selection.
fn log_adapters(instance: Option<Res<RenderInstance>>, chosen: Option<Res<RenderAdapterInfo>>) {
    if let Some(chosen) = chosen.as_deref() {
        info!(
            "gpu: selected {} ({:?}, {:?}, vendor 0x{:04X}, device 0x{:04X})",
            chosen.name, chosen.device_type, chosen.backend, chosen.vendor, chosen.device
        );
    }
    // The browser chooses the adapter, and its one thread cannot wait for a list of them.
    let Some(instance) = instance.filter(|_| !cfg!(target_arch = "wasm32")) else {
        return;
    };
    let adapters = bevy::tasks::block_on(instance.enumerate_adapters(Backends::all()));
    let mut discrete_devices: HashSet<(u32, u32, String)> = HashSet::new();
    for (index, adapter) in adapters.iter().enumerate() {
        let info = adapter.get_info();
        info!(
            "gpu: adapter[{index}] {} ({:?}, {:?}, vendor 0x{:04X}, device 0x{:04X})",
            info.name, info.device_type, info.backend, info.vendor, info.device
        );
        if format!("{:?}", info.device_type) == "DiscreteGpu" {
            discrete_devices.insert((info.vendor, info.device, info.name));
        }
    }
    if discrete_devices.len() >= 2 {
        info!(
            "gpu: {} discrete GPUs detected; use --gpu <NAME> or [graphics] gpu in settings.toml \
             to override adapter selection",
            discrete_devices.len()
        );
    }
}

/// Logs the enumerated and selected GPU adapters on renderer startup.
pub struct GpuPlugin;

impl Plugin for GpuPlugin {
    fn build(&self, app: &mut App) {
        if let Some(render_app) = app.get_sub_app_mut(RenderApp) {
            render_app.add_systems(RenderStartup, log_adapters);
        }
    }

    /// Leaves the division of the lights into clusters to the processor in the browser: on the GPU
    /// Bevy makes its buffers and bind groups again for each camera in each frame and reads one
    /// back, which the browser's GPU process does not keep up with, for lights the game has none
    /// of.
    fn finish(&self, app: &mut App) {
        if cfg!(target_arch = "wasm32")
            && let Some(mut settings) = app
                .world_mut()
                .get_resource_mut::<bevy::light::cluster::GlobalClusterSettings>()
        {
            settings.gpu_clustering = None;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn adapter(name: &str, vram_gb: u64, primary_display: bool) -> DisplayAdapter {
        DisplayAdapter {
            name: name.into(),
            vram_bytes: vram_gb << 30,
            primary_display,
        }
    }

    #[test]
    fn single_gpu_and_virtual_displays_return_none() {
        let single = [
            adapter("NVIDIA GeForce RTX 4080", 16, true),
            adapter("NVIDIA GeForce RTX 4080", 16, false),
            DisplayAdapter {
                name: "Meta Virtual Monitor".into(),
                vram_bytes: 0,
                primary_display: false,
            },
        ];
        assert_eq!(pick_multi_gpu_adapter(&single), None);
        assert_eq!(pick_multi_gpu_adapter(&[]), None);
    }

    #[test]
    fn multi_discrete_desktop_prefers_primary_display_gpu() {
        let workstation = [
            adapter("NVIDIA GeForce RTX 4090", 24, true),
            adapter("NVIDIA GeForce RTX 3060", 12, false),
            adapter("NVIDIA GeForce RTX 3060", 12, false),
        ];
        assert_eq!(
            pick_multi_gpu_adapter(&workstation),
            Some("NVIDIA GeForce RTX 4090".into())
        );

        // Even when a secondary compute GPU has more VRAM, a primary discrete GPU with at least
        // half the largest VRAM stays preferred to avoid cross-GPU present blits.
        let mixed = [
            adapter("NVIDIA GeForce RTX 4080", 16, true),
            adapter("NVIDIA GeForce RTX 4090", 24, false),
        ];
        assert_eq!(
            pick_multi_gpu_adapter(&mixed),
            Some("NVIDIA GeForce RTX 4080".into())
        );
    }

    #[test]
    fn hybrid_laptop_prefers_discrete_gpu_over_low_vram_igpu() {
        let laptop = [
            DisplayAdapter {
                name: "Intel(R) UHD Graphics".into(),
                vram_bytes: 128 << 20,
                primary_display: true,
            },
            adapter("NVIDIA GeForce RTX 4070 Laptop GPU", 8, false),
        ];
        assert_eq!(
            pick_multi_gpu_adapter(&laptop),
            Some("NVIDIA GeForce RTX 4070 Laptop GPU".into())
        );
    }

    #[test]
    fn adapter_name_priority_prefers_cli_then_settings_then_auto() {
        let auto = || Some("Auto GPU".into());
        assert_eq!(
            chosen_adapter_name(Some("RTX 4090"), "RTX 3060", auto),
            Some("RTX 4090".into())
        );
        assert_eq!(
            chosen_adapter_name(Some("   "), " RTX 4080 ", auto),
            Some("RTX 4080".into())
        );
        assert_eq!(chosen_adapter_name(None, "", auto), Some("Auto GPU".into()));
        assert_eq!(chosen_adapter_name(None, "  ", || None), None);
    }

    #[test]
    fn parse_vram_bytes_handles_qword_and_dword() {
        let gb16 = 16_u64 << 30;
        assert_eq!(parse_vram_bytes(&gb16.to_le_bytes()), Some(gb16));
        let mb512 = 512_u32 << 20;
        assert_eq!(
            parse_vram_bytes(&mb512.to_le_bytes()),
            Some(u64::from(mb512))
        );
        assert_eq!(parse_vram_bytes(&[1, 2]), None);
    }
}
