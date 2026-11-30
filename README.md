# bevy_drm_vk

Support [Linux DRM/KMS](https://en.wikipedia.org/wiki/Direct_Rendering_Manager) in Bevy.

The support KMS/DRM via raw-window-handle [RawDisplayHandle::Drm](https://docs.rs/raw-window-handle/latest/raw_window_handle/enum.RawDisplayHandle.html#variant.Drm)
and [RawWindowHandle::Drm](https://docs.rs/raw-window-handle/latest/raw_window_handle/enum.RawWindowHandle.html#variant.Drm)

Requires Vulkan backend that supports `VK_EXT_acquire_drm_display`. Not many drivers do.

It works on a Samsung Chromebook converted to Ubuntu.
