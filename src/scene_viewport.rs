use bevy::{
    asset::RenderAssetUsages,
    camera::RenderTarget,
    input::mouse::MouseScrollUnit,
    prelude::*,
    render::render_resource::{TextureDimension, TextureFormat, TextureUsages},
    ui::widget::ViewportNode,
};
use bevy_creator_widgets::core::CreatorInternal;

#[derive(Component)]
pub struct SceneViewportPanelMarker;

pub struct SceneViewportPlugin;

impl Plugin for SceneViewportPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<ActiveViewport>();
        app.init_resource::<SceneViewportBootstrapped>();
        app.init_resource::<ViewportInputSettings>();

        app.add_observer(spawn_scene_viewport_panel);
        app.add_systems(Update, handle_viewport_camera_input);
    }
}

#[derive(Component)]
struct ViewportSurface {
    camera: Entity,
    focus: Vec3,
    yaw: f32,
    pitch: f32,
    distance: f32,
    orbit_velocity: Vec2,
    pan_velocity: Vec3,
    zoom_velocity: f32,
}

#[derive(Resource, Default)]
struct ActiveViewport {
    entity: Option<Entity>,
}

#[derive(Resource, Default)]
struct SceneViewportBootstrapped(bool);

#[derive(Resource)]
/// 场景视口输入参数
///
/// 统一控制旋转, 平移, 缩放与惯性手感.
struct ViewportInputSettings {
    /// 旋转灵敏度
    orbit_sensitivity: f32,
    /// 缩放灵敏度
    zoom_sensitivity: f32,
    /// 平移灵敏度
    pan_sensitivity: f32,
    /// 平移速度注入倍率
    pan_velocity_gain: f32,
    /// 最小平移速度基准
    min_pan_speed: f32,
    /// 惯性阻尼
    damping: f32,
    /// 是否反转水平旋转方向
    invert_orbit_x: bool,
    /// 是否反转垂直旋转方向
    invert_orbit_y: bool,
}

impl Default for ViewportInputSettings {
    fn default() -> Self {
        Self {
            orbit_sensitivity: 0.016,
            zoom_sensitivity: 0.45,
            pan_sensitivity: 0.014,
            pan_velocity_gain: 11.0,
            min_pan_speed: 0.8,
            damping: 14.5,
            invert_orbit_x: true,
            invert_orbit_y: true,
        }
    }
}

fn spawn_scene_viewport_panel(
    trigger: On<Add, SceneViewportPanelMarker>,
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut bootstrapped: ResMut<SceneViewportBootstrapped>,
) {
    if !bootstrapped.0 {
        create_viewport_demo_scene(&mut commands, &mut meshes, &mut materials);
        bootstrapped.0 = true;
    }

    let image_handle = images.add(create_viewport_render_target());
    let initial_translation = Vec3::new(5.5, 4.0, 5.5);
    let initial_focus = Vec3::ZERO;
    let (initial_yaw, initial_pitch, initial_distance) =
        derive_orbit_from_camera(initial_translation, initial_focus);

    let camera = commands
        .spawn((
            CreatorInternal,
            Camera3d::default(),
            Camera {
                order: -1,
                ..default()
            },
            RenderTarget::Image(image_handle.into()),
            Transform::from_translation(initial_translation).looking_at(initial_focus, Vec3::Y),
        ))
        .id();

    commands.entity(trigger.entity).with_children(|parent| {
        parent
            .spawn((
                CreatorInternal,
                Node {
                    width: percent(100),
                    height: percent(100),
                    ..default()
                },
                ViewportNode::new(camera),
                ViewportSurface {
                    camera,
                    focus: initial_focus,
                    yaw: initial_yaw,
                    pitch: initial_pitch,
                    distance: initial_distance,
                    orbit_velocity: Vec2::ZERO,
                    pan_velocity: Vec3::ZERO,
                    zoom_velocity: 0.0,
                },
            ))
            .observe(set_active_viewport)
            .observe(set_active_viewport_on_over)
            .observe(orbit_active_viewport)
            .observe(handle_trackpad_scroll);
    }); // Scene Viewport 面板内容
}

fn create_viewport_render_target() -> Image {
    let mut image = Image::new_uninit(
        default(),
        TextureDimension::D2,
        TextureFormat::Bgra8UnormSrgb,
        RenderAssetUsages::all(),
    );
    image.texture_descriptor.usage =
        TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST | TextureUsages::RENDER_ATTACHMENT;
    image
}

