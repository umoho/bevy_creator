use bevy::prelude::*;
use bevy_creator_widgets::{
    core::{CreatorInternal, CreatorTheme},
    panel::PanelContentArea,
};

pub struct PanelTypePlugin;

impl Plugin for PanelTypePlugin {
    fn build(&self, app: &mut App) {
        app.add_observer(on_add_panel_content_area);
        app.add_observer(on_add_panel_content_child_of);
        app.add_observer(on_add_hierarchy_panel);
        app.add_observer(on_add_inspector_panel);
        app.add_observer(on_add_assets_panel);
        app.add_observer(on_add_scene_viewport_panel);
    }
}

#[derive(Component, Debug, Clone)]
pub struct PanelTypeKey(pub String);

#[derive(Component)]
pub struct HierarchyPanelMarker;

#[derive(Component)]
pub struct InspectorPanelMarker;

#[derive(Component)]
pub struct AssetsPanelMarker;

#[derive(Component)]
pub struct SceneViewportPanelMarker;

fn on_add_panel_content_area(
    trigger: On<Add, PanelContentArea>,
    mut commands: Commands,
    child_ofs: Query<&ChildOf, Allow<CreatorInternal>>,
    panel_type_keys: Query<&PanelTypeKey, Allow<CreatorInternal>>,
) {
    try_route_panel_content(
        trigger.entity,
        &mut commands,
        &child_ofs,
        &panel_type_keys,
    );
}

fn on_add_panel_content_child_of(
    trigger: On<Add, ChildOf>,
    mut commands: Commands,
    child_ofs: Query<&ChildOf, Allow<CreatorInternal>>,
    panel_content_areas: Query<(), (With<PanelContentArea>, Allow<CreatorInternal>)>,
    panel_type_keys: Query<&PanelTypeKey, Allow<CreatorInternal>>,
) {
    // 仅在子实体是面板内容区域时进行 panel_type 路由.
    if panel_content_areas.get(trigger.entity).is_err() {
        return;
    }
    try_route_panel_content(
        trigger.entity,
        &mut commands,
        &child_ofs,
        &panel_type_keys,
    );
}

fn try_route_panel_content(
    content_entity: Entity,
    commands: &mut Commands,
    child_ofs: &Query<&ChildOf, Allow<CreatorInternal>>,
    panel_type_keys: &Query<&PanelTypeKey, Allow<CreatorInternal>>,
) {
    let Ok(child_of) = child_ofs.get(content_entity) else {
        return;
    };
    let parent_entity = child_of.parent();

    let Ok(panel_type_key) = panel_type_keys.get(parent_entity) else {
        return;
    };

    match panel_type_key.0.as_str() {
        "hierarchy" => {
            commands.entity(content_entity).insert(HierarchyPanelMarker);
        }
        "inspector" => {
            commands.entity(content_entity).insert(InspectorPanelMarker);
        }
        "assets" => {
            commands.entity(content_entity).insert(AssetsPanelMarker);
        }
        "scene_viewport" => {
            commands.entity(content_entity).insert(SceneViewportPanelMarker);
        }
        _ => {}
    }
}

fn on_add_hierarchy_panel(
    trigger: On<Add, HierarchyPanelMarker>,
    mut commands: Commands,
    theme: Res<CreatorTheme>,
) {
    commands.entity(trigger.entity).with_children(|parent| {
        parent.spawn((
            CreatorInternal,
            Node {
                width: percent(100),
                height: px(24),
                padding: UiRect::horizontal(px(8)),
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(theme.bg_base),
            children![(
                CreatorInternal,
                Text::new("Scene"),
                TextFont {
                    font_size: theme.font_size - 1.0,
                    ..default()
                },
                TextColor(theme.text_normal),
            )],
        )); // 层级树工具条

        parent.spawn((
            CreatorInternal,
            Node {
                width: percent(100),
                flex_grow: 1.0,
                flex_direction: FlexDirection::Column,
                padding: UiRect::axes(px(8), px(6)),
                row_gap: px(4),
                ..default()
            },
            children![
                (
                    CreatorInternal,
                    Text::new("▾ Root"),
                    TextFont {
                        font_size: theme.font_size,
                        ..default()
                    },
                    TextColor(theme.text_normal),
                ),
                (
                    CreatorInternal,
                    Text::new("  ▸ Camera"),
                    TextFont {
                        font_size: theme.font_size,
                        ..default()
                    },
                    TextColor(theme.text_normal),
                ),
                (
                    CreatorInternal,
                    Text::new("  ▸ Light"),
                    TextFont {
                        font_size: theme.font_size,
                        ..default()
                    },
                    TextColor(theme.text_normal),
                ),
            ],
        )); // 层级树内容
    }); // Hierarchy 面板内容
}

fn on_add_inspector_panel(
    trigger: On<Add, InspectorPanelMarker>,
    mut commands: Commands,
    theme: Res<CreatorTheme>,
) {
    spawn_label_placeholder(&mut commands, trigger.entity, &theme, "Inspector Placeholder");
}

fn on_add_assets_panel(
    trigger: On<Add, AssetsPanelMarker>,
    mut commands: Commands,
    theme: Res<CreatorTheme>,
) {
    spawn_label_placeholder(&mut commands, trigger.entity, &theme, "Assets Placeholder");
}

fn on_add_scene_viewport_panel(
    trigger: On<Add, SceneViewportPanelMarker>,
    mut commands: Commands,
    theme: Res<CreatorTheme>,
) {
    spawn_label_placeholder(
        &mut commands,
        trigger.entity,
        &theme,
        "Scene Viewport Placeholder",
    );
}

fn spawn_label_placeholder(
    commands: &mut Commands,
    entity: Entity,
    theme: &CreatorTheme,
    label: &str,
) {
    commands.entity(entity).with_children(|parent| {
        parent.spawn((
            CreatorInternal,
            Node {
                width: percent(100),
                height: percent(100),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            children![(
                CreatorInternal,
                Text::new(label),
                TextFont {
                    font_size: theme.font_size,
                    ..default()
                },
                TextColor(theme.text_normal),
            )],
        )); // 占位内容
    }); // 占位面板内容
}
