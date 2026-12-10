use std::f32::consts::PI;
use std::time::Duration;

use engine::prelude::*;

pub struct Spinnable;
pub struct Panel;
pub struct MovePanel;

pub struct ButtonColor(Color);

pub struct DebugText;
pub struct ButtonColor(Color);

#[derive(Default)]
struct FpsCounter {
    frames: u32,
    elapsed: f32,
}

struct CameraController {
    speed: f32,
    sensitivity: f32,

    yaw: f32,
    pitch: f32,
}

impl CameraController {
    fn new(speed: f32, sensitivity: f32) -> Self {
        Self {
            speed,
            yaw: 0.0,
            pitch: 0.0,

            sensitivity,
        }
    }
}

fn main() {
    engine::App::builder()
        .title("float:aa")
        .startup(mut_startup)
        .update(handle_camera_input)
        .update(spin_spinnables)
        .update(update_debug_overlay)
        .update(color_buttons)
        // .fixed_update(print_time)
        .update(move_panel)
        .run();
}

fn spawn_debug_overlay(world: &mut World) {
    let root = world.spawn((UiRoot { order: 100 },));

    let bar = world.spawn_child(root, (
        UiNode {
            position: UDim2::new(0.0, 0.0, 1.0, -24.0),
            size: UDim2::new(1.0, 0.0, 0.0, 24.0),
            ..Default::default()
        },
        BackgroundColor(Color::BLACK.with_alpha(0.6)),
    ));

    world.spawn_child(bar, (
        UiNode {
            position: UDim2::from_offset(8.0, 4.0),
            size: UDim2::new(1.0, -16.0, 1.0, -4.0),
            ..Default::default()
        },
        Text::new("").with_size(13.0).with_color(Color::rgb_u8(200, 255, 200)),
        DebugText,
    ));
}

fn color_buttons(mut buttons: Query<With<(&Interaction, &ButtonColor, &mut BackgroundColor), &Button>>) {
    for (interaction, base, background) in buttons.iter() {
        background.0 = match interaction {
            Interaction::Pressed => base.0.darken(0.35),
            Interaction::Hovered => base.0.darken(0.15),
            Interaction::None => base.0,
        };
    }
}

fn update_debug_overlay(
    time: Res<Time>,
    stats: Res<RenderStats>,
    window: Res<Window>,
    input: Res<Input>,
    mut entities: Query<Entity>,
    mut texts: Query<With<&mut Text, &DebugText>>,
    mut fps: Local<FpsCounter>,
) {
    fps.frames += 1;
    fps.elapsed += time.delta();
    if fps.elapsed < 0.25 {
        return;
    }

    let frames_per_second = fps.frames as f32 / fps.elapsed;
    let frame_ms = 1000.0 * fps.elapsed / fps.frames as f32;
    fps.frames = 0;
    fps.elapsed = 0.0;

    let entity_count = entities.iter().count();
    let size = window.size();
    let cursor = match input.cursor_position() {
        Some(p) => format!("{:.0},{:.0}", p.x, p.y),
        None => "-".to_string(),
    };

    let line = format!(
        "FPS {frames_per_second:.0} ({frame_ms:.2} ms)  |  draws {}  |  meshes {}  |  ui {}  |  entities {entity_count}  |  {}x{} @{:.2}x  |  cursor {cursor}",
        stats.draw_calls,
        stats.mesh_instances,
        stats.ui_instances,
        size.x,
        size.y,
        window.scale_factor(),
    );

    for text in texts.iter() {
        text.content = line.clone();
    }
}

fn handle_camera_input(
    input: Res<Input>,
    time: Res<Time>,
    mut cursor: ResMut<CursorOptions>,
    mut cameras: Query<With<(&mut Transform, &mut CameraController), &MainCamera>>,
) {
    if input.mouse_held(MouseButton::Right) {
        cursor.locked = true;
    } else {
        cursor.locked = false
    }

    let delta = time.delta();

    for (transform, controller) in cameras.iter() {
        if cursor.locked {
            const DEGREES_PER_COUNT: f32 = 0.022;

            let look =
                input.mouse_delta() * (controller.sensitivity * DEGREES_PER_COUNT).to_radians();
            controller.yaw -= look.x;
            controller.pitch -= look.y;

            controller.pitch = controller.pitch.clamp(-1.5, 1.5);
        }

        transform.rotation =
            Quat::from_rotation_y(controller.yaw) * Quat::from_rotation_x(controller.pitch);

        let forward = transform.rotation * Vec3::NEG_Z;
        let right = transform.rotation * Vec3::X;

        let mut movement = Vec3::ZERO;
        if input.held(KeyCode::W) {
            movement += forward;
        }
        if input.held(KeyCode::S) {
            movement -= forward;
        }
        if input.held(KeyCode::D) {
            movement += right;
        }
        if input.held(KeyCode::A) {
            movement -= right;
        }

        transform.position += movement.normalize_or_zero() * controller.speed * delta;
        controller.last_mouse_pos = mouse_pos;
    }
}

