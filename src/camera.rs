pub use crate::bevy_prelude::*;

pub fn plugin(app: &mut App) {
    app.add_systems(Startup, spawn).add_systems(Update, axis);
}

fn spawn(mut commands: Commands) {
    let h: f32 = 2.5;
    let w: f32 = 3.0;

    // Designed by the wondrous gibimicro!
    // https://www.desmos.com/calculator/ytzzv3kpca
    let z = (h + w * (1.0 + (2.0_f32.sqrt()))) / 2.0;
    let y = (h * (1.0 + (2.0_f32.sqrt())) + w) / 2.0;

    commands.spawn((
        Transform {
            translation: Vec3::new(0., y, z),
            rotation: Quat::from_euler(EulerRot::XYZ, (-45_f32).to_radians(), 0., 0.),
            ..default()
        },
        Camera3d { ..default() },
    ));
}

fn axis(mut gizmos: Gizmos) {
    gizmos.axes(Transform::default(), 10.);
}
