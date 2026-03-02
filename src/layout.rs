use bevy::{color::palettes::tailwind::*, prelude::*};
use bevy_creator_widgets::{
    core::{CreatorInternal, CreatorTheme},
    panel::{CreatorPanel, ScrollableContent, ViewportContent},
};

use crate::layout_data::{
    LayoutDirectionSpec, LayoutNodeSpec, LayoutSizeSpec, LayoutValueSpec, PanelContentSpec,
    parse_layout_ron,
};
use crate::panels::PanelTypeKey;

pub struct LayoutPlugin;

impl Plugin for LayoutPlugin {
    fn build(&self, app: &mut App) {
        app.add_observer(on_add_layout);
    }
}

#[derive(Component)]
pub struct CreatorLayout;

const LAYOUT_RON_PATH: &str = "assets/layout.ron";
const DEFAULT_LAYOUT_RON: &str = include_str!("../assets/layout.ron");

fn on_add_layout(
    trigger: On<Add, CreatorLayout>,
    mut commands: Commands,
    theme: Res<CreatorTheme>,
) {
    let panel_gap_color: Color = GRAY_900.into();

    let layout_spec = load_layout_spec().unwrap_or_else(|load_err| {
        warn!("failed to load {LAYOUT_RON_PATH}, fallback to embedded default: {load_err}");
        parse_layout_ron(DEFAULT_LAYOUT_RON).unwrap_or_else(|parse_err| {
            error!("failed to parse embedded default layout: {parse_err}");
            fallback_layout_spec()
        })
    });

    spawn_layout_from_spec(
        &mut commands,
        trigger.entity,
        &layout_spec,
        &theme,
        panel_gap_color,
        true,
    );
}

fn load_layout_spec() -> Result<LayoutNodeSpec, String> {
    let source = std::fs::read_to_string(LAYOUT_RON_PATH)
        .map_err(|err| format!("read file error: {err}"))?;
    parse_layout_ron(&source).map_err(|err| format!("parse ron error: {err}"))
}

fn spawn_layout_from_spec(
    commands: &mut Commands,
    entity: Entity,
    spec: &LayoutNodeSpec,
    theme: &CreatorTheme,
    panel_gap_color: Color,
    is_root: bool,
) {
    match spec {
        LayoutNodeSpec::Container {
            direction,
            size,
            gap_px,
            padding_px,
            fill_gap_bg,
            children,
        } => {
            let mut node = Node::default();
            apply_layout_size(&mut node, size);
            node.flex_direction = match direction {
                LayoutDirectionSpec::Row => FlexDirection::Row,
                LayoutDirectionSpec::Column => FlexDirection::Column,
            };
            node.row_gap = px(*gap_px);
            node.column_gap = px(*gap_px);
            node.padding = UiRect::all(px(*padding_px));
            if is_root {
                node.width = vw(100);
                node.height = vh(100);
            }

            let mut entity_cmd = commands.entity(entity);
            entity_cmd.insert((CreatorInternal, InheritedVisibility::default(), node));
            if *fill_gap_bg || is_root {
                entity_cmd.insert(BackgroundColor(panel_gap_color));
            }

            for child in children {
                let child_entity = commands.spawn_empty().id();
                commands.entity(entity).add_child(child_entity);
                spawn_layout_from_spec(
                    commands,
                    child_entity,
                    child,
                    theme,
                    panel_gap_color,
                    false,
                );
            }
        }
        LayoutNodeSpec::Panel {
            title,
            panel_type,
            size,
            content,
        } => {
            let mut node = Node::default();
            apply_layout_size(&mut node, size);

            let mut entity_cmd = commands.entity(entity);
            entity_cmd.insert((CreatorInternal, node));
            if let Some(panel_type_key) = panel_type {
                entity_cmd.insert(PanelTypeKey(panel_type_key.clone()));
            }
            // 保证 PanelTypeKey 先于 CreatorPanel 生效, 避免 Panel observer 提前触发时拿不到 panel_type.
            entity_cmd.insert(CreatorPanel {
                title: title.clone(),
            });

            match content {
                PanelContentSpec::None => {}
                PanelContentSpec::Viewport => {
                    entity_cmd.insert(ViewportContent);
                }
                PanelContentSpec::Scrollable {
                    show_scrollbar,
                    infinite_x,
                    infinite_y,
                } => {
                    entity_cmd.insert(ScrollableContent {
                        show_scrollbar: *show_scrollbar,
                        infinite_x: *infinite_x,
                        infinite_y: *infinite_y,
                    });
                }
            }
        }
        LayoutNodeSpec::Bar {
            text,
            size,
            padding_x_px,
            margin_bottom_px,
            font_size_offset,
        } => {
            let mut node = Node::default();
            apply_layout_size(&mut node, size);
            node.align_items = AlignItems::Center;
            node.padding = UiRect::horizontal(px(*padding_x_px));
            node.margin = UiRect::bottom(px(*margin_bottom_px));

            commands.entity(entity).insert((
                CreatorInternal,
                InheritedVisibility::default(),
                node,
                BackgroundColor(panel_gap_color),
            ));

            let text_entity = commands
                .spawn((
                    CreatorInternal,
                    Text::new(text.clone()),
                    TextFont {
                        font_size: (theme.font_size + *font_size_offset).max(1.0),
                        ..default()
                    },
                    TextColor(GRAY_50.into()),
                ))
                .id();
            commands.entity(entity).add_child(text_entity);
        }
    }
}

