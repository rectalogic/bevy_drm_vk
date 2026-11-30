# bevy_drm_vk

An support [Linux DRM/KMS](https://en.wikipedia.org/wiki/Direct_Rendering_Manager) in Bevy.

The support KMS/DRM via raw-window-handle [RawDisplayHandle::Drm](https://docs.rs/raw-window-handle/latest/raw_window_handle/enum.RawDisplayHandle.html#variant.Drm)
and [RawWindowHandle::Drm](https://docs.rs/raw-window-handle/latest/raw_window_handle/enum.RawWindowHandle.html#variant.Drm)

It works on a Samsung Chromebook converted to Ubuntu.

It fails in UTM/qemu.
```sh-session
$ sudo target/release/examples/demo
...
thread 'main' (13089) panicked at /usr/local/cargo/git/checkouts/bevy-50d7e162b728c6c6/543b305/crates/bevy_render/src/view/window/mod.rs:363:26:
Failed to create wgpu surface: CreateSurfaceError { inner: Hal(FailedToCreateSurfaceForAnyBackend({Vulkan: InstanceError { message: "No CRTC for drm plane", source: None }})) }
```

It fails on a Rockchip/Mali GPI R36S device running dArkOS:
```sh-session
ark@rg351mp:~$ sudo ./demo
2026-11-30T18:21:02.088779Z  INFO bevy_diagnostic::system_information_diagnostics_plugin::internal: SystemInfo { os: "Linux (Debian GNU/Linux 13)", kernel: "4.4.189", cpu: "Cortex-A35", core_count: "4", memory: "0.9 GiB" }
2026-11-30T18:21:04.430406Z  INFO bevy_render::renderer: AdapterInfo { name: "llvmpipe (LLVM 19.1.7, 128 bits)", vendor: 65541, device: 0, device_type: Cpu, device_pci_bus_id: "", driver: "llvmpipe", driver_info: "Mesa 25.0.7-2+deb13u1 (LLVM 19.1.7)", backend: Vulkan, subgroup_min_size: 4, subgroup_max_size: 4, transient_saves_memory: Some(false), limit_bucket: None }
2026-11-30T18:21:04.430553Z  WARN bevy_render::renderer: The selected adapter is using a driver that only supports software rendering. This is likely to be very slow. See https://bevy.org/learn/errors/b0006/
2026-11-30T18:21:04.907195Z  INFO gilrs_core::platform::platform::gamepad: Gamepad /dev/input/event2 (GO-Super Gamepad) connected.
2026-11-30T18:21:04.938848Z  INFO bevy_pbr::cluster: GPU clustering is supported on this device.
2026-11-30T18:21:04.939157Z  INFO bevy_render::batching::gpu_preprocessing: GPU preprocessing is fully supported on this device.
2026-11-30T18:21:04.961276Z  INFO bevy_input::gamepad: Gamepad 415v0 connected.
2026-11-30T18:21:05.045302Z  INFO bevy_window::system: No windows are open, exiting
```
