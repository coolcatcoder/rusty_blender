pub use crate::bevy_prelude::*;
use crate::{
    input::{Action, Actions},
    operation::Operation,
};

pub fn plugin(app: &mut App) {
    app.add_systems(Update, summon_walls);
}

#[derive(Component, Clone, Copy)]
struct Wall;

fn summon_walls(actions: Res<Actions>, mut operation: ResMut<Operation>, mut commands: Commands) {
    if !(actions.just_pressed(&Action::Walls) && matches!(*operation, Operation::None)) {
        return;
    }
    info!("Walls");

    *operation = Operation::new([commands.spawn(Wall).id(); 4], ["Thickness", "Height"]);
}
