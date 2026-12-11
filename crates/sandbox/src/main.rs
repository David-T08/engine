use std::f32::consts::PI;

use engine::prelude::*;

pub struct Spinnable;
pub struct Panel;
pub struct DebugText;

pub struct QuitDialog;
pub struct QuitYes;
pub struct QuitNo;

pub struct ButtonColors {
    background: Color,
    text: Color,
    text_hover: Color,
}

impl ButtonColors {
    fn new(background: Color) -> Self {
        Self {
            background,
            text: Color::WHITE,
            text_hover: Color::hex("#ffcc00").unwrap(),
        }
    }
}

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
            sensitivity,
            yaw: 0.0,
            pitch: 0.0,
        }
    }
}

const HIDDEN: UDim2 = UDim2::from_offset(-100_000.0, 0.0);

fn main() {
    engine::App::builder()
        .title("float:aa")
        .startup(startup)
        .update(handle_camera_input)
        .update(spin_spinnables)
        .update(move_panel)
        .update(color_buttons)
        .update(open_quit_dialog)
        .update(handle_clicks)
        .update(update_debug_overlay)
        .run();
}

fn startup(world: &mut World) {
    world.insert_resource(ExitOnCloseRequested(false));

    spawn_scene(world);
    spawn_hud(world);
    spawn_quit_dialog(world);
    spawn_debug_overlay(world);
}

fn spawn_scene(world: &mut World) {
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
        Transform::with_position(Vec3::new(0.0, 0.0, 5.0)),
        CameraController::new(3.5, 2.75),
    ));

    world.spawn((
        Transform::with_position(Vec3::new(2.494 - 3.0, -1.252, -4.104)),
        ModelRef(suzanne),
    ));

    let spot_rotation = Quat::from_rotation_y(PI);
    let spot_center = Vec3::new(0.0, 0.108, 0.190);
    world.spawn((
        Transform {
            position: Vec3::new(3.0, 0.5, 0.0) - spot_rotation * spot_center,
            rotation: spot_rotation,
            scale: Vec3::ONE,
        },
        ModelRef(spot),
    ));

    let cube = world.resource_mut::<AssetServer>().add_mesh(Mesh::cube(1.0));

    let homer_scale = 2.5;
    let homer_center = Vec3::new(0.499, 0.576, 0.492);

    for x in -5..5 {
        let entity = world.spawn((
            Transform::with_position(Vec3::new(x as f32 * 1.5, -1.5, 0.0)),
            ModelRef(cube),
        ));

        if x == 0 {
            world.insert(entity, (Spinnable,));
            world.spawn_child(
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
            world.spawn_child(entity, (Transform::with_position(Vec3::Y * 1.5), ModelRef(cube)));
        }
    }
}

fn spawn_hud(world: &mut World) {
    let hud = world.spawn((UiRoot { order: 0 },));

    let panel = world.spawn_child(
        hud,
        (
            Panel,
            UiNode {
                position: UDim2::from_offset(150.0, 50.0),
                size: UDim2::from_offset(300.0, 200.0),
                ..Default::default()
            },
            BackgroundColor(Color::rgb_u8(30, 30, 40).with_alpha(0.85)),
        ),
    );

    world.spawn_child(
        panel,
        button(
            UDim2::from_offset(20.0, 20.0),
            UDim2::from_offset(150.0, 80.0),
            "Red",
            Color::RED,
        ),
    );

    world.spawn_child(
        panel,
        button(
            UDim2::from_offset(100.0, 60.0),
            UDim2::from_offset(150.0, 80.0),
            "Blue",
            Color::BLUE.with_alpha(0.8),
        ),
    );

    world.spawn_child(
        panel,
        (
            UiNode {
                position: UDim2::from_offset(10.0, 150.0),
                size: UDim2::from_offset(280.0, 40.0),
                ..Default::default()
            },
            Text::new("This is a longer sentence that should wrap inside the panel.")
                .with_size(14.0)
                .align_center_x(),
        ),
    );
}

fn spawn_quit_dialog(world: &mut World) {
    let root = world.spawn((UiRoot { order: 50 },));

    let dim = world.spawn_child(
        root,
        (
            QuitDialog,
            UiNode {
                position: HIDDEN,
                size: UDim2::FULL,
                ..Default::default()
            },
            BackgroundColor(Color::BLACK.with_alpha(0.55)),
            Interaction::None,
        ),
    );

    let dialog = world.spawn_child(
        dim,
        (
            UiNode {
                position: UDim2::CENTER,
                size: UDim2::from_offset(320.0, 160.0),
                anchor_point: Vec2::splat(0.5),
            },
            BackgroundColor(Color::rgb_u8(28, 28, 36)),
        ),
    );

    world.spawn_child(
        dialog,
        (
            UiNode {
                position: UDim2::from_offset(0.0, 20.0),
                size: UDim2::new(1.0, 0.0, 0.0, 40.0),
                ..Default::default()
            },
            Text::new("Quit the game?").with_size(22.0).align_center(),
        ),
    );

    let quit = world.spawn_child(
        dialog,
        button(
            UDim2::new(0.5, -130.0, 1.0, -64.0),
            UDim2::from_offset(120.0, 44.0),
            "Quit",
            Color::rgb_u8(190, 50, 50),
        ),
    );
    world.insert(quit, (QuitYes,));

    let cancel = world.spawn_child(
        dialog,
        button(
            UDim2::new(0.5, 10.0, 1.0, -64.0),
            UDim2::from_offset(120.0, 44.0),
            "Cancel",
            Color::rgb_u8(70, 70, 85),
        ),
    );
    world.insert(cancel, (QuitNo,));
}

