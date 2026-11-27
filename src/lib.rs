use std::{
    sync::{Arc, Mutex},
    time::Duration,
};

use bevy::{
    app::ScheduleRunnerPlugin,
    prelude::*,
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

#[derive(Default)]
pub struct DrmCardPlugin {
    pub card_path: Option<String>,
}

impl Plugin for DrmCardPlugin {
    fn build(&self, app: &mut App) {
        let card = if let Some(ref card_path) = self.card_path {
            drm::Card::open(card_path)
        } else {
            drm::Card::open_default()
        }
        .expect("Card should be initialized");
        app.insert_resource(card);
    }
}

#[derive(Default)]
pub struct DrmPlugin;

impl Plugin for DrmPlugin {
    fn build(&self, app: &mut App) {
        let drm = drm::Drm::new(
            app.world_mut()
                .remove_resource::<Card>()
                .expect("Card resource"),
        )
        .expect("DRM initialized");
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