fn create_viewport_demo_scene(
    commands: &mut Commands,
    meshes: &mut ResMut<Assets<Mesh>>,
    materials: &mut ResMut<Assets<StandardMaterial>>,
) {
    commands.spawn((
        CreatorInternal,
        PointLight {
            intensity: 1_200_000.0,
            shadows_enabled: true,
            range: 100.0,
            ..default()
        },
        Transform::from_xyz(8.0, 12.0, 8.0),
    ));

    commands.spawn((
        CreatorInternal,
        Mesh3d(meshes.add(Plane3d::default().mesh().size(20.0, 20.0))),
        MeshMaterial3d(materials.add(Color::srgb(0.2, 0.24, 0.28))),
    ));

    commands.spawn((
        CreatorInternal,
        Mesh3d(meshes.add(Cuboid::new(1.6, 1.6, 1.6))),
        MeshMaterial3d(materials.add(Color::srgb(0.7, 0.72, 0.78))),
        Transform::from_xyz(0.0, 0.8, 0.0),
    ));
}

fn set_active_viewport(
    trigger: On<Pointer<Press>>,
    mut active_viewport: ResMut<ActiveViewport>,
    surfaces: Query<(), With<ViewportSurface>>,
) {
    if surfaces.get(trigger.entity).is_ok() {
        active_viewport.entity = Some(trigger.entity);
    }
}

fn set_active_viewport_on_over(
    trigger: On<Pointer<Over>>,
    mut active_viewport: ResMut<ActiveViewport>,
    surfaces: Query<(), With<ViewportSurface>>,
) {
    if surfaces.get(trigger.entity).is_ok() {
        active_viewport.entity = Some(trigger.entity);
    }
}

fn orbit_active_viewport(
    trigger: On<Pointer<Drag>>,
    mut surfaces: Query<&mut ViewportSurface>,
    mut transforms: Query<&mut Transform>,
    settings: Res<ViewportInputSettings>,
) {
    if !matches!(trigger.event().button, PointerButton::Secondary) {
        return;
    }

    let Ok(mut surface) = surfaces.get_mut(trigger.entity) else {
        return;
    };

    let sign_x = if settings.invert_orbit_x { 1.0 } else { -1.0 };
    let sign_y = if settings.invert_orbit_y { 1.0 } else { -1.0 };

    let orbit_delta = Vec2::new(
        trigger.event().delta.x * sign_x,
        trigger.event().delta.y * sign_y,
    ) * settings.orbit_sensitivity;

    surface.yaw += orbit_delta.x;
    surface.pitch += orbit_delta.y;
    surface.orbit_velocity = orbit_delta * 60.0;

    let Ok(mut transform) = transforms.get_mut(surface.camera) else {
        return;
    };
    update_viewport_camera_transform(&surface, &mut transform);
}

fn handle_trackpad_scroll(
    trigger: On<Pointer<Scroll>>,
    mut surfaces: Query<&mut ViewportSurface>,
    keyboard: Res<ButtonInput<KeyCode>>,
    settings: Res<ViewportInputSettings>,
) {
    let Ok(mut surface) = surfaces.get_mut(trigger.entity) else {
        return;
    };

    let scroll_scale = match trigger.event().unit {
        MouseScrollUnit::Line => 1.0,
        MouseScrollUnit::Pixel => 0.05,
    };

    let is_zoom = keyboard.any_pressed([
        KeyCode::ControlLeft,
        KeyCode::ControlRight,
        KeyCode::SuperLeft,
        KeyCode::SuperRight,
    ]);
    let is_pan = keyboard.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight]);

    if is_zoom {
        let zoom_delta = trigger.event().y * settings.zoom_sensitivity * scroll_scale;
        surface.zoom_velocity += -zoom_delta * 30.0;
        return;
    }

    if is_pan {
        let pan_speed = settings.pan_sensitivity * surface.distance.max(settings.min_pan_speed);
        let view_forward =
            Vec3::new(-surface.yaw.cos(), 0.0, -surface.yaw.sin()).normalize_or_zero();
        let view_right = Vec3::new(-view_forward.z, 0.0, view_forward.x);
        let pan_delta = (-view_right * trigger.event().x + Vec3::Y * trigger.event().y)
            * pan_speed
            * scroll_scale;
        surface.pan_velocity += pan_delta * settings.pan_velocity_gain;
        return;
    }

    let sign_x = if settings.invert_orbit_x { 1.0 } else { -1.0 };
    let sign_y = if settings.invert_orbit_y { 1.0 } else { -1.0 };

    let orbit_delta = Vec2::new(trigger.event().x * sign_x, trigger.event().y * sign_y)
        * settings.orbit_sensitivity
        * scroll_scale;

    surface.orbit_velocity += orbit_delta * 30.0;
}

