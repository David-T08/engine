use std::f32::consts::PI;
use std::time::Duration;

use engine::prelude::*;

pub struct Spinnable;
pub struct Panel;

struct CameraController {
    speed: f32,
    turn_speed: f32,
    yaw: f32,
    pitch: f32,
}

impl CameraController {
    fn new(speed: f32, turn_speed: f32) -> Self {
        Self {
            speed,
            turn_speed,
            yaw: 0.0,
            pitch: 0.0,
        }
    }
}

fn main() {
    engine::App::builder()
        .title("float:aa")
        .startup(mut_startup)
        .update(handle_camera_input)
        .update(spin_spinnables)
        // .fixed_update(print_time)
        .update(move_panel)
        // .init_resource(CameraController::new(3.5))
        // .init_resource(Camera::new(Vec3::new(0.0, 0.0, 5.0), Vec3::ZERO))
        .run();
}

fn handle_camera_input(
    input: Res<Input>,
    time: Res<Time>,
    mut cameras: Query<With<(&mut Transform, &mut CameraController), &MainCamera>>,
) {
    let delta = time.delta();

    for (transform, controller) in cameras.iter() {
        let turn = controller.turn_speed * delta;
        if input.held(KeyCode::Left) {
            controller.yaw += turn;
        }
        if input.held(KeyCode::Right) {
            controller.yaw -= turn;
        }
        if input.held(KeyCode::Up) {
            controller.pitch += turn;
        }
        if input.held(KeyCode::Down) {
            controller.pitch -= turn;
        }
        controller.pitch = controller.pitch.clamp(-1.5, 1.5);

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
        CameraController::new(3.5, 1.5),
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
    // world.spawn((
    //     Transform {
    //         position: -homer_center * homer_scale,
    //         rotation: Quat::IDENTITY,
    //         scale: Vec3::splat(homer_scale),
    //     },
    //     ModelRef(homer),
    // ));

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
    
    world.spawn_child(panel, (
        UiNode {
            position: UDim2::from_offset(20.0, 20.0),
            size: UDim2::from_offset(150.0, 80.0),
            ..Default::default()
        },
        BackgroundColor(Color::RED),
    ));
    
    world.spawn_child(panel, (
        UiNode {
            position: UDim2::from_offset(100.0, 60.0),
            size: UDim2::from_offset(150.0, 80.0),
            ..Default::default()
        },
        BackgroundColor(Color::BLUE.with_alpha(0.8)),
    ));
    
    world.spawn_child(hud, (
        UiNode {
            position: UDim2::new(0.0, 0.0, 1.0, -40.0),
            size: UDim2::new(1.0, 0.0, 0.0, 40.0),
            ..Default::default()
        },
        BackgroundColor(Color::rgb_u8(20, 20, 25).with_alpha(0.9)),
    ));
    
    let overlay = world.spawn((UiRoot { order: 10 },));
    world.spawn_child(overlay, (
        UiNode {
            position: UDim2::CENTER,
            size: UDim2::from_offset(100.0, 100.0),
            anchor_point: Vec2::splat(0.5),
        },
        BackgroundColor(Color::hex("#ffcc00").unwrap()),
    ));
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