fn apply_layout_size(node: &mut Node, size: &LayoutSizeSpec) {
    let mut flex_candidate: f32 = 0.0;

    node.width = match size.width {
        LayoutValueSpec::Auto => Val::Auto,
        LayoutValueSpec::Px(v) => px(v),
        LayoutValueSpec::Percent(v) => percent(v),
        LayoutValueSpec::Flex(v) => {
            flex_candidate = flex_candidate.max(v);
            Val::Auto
        }
    };

    node.height = match size.height {
        LayoutValueSpec::Auto => Val::Auto,
        LayoutValueSpec::Px(v) => px(v),
        LayoutValueSpec::Percent(v) => percent(v),
        LayoutValueSpec::Flex(v) => {
            flex_candidate = flex_candidate.max(v);
            Val::Auto
        }
    };

    if flex_candidate > 0.0 {
        node.flex_grow = flex_candidate;
    }
    node.flex_shrink = size.flex_shrink;
}

fn fallback_layout_spec() -> LayoutNodeSpec {
    LayoutNodeSpec::Container {
        direction: LayoutDirectionSpec::Column,
        size: LayoutSizeSpec {
            width: LayoutValueSpec::Percent(100.0),
            height: LayoutValueSpec::Percent(100.0),
            flex_shrink: 0.0,
        },
        gap_px: 0.0,
        padding_px: 0.0,
        fill_gap_bg: true,
        children: vec![
            LayoutNodeSpec::Bar {
                text: "File  Edit  View  Tools  Help".to_string(),
                size: LayoutSizeSpec {
                    width: LayoutValueSpec::Percent(100.0),
                    height: LayoutValueSpec::Px(30.0),
                    flex_shrink: 0.0,
                },
                padding_x_px: 10.0,
                margin_bottom_px: 4.0,
                font_size_offset: 0.0,
            },
            LayoutNodeSpec::Container {
                direction: LayoutDirectionSpec::Row,
                size: LayoutSizeSpec {
                    width: LayoutValueSpec::Percent(100.0),
                    height: LayoutValueSpec::Flex(1.0),
                    flex_shrink: 1.0,
                },
                gap_px: 4.0,
                padding_px: 0.0,
                fill_gap_bg: false,
                children: vec![
                    LayoutNodeSpec::Container {
                        direction: LayoutDirectionSpec::Column,
                        size: LayoutSizeSpec {
                            width: LayoutValueSpec::Flex(1.0),
                            height: LayoutValueSpec::Percent(100.0),
                            flex_shrink: 1.0,
                        },
                        gap_px: 4.0,
                        padding_px: 0.0,
                        fill_gap_bg: false,
                        children: vec![
                            LayoutNodeSpec::Container {
                                direction: LayoutDirectionSpec::Row,
                                size: LayoutSizeSpec {
                                    width: LayoutValueSpec::Percent(100.0),
                                    height: LayoutValueSpec::Flex(1.0),
                                    flex_shrink: 1.0,
                                },
                                gap_px: 4.0,
                                padding_px: 0.0,
                                fill_gap_bg: false,
                                children: vec![
                                    LayoutNodeSpec::Panel {
                                        title: "Hierarchy".to_string(),
                                        panel_type: Some("hierarchy".to_string()),
                                        size: LayoutSizeSpec {
                                            width: LayoutValueSpec::Percent(30.0),
                                            height: LayoutValueSpec::Percent(100.0),
                                            flex_shrink: 0.0,
                                        },
                                        content: PanelContentSpec::Scrollable {
                                            show_scrollbar: true,
                                            infinite_x: false,
                                            infinite_y: false,
                                        },
                                    },
                                    LayoutNodeSpec::Panel {
                                        title: "Scene Viewport".to_string(),
                                        panel_type: Some("scene_viewport".to_string()),
                                        size: LayoutSizeSpec {
                                            width: LayoutValueSpec::Flex(1.0),
                                            height: LayoutValueSpec::Percent(100.0),
                                            flex_shrink: 1.0,
                                        },
                                        content: PanelContentSpec::Viewport,
                                    },
                                ],
                            },
                            LayoutNodeSpec::Panel {
                                title: "Assets".to_string(),
                                panel_type: Some("assets".to_string()),
                                size: LayoutSizeSpec {
                                    width: LayoutValueSpec::Percent(100.0),
                                    height: LayoutValueSpec::Percent(35.0),
                                    flex_shrink: 0.0,
                                },
                                content: PanelContentSpec::Scrollable {
                                    show_scrollbar: true,
                                    infinite_x: false,
                                    infinite_y: false,
                                },
                            },
                        ],
                    },
                    LayoutNodeSpec::Panel {
                        title: "Inspector".to_string(),
                        panel_type: Some("inspector".to_string()),
                        size: LayoutSizeSpec {
                            width: LayoutValueSpec::Percent(25.0),
                            height: LayoutValueSpec::Percent(100.0),
                            flex_shrink: 0.0,
                        },
                        content: PanelContentSpec::Scrollable {
                            show_scrollbar: true,
                            infinite_x: false,
                            infinite_y: false,
                        },
                    },
                ],
            },
            LayoutNodeSpec::Bar {
                text: "Ready".to_string(),
                size: LayoutSizeSpec {
                    width: LayoutValueSpec::Percent(100.0),
                    height: LayoutValueSpec::Px(22.0),
                    flex_shrink: 0.0,
                },
                padding_x_px: 8.0,
                margin_bottom_px: 0.0,
                font_size_offset: -2.0,
            },
        ],
    }
}
