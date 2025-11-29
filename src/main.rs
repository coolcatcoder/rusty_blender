#![feature(try_trait_v2)]
#![allow(clippy::type_complexity)]

use crate::geometry::CuboidGeometry;
use bevy_mod_outline::OutlinePlugin;
use bevy_prelude::*;

/// The prelude for bevy, but slightly modified.
#[allow(dead_code)]
#[allow(unused_imports)]
mod bevy_prelude {
    pub use bevy::{
        ecs::{lifecycle::HookContext, world::DeferredWorld},
        prelude::*,
    };
    pub fn plugin(_: &mut App) {}
    pub fn plugins_in_modules(_: &mut App) {}
    pub use crate::error_handling::ToUnwrapResult;
    // pub use crate::gather::bindings::*;
    pub use crate::register_modules;

    #[allow(non_upper_case_globals)]
    pub const Vec3: fn(f32, f32, f32) -> Vec3 = |x, y, z| Vec3::new(x, y, z);
}

#[macro_export]
macro_rules! register_modules {
    ($($module:ident),*) => {
        pub fn plugins_in_modules(app: &mut App) {
            $(
                $module::plugin(app);
                $module::plugins_in_modules(app);
            )*
        }
    };
}

mod camera;
mod error_handling;
mod geometry;
mod handles;
mod input;
mod operation;
mod selection;
mod walls;

register_modules!(handles, camera, selection, geometry, input, walls, operation);

fn main() {
    App::new()
        .add_plugins((
            DefaultPlugins,
            plugins_in_modules,
            MeshPickingPlugin,
            OutlinePlugin,
        ))
        .add_systems(Startup, start)
        .run();
}

fn start(mut commands: Commands) {
    commands.spawn((CuboidGeometry, Transform::from_scale(Vec3(1., 1., 1.))));
    commands.spawn((CuboidGeometry, Transform::from_translation(Vec3(1., 2., 1.))));
}
