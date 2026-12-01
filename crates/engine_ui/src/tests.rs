use engine_core::prelude::*;
use engine_ecs::prelude::*;
use glam::Vec2;

use crate::layout::compute_ui_layout;
use crate::prelude::*;

fn world_with_window(scale: f32) -> World {
    let mut world = World::new();
    let mut window = Window::new();
    window.set_size(Vec2::new(800.0 * scale, 600.0 * scale));
    window.set_scale_factor(scale);
    world.insert_resource(window);
    world
}

fn node(x: f32, y: f32, w: f32, h: f32) -> (UiNode, ComputedUiNode) {
    ui(
        UDim2::from_offset(x, y),
        UDim2::from_offset(w, h),
        Vec2::ZERO,
    )
}

fn ui(position: UDim2, size: UDim2, anchor_point: Vec2) -> (UiNode, ComputedUiNode) {
    (
        UiNode {
            position,
            size,
            anchor_point,
        },
        ComputedUiNode::default(),
    )
}

fn set_window_size(world: &World, logical: Vec2) {
    let mut window = world.resource_mut::<Window>();
    let scale = window.scale_factor();
    window.set_size(logical * scale);
}

fn root(world: &mut World, order: i32) -> Entity {
    world.spawn((UiRoot { order },))
}

fn rect(world: &World, entity: Entity) -> UiRect {
    world.get::<&ComputedUiNode>(entity).unwrap().rect()
}

fn index(world: &World, entity: Entity) -> u32 {
    world.get::<&ComputedUiNode>(entity).unwrap().stack_index()
}

#[test]
fn empty_world_does_not_panic() {
    let mut world = world_with_window(1.0);
    compute_ui_layout(&mut world);
}

#[test]
fn root_child_is_positioned_from_screen_origin() {
    let mut world = world_with_window(1.0);
    let r = root(&mut world, 0);
    let panel = world.spawn_child(r, node(50.0, 40.0, 300.0, 200.0));

    compute_ui_layout(&mut world);

    assert_eq!(
        rect(&world, panel),
        UiRect::new(Vec2::new(50.0, 40.0), Vec2::new(300.0, 200.0))
    );
}

#[test]
fn nested_positions_accumulate() {
    let mut world = world_with_window(1.0);
    let r = root(&mut world, 0);
    let a = world.spawn_child(r, node(100.0, 100.0, 400.0, 400.0));
    let b = world.spawn_child(a, node(10.0, 20.0, 200.0, 200.0));
    let c = world.spawn_child(b, node(5.0, 5.0, 50.0, 50.0));

    compute_ui_layout(&mut world);

    assert_eq!(rect(&world, b).position, Vec2::new(110.0, 120.0));
    assert_eq!(rect(&world, c).position, Vec2::new(115.0, 125.0));
}

#[test]
fn size_does_not_depend_on_parent() {
    let mut world = world_with_window(1.0);
    let r = root(&mut world, 0);
    let small = world.spawn_child(r, node(0.0, 0.0, 10.0, 10.0));
    let big_child = world.spawn_child(small, node(0.0, 0.0, 500.0, 300.0));

    compute_ui_layout(&mut world);

    assert_eq!(rect(&world, big_child).size, Vec2::new(500.0, 300.0));
}

#[test]
fn stack_index_is_parent_then_children_in_order() {
    let mut world = world_with_window(1.0);
    let r = root(&mut world, 0);
    let a = world.spawn_child(r, node(0.0, 0.0, 10.0, 10.0));
    let a1 = world.spawn_child(a, node(0.0, 0.0, 10.0, 10.0));
    let a2 = world.spawn_child(a, node(0.0, 0.0, 10.0, 10.0));
    let b = world.spawn_child(r, node(0.0, 0.0, 10.0, 10.0));

    compute_ui_layout(&mut world);

    assert_eq!(index(&world, a), 0);
    assert_eq!(index(&world, a1), 1);
    assert_eq!(index(&world, a2), 2);
    assert_eq!(index(&world, b), 3);
}

#[test]
fn higher_order_root_draws_on_top() {
    let mut world = world_with_window(1.0);

    let overlay = root(&mut world, 10);
    let menu = world.spawn_child(overlay, node(0.0, 0.0, 10.0, 10.0));

    let hud = root(&mut world, 0);
    let health = world.spawn_child(hud, node(0.0, 0.0, 10.0, 10.0));
    let ammo = world.spawn_child(hud, node(0.0, 0.0, 10.0, 10.0));

    compute_ui_layout(&mut world);

    assert_eq!(index(&world, health), 0);
    assert_eq!(index(&world, ammo), 1);
    assert_eq!(index(&world, menu), 2);
}

