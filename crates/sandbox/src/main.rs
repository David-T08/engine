use engine::prelude::*;


fn main() {
    engine::App::builder()
        .title("float:aa")
        // .startup(setup)
        // .update(move_player)
        .run();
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
