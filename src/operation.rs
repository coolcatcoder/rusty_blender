use bevy::{
    feathers::{
        dark_theme::create_dark_theme,
        theme::{ThemeBackgroundColor, UiTheme},
        tokens, FeathersPlugins,
    },
    input::{
        keyboard::{Key, KeyboardInput},
        ButtonState,
    },
    input_focus::tab_navigation::TabGroup,
};

pub use crate::bevy_prelude::*;

pub fn plugin(app: &mut App) {
    app.add_plugins(FeathersPlugins)
        .insert_resource(UiTheme(create_dark_theme()))
        .init_resource::<Operation>()
        .add_systems(Startup, magic)
        .add_systems(Update, (operation_ui, operation_input));
}

#[derive(Resource, Default)]
pub enum Operation {
    #[default]
    None,
    Some {
        targets: Vec<Entity>,
        fields: Vec<Field>,
        active_field: usize,
        update_ui: bool,
    },
}

pub struct Field {
    identifier: String,
    typed_decimal_point: bool,
    whole: u32,
    decimal: u32,
}

impl Operation {
    pub fn new(
        targets: impl Into<Vec<Entity>>,
        fields: impl IntoIterator<Item = impl Into<String>>,
    ) -> Self {
        let targets = targets.into();
        let fields = fields
            .into_iter()
            .map(|field| Field {
                identifier: field.into(),
                typed_decimal_point: false,
                whole: 0,
                decimal: 0,
            })
            .collect();
        Self::Some {
            targets,
            fields,
            active_field: 0,
            update_ui: true,
        }
    }
}

#[derive(Component)]
struct Ui;

fn operation_ui(
    mut operation: ResMut<Operation>,
    ui: Query<Entity, With<Ui>>,
    mut commands: Commands,
) {
    let Operation::Some {
        targets: _,
        fields,
        active_field,
        update_ui,
    } = &mut *operation
    else {
        return;
    };

    if !*update_ui {
        return;
    }
    *update_ui = false;
    info!("Updated ui.");

    let ui = ui.single().else_error("Could not get ui.")?;
    let mut ui = commands.entity(ui);

    ui.clear_children();

    for (index, field) in fields.iter().enumerate() {
        let mut text = format!("{}: {}", field.identifier.clone(), field.whole);

        if index == *active_field {
            text.insert_str(0, "> ");
        }
        if field.typed_decimal_point {
            text.push_str(&format!(".{}", field.decimal));
        }

        ui.with_child(Text::new(text));
    }
}

fn operation_input(
    mut operation: ResMut<Operation>,
    mut keyboard_input: MessageReader<KeyboardInput>,
) {
    let Operation::Some {
        targets: _,
        fields,
        active_field,
        update_ui,
    } = &mut *operation
    else {
        return;
    };

    keyboard_input.read().for_each(|keyboard_input| {
        if !matches!(keyboard_input.state, ButtonState::Released) {
            return;
        }

        let Key::Character(character) = &keyboard_input.logical_key else {
            return;
        };

        if character == "." {
            fields[*active_field].typed_decimal_point = true;
            *update_ui = true;
        }
    });
}

/// Magic.
/// Don't touch it.
/// It bites.
fn magic(mut commands: Commands) {
    // I despise bevy's ui. It doesn't make sense, and if you change a single piece, then it will break.
    let ui = commands.spawn((
        Node {
            width: percent(15),
            height: percent(30),
            align_items: AlignItems::Start,
            justify_content: JustifyContent::Start,
            display: Display::Flex,
            flex_direction: FlexDirection::Column,
            row_gap: px(10),
            ..default()
        },
        TabGroup::default(),
        ThemeBackgroundColor(tokens::WINDOW_BG),
    ));
    let ui_entity = ui.id();

    let magic = commands
        .spawn((
            Ui,
            Node {
                display: Display::Flex,
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Stretch,
                justify_content: JustifyContent::Start,
                padding: UiRect::all(px(8)),
                row_gap: px(8),
                width: percent(100),
                ..default()
            },
        ))
        .id();

    commands.entity(ui_entity).add_child(magic);
}

struct Values(Vec<f32>);