#[test]
fn equal_order_roots_are_stable_between_frames() {
    let mut world = world_with_window(1.0);
    let mut nodes = Vec::new();
    for _ in 0..5 {
        let r = root(&mut world, 0);
        nodes.push(world.spawn_child(r, node(0.0, 0.0, 10.0, 10.0)));
    }

    compute_ui_layout(&mut world);
    let first: Vec<u32> = nodes.iter().map(|&n| index(&world, n)).collect();

    compute_ui_layout(&mut world);
    let second: Vec<u32> = nodes.iter().map(|&n| index(&world, n)).collect();

    assert_eq!(first, second);
}

#[test]
fn stack_index_restarts_each_frame() {
    let mut world = world_with_window(1.0);
    let r = root(&mut world, 0);
    let a = world.spawn_child(r, node(0.0, 0.0, 10.0, 10.0));

    compute_ui_layout(&mut world);
    compute_ui_layout(&mut world);

    assert_eq!(index(&world, a), 0);
}

#[test]
fn scale_factor_multiplies_rects() {
    let mut world = world_with_window(2.0);
    let r = root(&mut world, 0);
    let panel = world.spawn_child(r, node(10.0, 20.0, 100.0, 50.0));

    compute_ui_layout(&mut world);

    assert_eq!(
        rect(&world, panel),
        UiRect::new(Vec2::new(20.0, 40.0), Vec2::new(200.0, 100.0))
    );
}

#[test]
fn fractional_scale_is_rounded_to_whole_pixels() {
    let mut world = world_with_window(1.5);
    let r = root(&mut world, 0);
    let panel = world.spawn_child(r, node(1.0, 1.0, 3.0, 3.0));

    compute_ui_layout(&mut world);

    let computed = rect(&world, panel);
    assert_eq!(computed.position, computed.position.round());
    assert_eq!(computed.size, computed.size.round());
}

#[test]
fn rounding_keeps_neighbours_touching() {
    let mut world = world_with_window(1.5);
    let r = root(&mut world, 0);
    let left = world.spawn_child(r, node(0.0, 0.0, 1.0, 10.0));
    let right = world.spawn_child(r, node(1.0, 0.0, 1.0, 10.0));

    compute_ui_layout(&mut world);

    assert_eq!(rect(&world, left).max().x, rect(&world, right).min().x);
}

#[test]
fn moving_parent_moves_children_next_layout() {
    let mut world = world_with_window(1.0);
    let r = root(&mut world, 0);
    let panel = world.spawn_child(r, node(0.0, 0.0, 300.0, 200.0));
    let child = world.spawn_child(panel, node(10.0, 10.0, 50.0, 50.0));

    compute_ui_layout(&mut world);
    world.get_mut::<UiNode>(panel).unwrap().position = UDim2::from_offset(100.0, 0.0);
    compute_ui_layout(&mut world);

    assert_eq!(rect(&world, child).position, Vec2::new(110.0, 10.0));
}

#[test]
fn node_outside_any_root_is_not_laid_out() {
    let mut world = world_with_window(1.0);
    let orphan = world.spawn(node(50.0, 50.0, 10.0, 10.0));

    compute_ui_layout(&mut world);

    assert_eq!(rect(&world, orphan), UiRect::ZERO);
}

#[test]
fn non_ui_entity_cuts_off_its_subtree() {
    let mut world = world_with_window(1.0);
    let r = root(&mut world, 0);
    let plain = world.spawn_child(r, (Transform::IDENTITY,));
    let hidden = world.spawn_child(plain, node(50.0, 50.0, 10.0, 10.0));

    compute_ui_layout(&mut world);

    assert_eq!(rect(&world, hidden), UiRect::ZERO);
}

#[test]
fn missing_computed_node_still_lays_out_children() {
    let mut world = world_with_window(1.0);
    let r = root(&mut world, 0);
    let parent = world.spawn_child(
        r,
        (UiNode {
            position: UDim2::from_offset(30.0, 30.0),
            size: UDim2::from_offset(100.0, 100.0),
            anchor_point: Vec2::ZERO,
        },),
    );
    let child = world.spawn_child(parent, node(5.0, 5.0, 10.0, 10.0));

    compute_ui_layout(&mut world);

    assert_eq!(rect(&world, child).position, Vec2::new(35.0, 35.0));
}

#[test]
fn despawned_subtree_is_skipped() {
    let mut world = world_with_window(1.0);
    let r = root(&mut world, 0);
    let a = world.spawn_child(r, node(0.0, 0.0, 10.0, 10.0));
    let b = world.spawn_child(r, node(0.0, 0.0, 10.0, 10.0));

    world.despawn(a);
    compute_ui_layout(&mut world);

    assert_eq!(index(&world, b), 0);
}

