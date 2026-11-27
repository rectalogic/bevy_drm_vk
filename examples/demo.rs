use bevy::{
    color::palettes,
    prelude::*,
    render::{
        RenderPlugin,
        settings::{Backends, WgpuSettings},
    },
    winit::WinitPlugin,
};
use bevy_drm_vk::{DrmCardPlugin, DrmPlugin};

fn main() {
    let mut args = std::env::args();
    let _ = args.next();
    let card_path = args.next();
    let mut app = App::new();
    app.add_plugins((
        // Prior to Mesa 26.1 with this fix, we need DrmCardPlugin to pre-initialize the card
        // https://gitlab.freedesktop.org/mesa/mesa/-/commit/870e233ca55a8ffe1ef10abc1edaa2d5bda78ed3
        DrmCardPlugin { card_path },
        DefaultPlugins
            .set(WindowPlugin {
                // Prevents WindowPlugin::build from inserting RawHandleWrapperHolder which creates a surface in bevy_render::renderer::initialize_renderer from RenderPlugin::build
                // Must set WGPU_ADAPTER_NAME env var so we find the correct GPU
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
            .build()
            .disable::<WinitPlugin>(),
        DrmPlugin,
    ))
    .add_systems(Startup, setup);

    app.run();
}

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(1.0, 3.0, 1.0))),
        MeshMaterial3d(materials.add(Color::from(palettes::css::RED))),
    ));
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(2.0, 1.0, 1.0))),
        MeshMaterial3d(materials.add(Color::from(palettes::css::GREEN))),
        Transform::from_xyz(-1.5, 1.0, 0.0),
    ));
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(1.0, 1.0, 2.0))),
        MeshMaterial3d(materials.add(Color::from(palettes::css::MEDIUM_BLUE))),
        Transform::from_xyz(0.0, -1.0, 1.5),
    ));
    commands.spawn((PointLight::default(), Transform::from_xyz(3.0, 3.0, 2.0)));
    commands.spawn((
        Camera3d::default(),
        Transform::from_xyz(1.0, 1.0, 5.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
}
