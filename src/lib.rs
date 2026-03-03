use bevy::prelude::*;

pub mod layout;
pub mod layout_data;
pub mod panels;
pub mod scene_viewport;

pub mod prelude {
    pub use super::CreatorPlugin;
    pub use super::layout::CreatorLayout;
}

pub struct CreatorPlugin;

impl Plugin for CreatorPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(bevy_creator_widgets::CreatorWidgetsPlugin);
        app.add_plugins(layout::LayoutPlugin);
        app.add_plugins(panels::PanelTypePlugin);
        app.add_plugins(scene_viewport::SceneViewportPlugin);
    }
}