fn handle_viewport_camera_input(
    time: Res<Time>,
    keyboard: Res<ButtonInput<KeyCode>>,
    active_viewport: Res<ActiveViewport>,
    mut surfaces: Query<&mut ViewportSurface>,
    mut transforms: Query<&mut Transform>,
    settings: Res<ViewportInputSettings>,
) {
    let Some(active_entity) = active_viewport.entity else {
        return;
    };

    let Ok(mut surface) = surfaces.get_mut(active_entity) else {
        return;
    };

    let dt = time.delta_secs();

    // 键盘平移 focus.
    let mut local_axis = Vec3::ZERO;
    if keyboard.pressed(KeyCode::KeyW) {
        local_axis.z += 1.0;
    }
    if keyboard.pressed(KeyCode::KeyS) {
        local_axis.z -= 1.0;
    }
    if keyboard.pressed(KeyCode::KeyA) {
        local_axis.x -= 1.0;
    }
    if keyboard.pressed(KeyCode::KeyD) {
        local_axis.x += 1.0;
    }
    if keyboard.pressed(KeyCode::KeyQ) {
        local_axis.y -= 1.0;
    }
    if keyboard.pressed(KeyCode::KeyE) {
        local_axis.y += 1.0;
    }

    if local_axis != Vec3::ZERO {
        let speed = 4.0;
        let flat_view = Vec3::new(-surface.yaw.cos(), 0.0, -surface.yaw.sin()).normalize_or_zero();
        let flat_right = Vec3::new(-flat_view.z, 0.0, flat_view.x);

        surface.focus +=
            (flat_right * local_axis.x + Vec3::Y * local_axis.y + flat_view * local_axis.z)
                * speed
                * dt;
    }

    // 旋转惯性与平移惯性, 以及缩放惯性.
    surface.yaw += surface.orbit_velocity.x * dt;
    surface.pitch += surface.orbit_velocity.y * dt;
    let pan_velocity = surface.pan_velocity;
    surface.focus += pan_velocity * dt;

    surface.distance = (surface.distance + surface.zoom_velocity * dt).clamp(1.5, 40.0);

    let drag = (-settings.damping * dt).exp();
    surface.orbit_velocity *= drag;
    surface.pan_velocity *= drag;
    surface.zoom_velocity *= drag;

    if surface.orbit_velocity.length_squared() < 1e-5 {
        surface.orbit_velocity = Vec2::ZERO;
    }
    if surface.pan_velocity.length_squared() < 1e-5 {
        surface.pan_velocity = Vec3::ZERO;
    }
    if surface.zoom_velocity.abs() < 1e-4 {
        surface.zoom_velocity = 0.0;
    }

    let Ok(mut transform) = transforms.get_mut(surface.camera) else {
        return;
    };
    update_viewport_camera_transform(&surface, &mut transform);
}

fn update_viewport_camera_transform(surface: &ViewportSurface, transform: &mut Transform) {
    let xz = surface.distance * surface.pitch.cos();
    let offset = Vec3::new(
        xz * surface.yaw.cos(),
        surface.distance * surface.pitch.sin(),
        xz * surface.yaw.sin(),
    );

    transform.translation = surface.focus + offset;
    let up = if surface.pitch.cos() >= 0.0 {
        Vec3::Y
    } else {
        -Vec3::Y
    };
    transform.look_at(surface.focus, up);
}

fn derive_orbit_from_camera(translation: Vec3, focus: Vec3) -> (f32, f32, f32) {
    let offset = translation - focus;
    let distance = offset.length().max(0.0001);
    let yaw = offset.z.atan2(offset.x);
    let pitch = (offset.y / distance).asin();
    (yaw, pitch, distance)
}
