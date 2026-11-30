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
