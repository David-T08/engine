use engine::prelude::*;
use std::f32::consts::PI;
use std::time::Duration;

pub struct Spinnable;

struct CameraController {
    speed: f32,
    is_forward_pressed: bool,
    is_backward_pressed: bool,
    is_left_pressed: bool,
    is_right_pressed: bool,
}

impl CameraController {
    fn new(speed: f32) -> Self {
        Self {
            speed,
            is_forward_pressed: false,
            is_backward_pressed: false,
            is_left_pressed: false,
            is_right_pressed: false,
        }
    }

    fn handle_key(&mut self, code: KeyCode, is_pressed: bool) -> bool {
        match code {
            KeyCode::W | KeyCode::Up => {
                self.is_forward_pressed = is_pressed;
                true
            }
            KeyCode::A | KeyCode::Left => {
                self.is_left_pressed = is_pressed;
                true
            }
            KeyCode::S | KeyCode::Down => {
                self.is_backward_pressed = is_pressed;
                true
            }
            KeyCode::D | KeyCode::Right => {
                self.is_right_pressed = is_pressed;
                true
            }
            _ => false,
        }
    }

    fn update_camera(&self, camera: &mut Camera, delta: f32) {
        let forward = camera.target - camera.eye;
        let forward_norm = forward.normalize();
        let forward_mag = forward.length();

        let speed = self.speed * delta;

        if self.is_forward_pressed && forward_mag > speed {
            camera.eye += forward_norm * speed;
        }
        if self.is_backward_pressed {
            camera.eye -= forward_norm * speed;
        }

        let right = forward_norm.cross(camera.up);

        let forward = camera.target - camera.eye;
        let forward_mag = forward.length();

        if self.is_right_pressed {
            camera.eye = camera.target - (forward + right * speed).normalize() * forward_mag;
        }
        if self.is_left_pressed {
            camera.eye = camera.target - (forward - right * speed).normalize() * forward_mag;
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
        .init_resource(CameraController::new(3.5))
        .init_resource(Camera::new(Vec3::new(0.0, 0.0, 5.0), Vec3::ZERO))
        .run();
}

fn handle_camera_input(
    input: Res<Input>,
    time: Res<Time>,
    mut camera: ResMut<Camera>,
    mut controller: ResMut<CameraController>,
) {
    for key in [KeyCode::A, KeyCode::W, KeyCode::S, KeyCode::D] {
        controller.handle_key(key, input.held(key));
    }

    controller.update_camera(&mut camera, time.delta());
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
            ModelRef(cube)
        ));

        if x == 0 {
            world.insert(entity, (Spinnable,));

            let hom = world.spawn_child(entity, (
                Transform {
                    position: -homer_center * homer_scale,
                    rotation: Quat::IDENTITY,
                    scale: Vec3::splat(homer_scale),
                },
                ModelRef(homer),
            ));

            world.spawn_child(entity, (
                Transform::with_position(Vec3::Y * 1.5),
                ModelRef(cube)
            ));
        }
    }

    assert!(world.contains(cow));
}

fn spin_spinnables(mut objects: Query<With<&mut Transform, &Spinnable>>, time: Res<Time>) {
    let step = Quat::from_rotation_y(2.0 * time.delta());
    let step_2 = Quat::from_rotation_x(1.52 * time.delta());

    let step = step * step_2;

    for transform in objects.iter() {
        transform.rotation = (step * transform.rotation).normalize();
    }
}

fn print_time(time: Res<Time>, mut last_elapsed: Local<Duration>) {
    let frame = time.frame();
    let delta_now = time.delta();
    let elapsed = time.elapsed();
    log::info!(
        "frame: {frame}, delta: {delta_now}, change: {}",
        (elapsed - *last_elapsed).as_millis()
    );
    *last_elapsed = elapsed;
}
