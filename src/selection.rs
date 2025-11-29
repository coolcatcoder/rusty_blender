pub use crate::bevy_prelude::*;
use crate::geometry::Geometry;
use bevy::{ecs::system::{SystemBuffer, SystemState}, gizmos::gizmos::GizmoBuffer};
use bevy_mod_outline::{AsyncSceneInheritOutline, OutlineMode, OutlineVolume};

pub fn plugin(app: &mut App) {
    app.init_resource::<FaceHover>()
        .init_resource::<Selected>()
        .add_systems(Update, (face_hover, selected_outline));
}

#[derive(Resource, Default)]
pub struct Selected(Option<(Entity, Vec3)>);

fn selected_outline(selected: Res<Selected>, transform: Query<&Transform>, mut gizmos: Gizmos) {
    let (entity, _) = selected.0.else_return()?;
    let mut transform = *transform
        .get(entity)
        .else_error("Could not get transform of selected.")?;
    transform.scale *= 1.01;

    gizmos.cuboid(transform, Color::srgb(0., 0., 1.));
}

#[derive(Component, Default)]
#[require(OutlineVolume {
    visible: false,
    width: 2.,
    colour: Color::srgb(0., 1., 0.),
}, OutlineMode, AsyncSceneInheritOutline)]
#[component(on_add = Self::on_add)]
pub struct Selectable;

impl Selectable {
    fn on_add(mut world: DeferredWorld, context: HookContext) {
        world
            .commands()
            .entity(context.entity)
            .observe(hover_start)
            .observe(hover)
            .observe(hover_stop)
            .observe(select);
        //.observe(rotate_camera);
    }
}

fn hover_start(on: On<Pointer<Over>>, mut outline_volume: Query<&mut OutlineVolume>) {
    outline_volume
        .get_mut(on.entity)
        .else_error("No OutlineMode on hovered entity.")?
        .visible = true;
}

fn hover_stop(
    on: On<Pointer<Out>>,
    mut outline_volume: Query<&mut OutlineVolume>,
    mut face_hover: ResMut<FaceHover>,
) {
    outline_volume
        .get_mut(on.entity)
        .else_error("No OutlineMode on hovered entity.")?
        .visible = false;

    let (face_hover_entity, _) = &face_hover.0.else_return()?;
    if *face_hover_entity == on.entity {
        face_hover.0 = None;
    }
}

fn hover(on: On<Pointer<Move>>, mut face_hover: ResMut<FaceHover>) {
    let normal = on.hit.normal.else_error("No normal when hovering.")?;
    //info!("{normal}");
    face_hover.0 = Some((on.entity, normal));
}

pub struct DrawOutline {
    pub entity: Entity,
    pub normal: Vec3,
}

pub struct BetterDrawOutline<'a> {
    pub entity: Entity,
    pub normal: Vec3,
    pub gizmos: &'a mut GizmoBuffer<DefaultGizmoConfigGroup, ()>
}

impl SystemInput for BetterDrawOutline<'_> {
    type Param<'i> = BetterDrawOutline<'i>;
    type Inner<'i> = BetterDrawOutline<'i>;

    fn wrap(this: Self::Inner<'_>) -> Self::Param<'_> {
        this
    }
}

#[derive(Resource, Default)]
struct FaceHover(Option<(Entity, Vec3)>);

fn face_hover(world: &mut World) {
    let (entity, normal) = world.resource::<FaceHover>().0.else_return()?;
    let geometry = world.entity(entity).get::<Geometry>().else_return()?;

    let mut gizmo_buffer = GizmoBuffer::default();

    world.run_system_with(geometry.draw_outline, (DrawOutline { entity, normal }, &mut gizmo_buffer)).else_error("Failed to run system.")?;

    let state = SystemState::<()>::new(world);
    <GizmoBuffer<DefaultGizmoConfigGroup, ()> as SystemBuffer>::apply(&mut gizmo_buffer, state.meta(), world);
}

fn select(on: On<Pointer<Click>>, mut selected: ResMut<Selected>) {
    if !matches!(on.button, PointerButton::Primary) {
        return;
    }
    selected.0 = Some((on.entity, on.hit.normal.else_error("No normal.")?));
}

// fn rotate_camera(
//     on: On<Pointer<Drag>>,
//     target: Query<&Transform, Without<CameraParent>>,
//     mut camera_parent: Query<&mut Transform, With<CameraParent>>,
//     time: Res<Time>,
// ) {
//     matches!(on.button, PointerButton::Secondary).else_return()?;

//     let mut camera_parent_transform = camera_parent
//         .single_mut()
//         .else_error("Could not find camera parent.")?;
//     let target_transform = target
//         .get(on.entity)
//         .else_error("Could not find dragged Transform.")?;

//     let degrees_per_second = 25.;
//     let rotation = on.delta * time.delta_secs() * degrees_per_second;
//     camera_parent_transform.translation = target_transform.translation;
//     camera_parent_transform.rotate_y((-rotation.x).to_radians());
//     camera_parent_transform.rotate_z((-rotation.y).to_radians());
// }
