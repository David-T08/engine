use std::sync::atomic::{AtomicU32, Ordering};

use hecs::Entity;

use crate::prelude::*;
use crate::system::System;

struct Car;
struct Wheel;
struct Bolt;

#[derive(Debug, Default)]
struct SeenParents(Vec<Entity>);

#[derive(Debug, Clone, Copy, PartialEq)]
struct Position(f32);

#[derive(Debug, Clone, Copy, PartialEq)]
struct Velocity(f32);

#[derive(Debug, PartialEq)]
struct Counter(u32);

fn run_once<M, S>(world: &mut World, system: S)
where
    S: IntoSystem<M>,
{
    let mut system = system.into_system();
    system.run(world);
    system.apply(world);
}

fn count<T: hecs::Component>(world: &World) -> usize {
    world.query::<&T>().iter().count()
}

fn build_car(world: &mut World) -> (Entity, Vec<Entity>) {
    let car = world.spawn((Car,));
    let wheels = (0..4).map(|_| world.spawn_child(car, (Wheel,))).collect();
    (car, wheels)
}

fn count_wheels_on_cars(mut cars: Query<With<&Children, &Car>>, mut out: ResMut<Counter>) {
    out.0 = cars.iter().map(|children| children.len() as u32).sum();
}

#[test]
fn system_reads_children_through_query() {
    let mut world = World::new();
    world.insert_resource(Counter(0));
    build_car(&mut world);
    build_car(&mut world);

    run_once(&mut world, count_wheels_on_cars);

    assert_eq!(*world.resource::<Counter>(), Counter(8));
}

fn record_wheel_parents(mut wheels: Query<With<&ChildOf, &Wheel>>, mut seen: ResMut<SeenParents>) {
    seen.0 = wheels.iter().map(|p| p.parent()).collect();
}

#[test]
fn system_reads_parent_through_query() {
    let mut world = World::new();
    world.insert_resource(SeenParents::default());
    let (car, _) = build_car(&mut world);

    run_once(&mut world, record_wheel_parents);

    let seen = &world.resource::<SeenParents>().0;
    assert_eq!(seen.len(), 4);
    assert!(seen.iter().all(|&p| p == car));
}

fn roots_only(
    mut roots: Query<(Entity, &Car)>,
    mut orphans: Query<&ChildOf>,
    mut out: ResMut<Counter>,
) {
    // Not a hierarchy op, just checks that ChildOf can sit beside other queries.
    out.0 = roots.iter().count() as u32 + orphans.iter().count() as u32;
}

#[test]
fn hierarchy_queries_coexist_with_other_reads() {
    let mut world = World::new();
    world.insert_resource(Counter(0));
    build_car(&mut world);

    run_once(&mut world, roots_only);

    assert_eq!(*world.resource::<Counter>(), Counter(1 + 4));
}

fn spawn_car_system(world: &mut World) {
    build_car(world);
}

fn scrap_all_cars(world: &mut World) {
    let cars: Vec<Entity> = world.query::<With<Entity, &Car>>().iter().collect();
    for car in cars {
        world.despawn_recursive(car);
    }
}

#[test]
fn exclusive_system_builds_hierarchy() {
    let mut world = World::new();

    run_once(&mut world, spawn_car_system);

    assert_eq!(count::<Car>(&world), 1);
    assert_eq!(count::<Wheel>(&world), 4);
    assert_eq!(count::<ChildOf>(&world), 4);
}

#[test]
fn schedule_builds_then_scraps_every_frame() {
    let mut world = World::new();

    let mut schedule = Schedule::new();
    schedule.add_system(Box::new(spawn_car_system.into_system()));
    schedule.add_system(Box::new(scrap_all_cars.into_system()));

    for _ in 0..3 {
        schedule.run(&mut world);
        assert_eq!(count::<Car>(&world), 0);
        assert_eq!(count::<Wheel>(&world), 0, "children must not leak");
    }
}

fn attach_bolts_to_wheels(world: &mut World) {
    let wheels: Vec<Entity> = world.query::<With<Entity, &Wheel>>().iter().collect();
    for wheel in wheels {
        world.spawn_child(wheel, (Bolt,));
    }
}

#[test]
fn schedule_builds_multi_level_hierarchy() {
    let mut world = World::new();

    let mut schedule = Schedule::new();
    schedule.add_system(Box::new(spawn_car_system.into_system()));
    schedule.add_system(Box::new(attach_bolts_to_wheels.into_system()));
    schedule.run(&mut world);

    assert_eq!(count::<Bolt>(&world), 4);

    let car = world.query::<With<Entity, &Car>>().iter().next().unwrap();
    world.despawn_recursive(car);

    assert_eq!(count::<Wheel>(&world), 0);
    assert_eq!(count::<Bolt>(&world), 0, "grandchildren despawned too");
}

fn spawn_loose_wheels(mut commands: Commands) {
    for _ in 0..4 {
        commands.spawn((Wheel,));
    }
}

fn adopt_orphan_wheels(world: &mut World) {
    let car = world.spawn((Car,));
    let orphans: Vec<Entity> = world
        .query::<With<Entity, &Wheel>>()
        .without::<&ChildOf>()
        .iter()
        .collect();
    for wheel in orphans {
        world.set_parent(wheel, car);
    }
}

#[test]
fn schedule_applies_commands_before_next_system() {
    let mut world = World::new();

    let mut schedule = Schedule::new();
    schedule.add_system(Box::new(spawn_loose_wheels.into_system()));
    schedule.add_system(Box::new(adopt_orphan_wheels.into_system()));
    schedule.run(&mut world);

    let car = world.query::<With<Entity, &Car>>().iter().next().unwrap();
    assert_eq!(
        world.get::<&Children>(car).unwrap().len(),
        4,
        "wheels from Commands must exist when the next system runs"
    );
}

