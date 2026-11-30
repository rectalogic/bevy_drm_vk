use std::{
    sync::{Arc, Mutex},
    time::Duration,
};

use bevy::{
    app::{PluginGroupBuilder, ScheduleRunnerPlugin},
    prelude::*,
    render::{
        RenderPlugin,
        settings::{Backends, WgpuSettings},
    },
    window::{
        PrimaryWindow, RawHandleWrapper, RawHandleWrapperHolder, WindowResolution, WindowWrapper,
    },
};

use crate::{
    drm::{Card, DrmWrapper},
    system::despawn_windows,
};

mod drm;
mod system;

pub struct DrmPlugin {
    card: Arc<Card>,
}

impl DrmPlugin {
    pub fn new(card_path: Option<&str>) -> Self {
        // Prior to Mesa 26.1 with this fix, we need to pre-initialize the card
        // https://gitlab.freedesktop.org/mesa/mesa/-/commit/870e233ca55a8ffe1ef10abc1edaa2d5bda78ed3
        Self {
            card: Arc::new(Card::open(card_path).expect("card path")),
        }
    }

    pub fn configure(self, plugins: DefaultPlugins) -> PluginGroupBuilder {
        plugins
            .set(WindowPlugin {
                // Prevents WindowPlugin::build from inserting RawHandleWrapperHolder which creates a surface in bevy_render::renderer::initialize_renderer from RenderPlugin::build
                primary_window: None,
                ..default()
            })
            .set(RenderPlugin {
                render_creation: WgpuSettings {
                    backends: Some(Backends::VULKAN),
                    ..default()
                }
                .into(),
                ..default()
            })
            .add(self)
    }
}

impl Plugin for DrmPlugin {
    fn build(&self, app: &mut App) {
        let drm = drm::Drm::new(self.card.clone()).expect("DRM initialized");
        let (width, height) = drm.mode().size();
        let frame_duration = Duration::from_secs_f64(1.0 / drm.mode().vrefresh() as f64);
        let drm_wrapper = DrmWrapper(Some(WindowWrapper::new(drm)));
        let raw_handle_wrapper = RawHandleWrapper::new(drm_wrapper.0.as_ref().unwrap()).unwrap();
        let raw_handle_wrapper_holder =
            RawHandleWrapperHolder(Arc::new(Mutex::new(Some(raw_handle_wrapper.clone()))));

        app.world_mut().spawn((
            PrimaryWindow,
            Window {
                resolution: WindowResolution::new(width as u32, height as u32)
                    .with_scale_factor_override(1.0),
                ..default()
            },
            raw_handle_wrapper,
            raw_handle_wrapper_holder.clone(),
        ));

        app.add_plugins(ScheduleRunnerPlugin::run_loop(frame_duration))
            .insert_resource(drm_wrapper)
            .add_systems(Last, despawn_windows);
    }
}