#[test]
fn full_scale_fills_the_window() {
    let mut world = world_with_window(1.0);
    let r = root(&mut world, 0);
    let background = world.spawn_child(r, ui(UDim2::ZERO, UDim2::FULL, Vec2::ZERO));

    compute_ui_layout(&mut world);

    assert_eq!(
        rect(&world, background),
        UiRect::new(Vec2::ZERO, Vec2::new(800.0, 600.0))
    );
}

#[test]
fn scale_and_offset_combine() {
    let mut world = world_with_window(1.0);
    let r = root(&mut world, 0);
    let bar = world.spawn_child(
        r,
        ui(
            UDim2::new(0.0, 10.0, 1.0, -50.0),
            UDim2::new(1.0, -20.0, 0.0, 40.0),
            Vec2::ZERO,
        ),
    );

    compute_ui_layout(&mut world);

    assert_eq!(
        rect(&world, bar),
        UiRect::new(Vec2::new(10.0, 550.0), Vec2::new(780.0, 40.0))
    );
}

#[test]
fn anchor_center_centers_on_position() {
    let mut world = world_with_window(1.0);
    let r = root(&mut world, 0);
    let dialog = world.spawn_child(
        r,
        ui(
            UDim2::CENTER,
            UDim2::from_offset(200.0, 100.0),
            Vec2::splat(0.5),
        ),
    );

    compute_ui_layout(&mut world);

    assert_eq!(
        rect(&world, dialog),
        UiRect::new(Vec2::new(300.0, 250.0), Vec2::new(200.0, 100.0))
    );
}

#[test]
fn anchor_bottom_right_hugs_the_corner() {
    let mut world = world_with_window(1.0);
    let r = root(&mut world, 0);
    let corner = world.spawn_child(
        r,
        ui(
            UDim2::new(1.0, -10.0, 1.0, -10.0),
            UDim2::from_offset(100.0, 50.0),
            Vec2::ONE,
        ),
    );

    compute_ui_layout(&mut world);

    assert_eq!(rect(&world, corner).max(), Vec2::new(790.0, 590.0));
    assert_eq!(rect(&world, corner).size, Vec2::new(100.0, 50.0));
}

#[test]
fn anchor_does_not_affect_children_origin() {
    let mut world = world_with_window(1.0);
    let r = root(&mut world, 0);
    let dialog = world.spawn_child(
        r,
        ui(
            UDim2::CENTER,
            UDim2::from_offset(200.0, 100.0),
            Vec2::splat(0.5),
        ),
    );
    let child = world.spawn_child(dialog, node(10.0, 10.0, 20.0, 20.0));

    compute_ui_layout(&mut world);

    assert_eq!(
        rect(&world, child).position,
        rect(&world, dialog).position + Vec2::splat(10.0)
    );
}

#[test]
fn child_scale_uses_parent_resolved_size() {
    let mut world = world_with_window(1.0);
    let r = root(&mut world, 0);
    let panel = world.spawn_child(
        r,
        ui(
            UDim2::from_offset(100.0, 100.0),
            UDim2::from_scale(0.5, 0.5),
            Vec2::ZERO,
        ),
    );
    let half = world.spawn_child(
        panel,
        ui(
            UDim2::from_scale(0.5, 0.5),
            UDim2::from_scale(0.5, 0.5),
            Vec2::ZERO,
        ),
    );

    compute_ui_layout(&mut world);

    assert_eq!(
        rect(&world, panel),
        UiRect::new(Vec2::new(100.0, 100.0), Vec2::new(400.0, 300.0))
    );
    assert_eq!(
        rect(&world, half),
        UiRect::new(Vec2::new(300.0, 250.0), Vec2::new(200.0, 150.0))
    );
}

#[test]
fn window_resize_reflows_scaled_nodes() {
    let mut world = world_with_window(1.0);
    let r = root(&mut world, 0);
    let background = world.spawn_child(r, ui(UDim2::ZERO, UDim2::FULL, Vec2::ZERO));
    let fixed = world.spawn_child(r, node(0.0, 0.0, 50.0, 50.0));

    compute_ui_layout(&mut world);
    set_window_size(&world, Vec2::new(1280.0, 720.0));
    compute_ui_layout(&mut world);

    assert_eq!(rect(&world, background).size, Vec2::new(1280.0, 720.0));
    assert_eq!(rect(&world, fixed).size, Vec2::new(50.0, 50.0));
}