#[test]
fn commands_are_not_visible_to_later_system_in_reverse_order() {
    let mut world = World::new();

    // Adopt runs first, so no wheels exist yet; spawn runs after.
    let mut schedule = Schedule::new();
    schedule.add_system(Box::new(adopt_orphan_wheels.into_system()));
    schedule.add_system(Box::new(spawn_loose_wheels.into_system()));
    schedule.run(&mut world);

    assert_eq!(count::<Wheel>(&world), 4);
    assert_eq!(count::<ChildOf>(&world), 0, "nothing to adopt yet");

    // Second frame: the car from frame 1 has no wheels, the new car
    // spawned this frame adopts the four leftovers.
    schedule.run(&mut world);
    assert_eq!(count::<ChildOf>(&world), 4);
    assert_eq!(count::<Wheel>(&world), 8);
}

#[test]
fn required_component_is_added() {
    let mut world = World::new();
    world.register_required_with::<Position, Velocity>(|| Velocity(1.0));
    let entity = world.spawn((Position(0.0),));

    world.apply_required();

    assert_eq!(*world.get::<&Velocity>(entity).unwrap(), Velocity(1.0));
}

#[test]
fn required_does_not_overwrite_existing() {
    let mut world = World::new();
    world.register_required_with::<Position, Velocity>(|| Velocity(1.0));
    let entity = world.spawn((Position(0.0), Velocity(99.0)));

    world.apply_required();

    assert_eq!(*world.get::<&Velocity>(entity).unwrap(), Velocity(99.0));
}

#[test]
fn required_ignores_entities_without_trigger() {
    let mut world = World::new();
    world.register_required_with::<Position, Velocity>(|| Velocity(1.0));
    world.spawn((Car,));

    world.apply_required();

    assert_eq!(count::<Velocity>(&world), 0);
}

#[test]
fn required_chain_resolves_regardless_of_registration_order() {
    let mut world = World::new();

    world.register_required_with::<Velocity, Counter>(|| Counter(5));
    world.register_required_with::<Position, Velocity>(|| Velocity(1.0));
    let entity = world.spawn((Position(0.0),));

    world.apply_required();

    assert!(world.get::<&Velocity>(entity).is_some());
    assert_eq!(*world.get::<&Counter>(entity).unwrap(), Counter(5));
}

#[test]
fn required_cycle_terminates() {
    let mut world = World::new();
    world.register_required_with::<Position, Velocity>(|| Velocity(0.0));
    world.register_required_with::<Velocity, Position>(|| Position(0.0));
    let a = world.spawn((Position(1.0),));
    let b = world.spawn((Velocity(2.0),));

    world.apply_required(); // must return

    assert_eq!(*world.get::<&Position>(a).unwrap(), Position(1.0));
    assert!(world.get::<&Velocity>(a).is_some());
    assert!(world.get::<&Position>(b).is_some());
}

static CTOR_CALLS: AtomicU32 = AtomicU32::new(0);

#[test]
fn duplicate_registration_is_ignored() {
    let mut world = World::new();
    let ctor = || {
        CTOR_CALLS.fetch_add(1, Ordering::SeqCst);
        Velocity(0.0)
    };
    world.register_required_with::<Position, Velocity>(ctor);
    world.register_required_with::<Position, Velocity>(ctor);
    world.spawn((Position(0.0),));

    let before = CTOR_CALLS.load(Ordering::SeqCst);
    world.apply_required();

    assert_eq!(CTOR_CALLS.load(Ordering::SeqCst) - before, 1);
}

#[test]
fn required_applies_to_entities_spawned_by_commands() {
    let mut world = World::new();
    world.register_required_with::<Wheel, Velocity>(|| Velocity(3.0));

    run_once(&mut world, spawn_loose_wheels);
    world.apply_required();

    assert_eq!(count::<Velocity>(&world), 4);
}

#[test]
fn apply_required_is_idempotent() {
    let mut world = World::new();
    world.register_required_with::<Position, Velocity>(|| Velocity(1.0));
    let entity = world.spawn((Position(0.0),));

    world.apply_required();
    world.get_mut::<Velocity>(entity).unwrap().0 = 50.0;
    world.apply_required();

    assert_eq!(*world.get::<&Velocity>(entity).unwrap(), Velocity(50.0));
}

#[test]
fn despawning_child_removes_it_from_parent() {
    let mut world = World::new();
    let (car, wheels) = build_car(&mut world);

    world.despawn(wheels[0]);

    let children = world.get::<&Children>(car).unwrap();
    assert_eq!(children.len(), 3);
    assert!(!children.contains(wheels[0]));
}

#[test]
fn despawning_parent_orphans_children() {
    let mut world = World::new();
    let (car, wheels) = build_car(&mut world);

    world.despawn(car);

    for wheel in wheels {
        assert!(world.contains(wheel), "plain despawn keeps children");
        assert!(world.get::<&ChildOf>(wheel).is_none(), "no dangling parent");
    }
}

fn despawn_all_cars(world: &mut World) {
    let cars: Vec<Entity> = world.query::<With<Entity, &Car>>().iter().collect();
    for car in cars {
        world.despawn(car);
    }
}

#[test]
fn no_dangling_parents_after_schedule() {
    let mut world = World::new();

    let mut schedule = Schedule::new();
    schedule.add_system(Box::new(spawn_car_system.into_system()));
    schedule.add_system(Box::new(despawn_all_cars.into_system()));
    schedule.run(&mut world);

    let dangling = world
        .query::<&ChildOf>()
        .iter()
        .filter(|p| !world.contains(p.parent()))
        .count();
    assert_eq!(dangling, 0);
}
