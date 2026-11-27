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

use crate::{drm::DrmWrapper, system::despawn_windows};

mod drm;
mod system;

#[derive(Default)]
pub struct DrmPlugin {
    pub card_path: Option<String>,
}

impl Plugin for DrmPlugin {
    fn build(&self, app: &mut App) {
        let drm = if let Some(ref card_path) = self.card_path {
            drm::Drm::with_card_path(card_path)
        } else {
            drm::Drm::new()
        }
        .expect("DRM should be initialized");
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