fn mut_startup(world: &mut World) {
    let (suzanne, homer, spot) = {
        let mut assets = world.resource_mut::<AssetServer>();
        (
            assets.load_model("assets/suzanne.obj"),
            assets.load_model("assets/homer.obj"),
            assets.load_model("assets/spot/spot_triangulated.obj"),
        )
    };

    world.spawn((
        MainCamera,
        Camera::default(),
        Transform::IDENTITY,
        CameraController::new(3.5, 2.75),
    ));

    world.spawn((
        Transform {
            position: Vec3::new(2.494 - 3.0, -1.252, -4.104),
            rotation: Quat::IDENTITY,
            scale: Vec3::ONE,
        },
        ModelRef(suzanne),
    ));

    let homer_scale = 2.5;
    let homer_center = Vec3::new(0.499, 0.576, 0.492);

    let spot_rotation = Quat::from_rotation_y(PI);
    let spot_center = Vec3::new(0.0, 0.108, 0.190);
    let cow = world.spawn((
        Transform {
            position: Vec3::new(3.0, 0.0, 0.0) - spot_rotation * spot_center,
            rotation: spot_rotation,
            scale: Vec3::ONE,
        },
        ModelRef(spot),
    ));

    if let Some(transform) = world.get_mut::<Transform>(cow) {
        transform.position.y += 0.5;
    }

    let cube = {
        let mut assets = world.resource_mut::<AssetServer>();
        assets.add_mesh(Mesh::cube(1.0))
    };

    for x in -5..5 {
        let entity = world.spawn((
            Transform::with_position(Vec3::new(x as f32 + (0.5 * x as f32), -1.5, 0.0)),
            ModelRef(cube),
        ));

        if x == 0 {
            world.insert(entity, (Spinnable,));

            let _hom = world.spawn_child(
                entity,
                (
                    Transform {
                        position: -homer_center * homer_scale,
                        rotation: Quat::IDENTITY,
                        scale: Vec3::splat(homer_scale),
                    },
                    ModelRef(homer),
                ),
            );

            world.spawn_child(
                entity,
                (Transform::with_position(Vec3::Y * 1.5), ModelRef(cube)),
            );
        }
    }

    assert!(world.contains(cow));

    let hud = world.spawn((UiRoot { order: 0 },));

    let panel = world.spawn((
        Panel,
        UiNode {
            position: UDim2::from_offset(150.0, 50.0),
            size: UDim2::from_offset(300.0, 200.0),
            ..Default::default()
        },
        BackgroundColor(Color::rgb_u8(30, 30, 40).with_alpha(0.85)),
    ));
    world.set_parent(panel, hud);

    world.spawn_child(
        panel,
        (
            UiNode {
                position: UDim2::from_offset(20.0, 20.0),
                size: UDim2::from_offset(150.0, 80.0),
                ..Default::default()
            },
            BackgroundColor(Color::RED),
            ButtonColor(Color::RED),
            Button,
        ),
    );
    
    world.spawn_child(panel, (
        UiNode {
            position: UDim2::from_offset(20.0, 20.0),
            size: UDim2::from_offset(150.0, 80.0),
            ..Default::default()
        },
        BackgroundColor(Color::RED),
        ButtonColor(Color::RED),
        Button,
        Text::new("Red").with_size(24.0),
    ));

    world.spawn_child(panel, (
        UiNode {
            position: UDim2::from_offset(10.0, 150.0),
            size: UDim2::from_offset(280.0, 40.0),
            ..Default::default()
        },
        Text::new("This is a longer sentence that should wrap inside the panel.").with_size(14.0),
    ));
    
    world.spawn_child(panel, (
        UiNode {
            position: UDim2::from_offset(100.0, 60.0),
            size: UDim2::from_offset(150.0, 80.0),
            ..Default::default()
        },
        BackgroundColor(Color::BLUE.with_alpha(0.8)),
        ButtonColor(Color::BLUE.with_alpha(0.8)),
        Button,
    ));

    world.spawn_child(hud, (
        UiNode {
            position: UDim2::new(0.0, 0.0, 1.0, -40.0),
            size: UDim2::new(1.0, 0.0, 0.0, 40.0),
            ..Default::default()
        },
        BackgroundColor(Color::rgb_u8(20, 20, 25).with_alpha(0.9)),
    ));

    spawn_debug_overlay(world);
}

fn spin_spinnables(mut objects: Query<With<&mut Transform, &Spinnable>>, time: Res<Time>) {
    let step = Quat::from_rotation_y(2.0 * time.delta());
    let step_2 = Quat::from_rotation_x(1.52 * time.delta());

    let step = step * step_2;

    for transform in objects.iter() {
        transform.rotation = (step * transform.rotation).normalize();
    }
}

fn print_time(time: Res<Time>, mut last_elapsed: Local<Duration>, window: Res<Window>) {
    let frame = time.frame();
    let delta_now = time.delta();
    let elapsed = time.elapsed();
    log::info!(
        "frame: {frame}, delta: {delta_now}, change: {}\nsize: {}, scale: {}",
        (elapsed - *last_elapsed).as_millis(),
        window.size(),
        window.scale_factor()
    );
    *last_elapsed = elapsed;
}

fn move_panel(time: Res<Time>, mut panels: Query<With<&mut UiNode, &Panel>>) {
    let t = time.elapsed().as_secs_f32();
    for node in panels.iter() {
        node.position.x.offset = 150.0 + t.sin() * 100.0;
    }
}