fn spawn_debug_overlay(world: &mut World) {
    let root = world.spawn((UiRoot { order: 100 },));

    let bar = world.spawn_child(
        root,
        (
            UiNode {
                position: UDim2::new(0.0, 0.0, 1.0, -24.0),
                size: UDim2::new(1.0, 0.0, 0.0, 24.0),
                ..Default::default()
            },
            BackgroundColor(Color::BLACK.with_alpha(0.6)),
        ),
    );

    world.spawn_child(
        bar,
        (
            UiNode {
                position: UDim2::from_offset(8.0, 0.0),
                size: UDim2::new(1.0, -16.0, 1.0, 0.0),
                ..Default::default()
            },
            Text::new("")
                .with_size(13.0)
                .with_color(Color::rgb_u8(200, 255, 200))
                .align_center_y(),
            DebugText,
        ),
    );
}

fn button(
    position: UDim2,
    size: UDim2,
    label: &str,
    color: Color,
) -> (UiNode, BackgroundColor, ButtonColors, Button, Text) {
    (
        UiNode {
            position,
            size,
            ..Default::default()
        },
        BackgroundColor(color),
        ButtonColors::new(color),
        Button,
        Text::new(label).with_size(20.0).align_center(),
    )
}

fn color_buttons(
    mut buttons: Query<
        With<(&Interaction, &ButtonColors, &mut BackgroundColor, Option<&mut Text>), &Button>,
    >,
) {
    for (interaction, colors, background, text) in buttons.iter() {
        let (fill, label) = match interaction {
            Interaction::Pressed => (colors.background.darken(0.35), colors.text_hover),
            Interaction::Hovered => (colors.background.darken(0.15), colors.text_hover),
            Interaction::None => (colors.background, colors.text),
        };

        background.0 = fill;
        if let Some(text) = text {
            text.color = label;
        }
    }
}

fn open_quit_dialog(
    input: Res<Input>,
    mut requests: MessageReader<WindowCloseRequested>,
    mut dialogs: Query<With<&mut UiNode, &QuitDialog>>,
) {
    let close_requested = requests.read().count() > 0;

    for node in dialogs.iter() {
        let open = node.position == UDim2::ZERO;

        if close_requested || (input.pressed(KeyCode::Escape) && !open) {
            node.position = UDim2::ZERO;
        } else if input.pressed(KeyCode::Escape) && open {
            node.position = HIDDEN;
        }
    }
}

fn handle_clicks(
    mut clicks: MessageReader<ButtonClicked>,
    mut exit: MessageWriter<AppExit>,
    mut yes: Query<With<Entity, &QuitYes>>,
    mut no: Query<With<Entity, &QuitNo>>,
    mut dialogs: Query<With<&mut UiNode, &QuitDialog>>,
) {
    for &ButtonClicked(entity) in clicks.read() {
        if yes.iter().any(|e| e == entity) {
            exit.write(AppExit::Success);
        } else if no.iter().any(|e| e == entity) {
            for node in dialogs.iter() {
                node.position = HIDDEN;
            }
        } else {
            log::info!("clicked {entity:?}");
        }
    }
}

fn handle_camera_input(
    input: Res<Input>,
    time: Res<Time>,
    mut cursor: ResMut<CursorOptions>,
    mut cameras: Query<With<(&mut Transform, &mut CameraController), &MainCamera>>,
) {
    cursor.locked = input.mouse_held(MouseButton::Right);
    let delta = time.delta();

    for (transform, controller) in cameras.iter() {
        if cursor.locked {
            const DEGREES_PER_COUNT: f32 = 0.022;
            let look = input.mouse_delta() * (controller.sensitivity * DEGREES_PER_COUNT).to_radians();
            controller.yaw -= look.x;
            controller.pitch = (controller.pitch - look.y).clamp(-1.5, 1.5);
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
    }
}

fn spin_spinnables(mut objects: Query<With<&mut Transform, &Spinnable>>, time: Res<Time>) {
    let step = Quat::from_rotation_y(2.0 * time.delta()) * Quat::from_rotation_x(1.52 * time.delta());
    for transform in objects.iter() {
        transform.rotation = (step * transform.rotation).normalize();
    }
}

fn move_panel(time: Res<Time>, mut panels: Query<With<&mut UiNode, &Panel>>) {
    let t = time.elapsed().as_secs_f32();
    for node in panels.iter() {
        node.position.x.offset = 150.0 + t.sin() * 100.0;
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
    if fps.elapsed < 1.0/60.0 {
        return;
    }

    let frames_per_second = fps.frames as f32 / fps.elapsed;
    let frame_ms = 1000.0 * fps.elapsed / fps.frames as f32;
    fps.frames = 0;
    fps.elapsed = 0.0;

    let size = window.size();
    let cursor = match input.cursor_position() {
        Some(p) => format!("{:.0},{:.0}", p.x, p.y),
        None => "-".to_string(),
    };

    let line = format!(
        "FPS {frames_per_second:.0} ({frame_ms:.2} ms)  |  draws {}  |  meshes {}  |  ui {}  |  entities {}  |  {}x{} @{:.2}x  |  cursor {cursor}",
        stats.draw_calls,
        stats.mesh_instances,
        stats.ui_instances,
        entities.iter().count(),
        size.x,
        size.y,
        window.scale_factor(),
    );

    for text in texts.iter() {
        text.content = line.clone();
    }
}