#[test]
fn scale_factor_applies_to_scaled_nodes() {
    let mut world = world_with_window(2.0);
    let r = root(&mut world, 0);
    let dialog = world.spawn_child(
        r,
        ui(
            UDim2::CENTER,
            UDim2::from_offset(200.0, 100.0),
            Vec2::splat(0.5),
        ),
    );

    compute_ui_layout(&mut world);

    assert_eq!(
        rect(&world, dialog),
        UiRect::new(Vec2::new(600.0, 500.0), Vec2::new(400.0, 200.0))
    );
}

mod resolve {
    use super::*;

    fn parent() -> UiRect {
        UiRect::new(Vec2::new(100.0, 50.0), Vec2::new(400.0, 200.0))
    }

    fn resolve(position: UDim2, size: UDim2, anchor_point: Vec2) -> UiRect {
        UiNode {
            position,
            size,
            anchor_point,
        }
        .resolve_rect(parent())
    }

    #[test]
    fn default_node_is_zero_at_parent_origin() {
        assert_eq!(
            UiNode::default().resolve_rect(parent()),
            UiRect::new(Vec2::new(100.0, 50.0), Vec2::ZERO)
        );
    }

    #[test]
    fn offset_only() {
        assert_eq!(
            resolve(
                UDim2::from_offset(10.0, 20.0),
                UDim2::from_offset(30.0, 40.0),
                Vec2::ZERO
            ),
            UiRect::new(Vec2::new(110.0, 70.0), Vec2::new(30.0, 40.0))
        );
    }

    #[test]
    fn scale_only() {
        assert_eq!(
            resolve(
                UDim2::from_scale(0.5, 0.5),
                UDim2::from_scale(0.25, 1.0),
                Vec2::ZERO
            ),
            UiRect::new(Vec2::new(300.0, 150.0), Vec2::new(100.0, 200.0))
        );
    }

    #[test]
    fn anchor_shifts_by_own_size_not_parent() {
        let r = resolve(UDim2::ZERO, UDim2::from_offset(40.0, 20.0), Vec2::ONE);
        assert_eq!(r.position, Vec2::new(60.0, 30.0));
    }

    #[test]
    fn negative_offset_inset() {
        assert_eq!(
            resolve(
                UDim2::from_offset(10.0, 10.0),
                UDim2::FULL - UDim2::from_offset(20.0, 20.0),
                Vec2::ZERO
            ),
            UiRect::new(Vec2::new(110.0, 60.0), Vec2::new(380.0, 180.0))
        );
    }
}

mod rect {
    use super::*;

    #[test]
    fn contains_includes_min_excludes_max() {
        let r = UiRect::new(Vec2::new(10.0, 10.0), Vec2::new(20.0, 20.0));
        assert!(r.contains(Vec2::new(10.0, 10.0)));
        assert!(r.contains(Vec2::new(29.9, 29.9)));
        assert!(!r.contains(Vec2::new(30.0, 15.0)));
        assert!(!r.contains(Vec2::new(15.0, 30.0)));
        assert!(!r.contains(Vec2::new(9.9, 15.0)));
    }

    #[test]
    fn min_max_round_trip() {
        let r = UiRect::from_min_max(Vec2::new(5.0, 6.0), Vec2::new(15.0, 26.0));
        assert_eq!(r.position, Vec2::new(5.0, 6.0));
        assert_eq!(r.size, Vec2::new(10.0, 20.0));
        assert_eq!(r.max(), Vec2::new(15.0, 26.0));
    }

    #[test]
    fn intersect_overlapping() {
        let a = UiRect::new(Vec2::ZERO, Vec2::new(10.0, 10.0));
        let b = UiRect::new(Vec2::new(5.0, 5.0), Vec2::new(10.0, 10.0));
        assert_eq!(
            a.intersect(&b),
            UiRect::new(Vec2::new(5.0, 5.0), Vec2::new(5.0, 5.0))
        );
    }

    #[test]
    fn intersect_disjoint_is_empty() {
        let a = UiRect::new(Vec2::ZERO, Vec2::new(10.0, 10.0));
        let b = UiRect::new(Vec2::new(20.0, 20.0), Vec2::new(10.0, 10.0));
        assert!(a.intersect(&b).is_empty());
    }

    #[test]
    fn center_and_offset() {
        let r = UiRect::new(Vec2::new(10.0, 10.0), Vec2::new(20.0, 40.0));
        assert_eq!(r.center(), Vec2::new(20.0, 30.0));
        assert_eq!(
            r.offset(Vec2::new(5.0, -5.0)).position,
            Vec2::new(15.0, 5.0)
        );
    }
}
