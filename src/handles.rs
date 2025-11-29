pub use crate::bevy_prelude::*;

pub fn plugin(app: &mut App) {
    app.add_systems(PreStartup, (cube_handle, default_material));
}

#[derive(Resource)]
pub struct CubeHandle(pub Handle<Mesh>);

fn cube_handle(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>) {
    commands.insert_resource(CubeHandle(meshes.add(Cuboid::new(1., 1., 1.))));
}

#[derive(Resource)]
pub struct DefaultMaterial(pub Handle<StandardMaterial>);

fn default_material(mut commands: Commands, mut materials: ResMut<Assets<StandardMaterial>>) {
    commands.insert_resource(DefaultMaterial(materials.add(Color::srgb(1., 0., 1.))));
}
