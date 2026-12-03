# bevy_drm_vk

Support [Linux DRM/KMS](https://en.wikipedia.org/wiki/Direct_Rendering_Manager) in Bevy.

The support KMS/DRM via raw-window-handle [RawDisplayHandle::Drm](https://docs.rs/raw-window-handle/latest/raw_window_handle/enum.RawDisplayHandle.html#variant.Drm)
and [RawWindowHandle::Drm](https://docs.rs/raw-window-handle/latest/raw_window_handle/enum.RawWindowHandle.html#variant.Drm)

Requires Vulkan backend that supports `VK_EXT_acquire_drm_display`. Not many drivers do.

It works on a Samsung Chromebook converted to Ubuntu.
```
$ sudo target/release/examples/demo /dev/dri/card1
2026-11-30T20:52:14.308729Z  INFO bevy_diagnostic::system_information_diagnostics_plugin::internal: SystemInfo { os: "Linux (Ubuntu 26.04)", kernel: "7.0.0-44-generic", cpu: "Intel(R) Celeron(R) N4000 CPU @ 1.10GHz", core_count: "2", memory: "3.4 GiB" }
2026-11-30T20:52:15.266710Z  INFO bevy_render::renderer: AdapterInfo { name: "Intel(R) UHD Graphics 600 (GLK 2)", vendor: 32902, device: 12677, device_type: IntegratedGpu, device_pci_bus_id: "0000:00:02.0", driver: "Intel open-source Mesa driver", driver_info: "Mesa 26.0.8-1ubuntu0.3", backend: Vulkan, subgroup_min_size: 8, subgroup_max_size: 32, transient_saves_memory: Some(false), limit_bucket: None }
2026-11-30T20:52:15.949239Z  INFO bevy_pbr::cluster: GPU clustering is supported on this device.
2026-11-30T20:52:15.949330Z  INFO bevy_render::batching::gpu_preprocessing: GPU preprocessing is fully supported on this device.
```

R36S running [arkos4clone](https://github.com/lcdyk0517/arkos4clone) (dArkOS with 5.10 kernel) fails:
```
ark@r36s:~$ sudo ./demo
2026-12-01T19:40:40.615078Z  INFO bevy_diagnostic::system_information_diagnostics_plugin::internal: SystemInfo { os: "Linux (Debian GNU/Linux 13)", kernel: "5.10.252-arkos4clone", cpu: "Cortex-A35", core_count: "4", memory: "0.9 GiB" }
arm_release_ver: g29p1-12eac0, rk_so_ver: 5
2026-12-01T19:40:40.685769Z  INFO bevy_render::renderer: AdapterInfo { name: "Mali-G31", vendor: 5045, device: 1888681984, device_type: IntegratedGpu, device_pci_bus_id: "", driver: "Mali-G31", driver_info: "v1.g29p1-12eac0.d033ab2a431b2d440b7c941a0e8e1ffa", backend: Vulkan, subgroup_min_size: 4, subgroup_max_size: 4, transient_saves_memory: Some(true), limit_bucket: None }
arm_release_ver: g29p1-12eac0, rk_so_ver: 5
2026-12-01T19:40:41.229721Z  INFO gilrs_core::platform::platform::gamepad: Gamepad /dev/input/event2 (GO-Super Gamepad) connected.
2026-12-01T19:40:41.260978Z  INFO bevy_pbr::cluster: GPU clustering is supported on this device.
2026-12-01T19:40:41.261424Z  INFO bevy_render::batching::gpu_preprocessing: GPU preprocessing is fully supported on this device.
2026-12-01T19:40:41.288374Z  INFO bevy_input::gamepad: Gamepad 417v0 connected.

thread 'main' (5115) panicked at /usr/local/cargo/registry/src/index.crates.io-1949cf8c6b5b557f/bevy_render-0.20.1/src/view/window/mod.rs:395:22:
Failed to create wgpu surface: CreateSurfaceError { inner: Hal(FailedToCreateSurfaceForAnyBackend({Vulkan: InstanceError { message: "Vulkan driver does not support VK_EXT_acquire_drm_display", source: None }})) }
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
```
