use bevy::{ecs::system::{CachedSystemId, SystemId}, gizmos::gizmos::GizmoBuffer};

pub use crate::bevy_prelude::*;
use crate::{
    handles::{CubeHandle, DefaultMaterial},
    selection::{DrawOutline, Selectable},
};

#[derive(Component)]
pub struct Geometry<'a> {
    pub draw_outline: SystemId<(In<DrawOutline>, InMut<'a, GizmoBuffer<DefaultGizmoConfigGroup, ()>>)>,
}

#[derive(Component)]
#[require(Transform, Selectable)]
#[component(on_add = Self::on_add)]
pub struct CuboidGeometry;

impl CuboidGeometry {
    fn on_add(mut world: DeferredWorld, context: HookContext) {
        let mesh_handle = world
            .get_resource::<CubeHandle>()
            .else_error("Could not get resource CubeHandle.")?
            .0
            .clone();

        let material_handle = world
            .get_resource::<DefaultMaterial>()
            .else_error("Could not get resource DefaultMaterial.")?
            .0
            .clone();

        let geometry = Geometry {
                draw_outline: register_system_cached(&mut world, Self::draw_outline),
            };

        let mut commands = world.commands();

        commands
            .entity(context.entity)
            .insert((Mesh3d(mesh_handle), MeshMaterial3d(material_handle), geometry));
    }

    fn draw_outline((input, mut gizmos): (In<DrawOutline>, InMut<GizmoBuffer<DefaultGizmoConfigGroup, ()>>), transform: Query<&Transform>) {
        let mut transform = *transform
            .get(input.entity)
            .else_error("Could not get transform of hovered face.")?;

        let original_scale = transform.scale;

        // We want the direction that has the normal to be flat.
        transform.scale *= Vec3::ONE - input.normal.abs();

        transform.translation += original_scale * input.normal * 0.5;

        gizmos.cuboid(transform, Color::srgb(0., 0., 1.));
        gizmos.cuboid(
            Transform::from_scale(Vec3::splat(1.5)),
            Color::srgb(1., 0., 0.),
        );

        info!("ah");
    }
}

pub fn register_system_cached<I, O, M, S>(world: &mut DeferredWorld, system: S) -> SystemId<I, O>
where
    I: SystemInput + Send + 'static,
    O: Send + 'static,
    S: IntoSystem<I, O, M> + 'static,
{
    match world.get_resource::<CachedSystemId<S>>() {
        Some(cached_system) => {
            info!("Cached!");
            SystemId::from_entity(cached_system.entity)
        },
        None => {
            info!("Not cached!");
            let mut commands = world.commands();
            let system_id = commands.register_system(system);
            commands.insert_resource(CachedSystemId::<S>::new(system_id));
            system_id
        },
    }
}
