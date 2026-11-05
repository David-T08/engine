use engine::prelude::*;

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

    fn update_camera(&self, camera: &mut Camera) {
        let forward = camera.target - camera.eye;
        let forward_norm = forward.normalize();
        let forward_mag = forward.length();

        if self.is_forward_pressed && forward_mag > self.speed {
            camera.eye += forward_norm * self.speed;
        }
        if self.is_backward_pressed {
            camera.eye -= forward_norm * self.speed;
        }

        let right = forward_norm.cross(camera.up);

        let forward = camera.target - camera.eye;
        let forward_mag = forward.length();

        if self.is_right_pressed {
            camera.eye = camera.target - (forward + right * self.speed).normalize() * forward_mag;
        }
        if self.is_left_pressed {
            camera.eye = camera.target - (forward - right * self.speed).normalize() * forward_mag;
        }
    }
}

fn main() {
    let mut world = World::new();
    world.insert_resource(CameraController::new(0.002));
    world.insert_resource(Camera::new(Vec3::new(0.0, 0.0, 5.0), Vec3::ZERO));
    
    engine::App::builder()
        .title("float:aa")
        .startup(setup)
        .update(handle_camera_input)
        .init_resource(CameraController::new(0.002))
        .init_resource(Camera::new(Vec3::new(0.0, 0.0, 5.0), Vec3::ZERO))
        .run();
}

fn handle_camera_input(
    input: Res<Input>,
    mut camera: ResMut<Camera>,
    mut controller: ResMut<CameraController>
) {
    for key in [KeyCode::A, KeyCode::W, KeyCode::S, KeyCode::D] {
        controller.handle_key(key, input.held(key));
    }

    controller.update_camera(&mut camera);
}

fn setup(mut commands: Commands, mut assets: ResMut<AssetServer>) {
    let suzanne = assets.load_model("assets/suzanne.obj");
    let homer = assets.load_model("assets/homer.obj");
    let spot = assets.load_model("assets/spot/spot_triangulated.obj");
    
    let _homer_scale = 2.5;
    let _homer_center = Vec3::new(0.499, 0.576, 0.492);

    let rotation = Quat::from_rotation_y(std::f32::consts::PI);
    let center = Vec3::new(0.0, 0.108, 0.190);

    commands.spawn((
        Transform {
            position: -(rotation * center),
            rotation,
            scale: Vec3::ONE,
        },
        ModelRef(spot),
    ));

    commands.spawn((
        CameraController::new(0.002),
    ));
}

// example code of what i should work towards
// 
// struct Player;
// struct Speed(f32);
// fn setup(ctx: &mut Context) {
//     let texture = ctx.assets.load_texture("player.png");

//     ctx.world.spawn((
//         Player,
//         Speed(200.0),
//         Transform::from_xy(0.0, 0.0),
//         Sprite::new(texture),
//     ));
// }

// fn move_player(ctx: &mut Context) {
//     let mut dir = Vec2::ZERO;

//     if ctx.input.held(KeyCode::W) { dir.y += 1.0; }
//     if ctx.input.held(KeyCode::S) { dir.y -= 1.0; }
//     if ctx.input.held(KeyCode::A) { dir.x -= 1.0; }
//     if ctx.input.held(KeyCode::D) { dir.x += 1.0; }

//     let dt = ctx.time.delta();

//     for (_, (transform, speed, _)) in
//         ctx.world.query_mut::<(&mut Transform, &Speed, &Player)>()
//     {
//         transform.position += dir.normalize_or_zero() * speed.0 * dt;
//     }

//     if ctx.input.pressed(KeyCode::Escape) {
//         ctx.exit();
//     }
// }
