use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};

use crate::access::{SystemAccess, TypeDesc};
use crate::prelude::*;
use crate::system::System;

// ── Test components and resources ──

#[derive(Debug, Clone, Copy, PartialEq)]
struct Position(f32);

#[derive(Debug, Clone, Copy, PartialEq)]
struct Velocity(f32);

#[derive(Debug, PartialEq)]
struct Counter(u32);

#[derive(Debug, Default)]
struct Log(Vec<&'static str>);

// ── Helpers ──

/// Converts and runs a system once, then applies its commands,
/// the same way a schedule would.
fn run_once<M, S>(world: &mut World, system: S)
where
    S: IntoSystem<M>,
{
    let mut system = system.into_system();
    system.run(world);
    system.apply(world);
}

fn positions(world: &World) -> Vec<f32> {
    let mut values: Vec<f32> = world.query::<&Position>().iter().map(|p| p.0).collect();
    values.sort_by(f32::total_cmp);
    values
}

// ── Arity ──

static ZERO_PARAM_RUNS: AtomicU32 = AtomicU32::new(0);

fn zero_params() {
    ZERO_PARAM_RUNS.fetch_add(1, Ordering::SeqCst);
}

#[test]
fn zero_param_system_runs() {
    let mut world = World::new();
    let before = ZERO_PARAM_RUNS.load(Ordering::SeqCst);

    run_once(&mut world, zero_params);

    assert_eq!(ZERO_PARAM_RUNS.load(Ordering::SeqCst), before + 1);
}

fn increment(mut counter: ResMut<Counter>) {
    counter.0 += 1;
}

#[test]
fn one_param_res_mut() {
    let mut world = World::new();
    world.insert_resource(Counter(0));

    run_once(&mut world, increment);
    run_once(&mut world, increment);

    assert_eq!(*world.resource::<Counter>(), Counter(2));
}

fn apply_velocity(mut query: Query<(&mut Position, &Velocity)>) {
    for (position, velocity) in &mut query {
        position.0 += velocity.0;
    }
}

#[test]
fn one_param_query_mutates_components() {
    let mut world = World::new();
    world.spawn((Position(0.0), Velocity(1.0)));
    world.spawn((Position(10.0), Velocity(-2.0)));
    world.spawn((Position(100.0),)); // no Velocity: must be skipped

    run_once(&mut world, apply_velocity);

    assert_eq!(positions(&world), vec![1.0, 8.0, 100.0]);
}

fn set_positions_to_counter(counter: Res<Counter>, mut query: Query<&mut Position>) {
    for position in &mut query {
        position.0 = counter.0 as f32;
    }
}

#[test]
fn two_params_res_and_query() {
    let mut world = World::new();
    world.insert_resource(Counter(7));
    world.spawn((Position(0.0),));
    world.spawn((Position(1.0),));

    run_once(&mut world, set_positions_to_counter);

    assert_eq!(positions(&world), vec![7.0, 7.0]);
}

fn disjoint_queries(mut positions: Query<&mut Position>, mut velocities: Query<&Velocity>) {
    // Different components, so both can be borrowed at once.
    for position in &mut positions {
        for velocity in velocities.iter() {
            position.0 += velocity.0;
        }
    }
}

#[test]
fn two_queries_on_different_components_coexist() {
    let mut world = World::new();
    world.spawn((Position(0.0),));
    world.spawn((Velocity(2.0),));
    world.spawn((Velocity(3.0),));

    run_once(&mut world, disjoint_queries);

    assert_eq!(positions(&world), vec![5.0]);
}

// ── Closures and per-system state ──

#[test]
fn closure_keeps_its_state_between_runs() {
    let mut world = World::new();

    let observed = Arc::new(AtomicU32::new(0));
    let observed_inner = Arc::clone(&observed);
    let mut runs = 0u32; // owned by the closure, persists across runs

    let mut system = (move || {
        runs += 1;
        observed_inner.store(runs, Ordering::SeqCst);
    })
    .into_system();

    for _ in 0..3 {
        system.run(&mut world);
    }

    assert_eq!(observed.load(Ordering::SeqCst), 3);
}

// ── Local<T> ──

fn count_runs(mut runs: Local<u32>, mut out: ResMut<Counter>) {
    *runs += 1;
    out.0 = *runs;
}

#[test]
fn local_persists_between_runs() {
    let mut world = World::new();
    world.insert_resource(Counter(0));

    let mut system = count_runs.into_system();
    for _ in 0..3 {
        system.run(&mut world);
        system.apply(&mut world);
    }

    assert_eq!(*world.resource::<Counter>(), Counter(3));
}

#[test]
fn local_is_per_system_not_per_function() {
    let mut world = World::new();
    world.insert_resource(Counter(0));

    // Same function, two separate systems: each gets its own Local.
    let mut first = count_runs.into_system();
    let mut second = count_runs.into_system();

    for _ in 0..3 {
        first.run(&mut world);
    }
    assert_eq!(*world.resource::<Counter>(), Counter(3));

    second.run(&mut world);
    assert_eq!(
        *world.resource::<Counter>(),
        Counter(1),
        "second system's Local starts fresh"
    );

    first.run(&mut world);
    assert_eq!(
        *world.resource::<Counter>(),
        Counter(4),
        "first system's Local was untouched"
    );
}

fn collect_into_local(mut seen: Local<Vec<u32>>, mut out: ResMut<Counter>) {
    let next = seen.len() as u32;
    seen.push(next);
    out.0 = seen.iter().sum();
}

#[test]
fn local_works_with_non_copy_types() {
    let mut world = World::new();
    world.insert_resource(Counter(0));

    let mut system = collect_into_local.into_system();
    for _ in 0..4 {
        system.run(&mut world);
    }

    // seen = [0, 1, 2, 3], sum = 6
    assert_eq!(*world.resource::<Counter>(), Counter(6));
}

fn two_locals(mut a: Local<u32>, mut b: Local<u32>, mut out: ResMut<Counter>) {
    *a += 1;
    *b += 10;
    out.0 = *a + *b;
}

#[test]
fn two_locals_in_one_system_are_independent() {
    let mut world = World::new();
    world.insert_resource(Counter(0));

    let mut system = two_locals.into_system();
    system.run(&mut world);
    system.run(&mut world);

    // a = 2, b = 20
    assert_eq!(*world.resource::<Counter>(), Counter(22));
}

// ── Per-system Commands ──

fn spawn_twice(mut first: Commands, mut second: Commands) {
    first.spawn((Position(1.0),));
    second.spawn((Position(2.0),));
}

#[test]
fn two_commands_in_one_system_do_not_conflict() {
    let mut world = World::new();

    run_once(&mut world, spawn_twice);

    assert_eq!(positions(&world), vec![1.0, 2.0]);
}

// ── Exclusive systems ──

fn exclusive_spawn_and_modify(world: &mut World) {
    let entity = world.spawn((Position(1.0),));

    // Only possible in an exclusive system: the entity exists immediately.
    world
        .get_mut::<Position>(entity)
        .expect("entity should exist right after spawn")
        .0 = 42.0;

    world.insert_resource(Counter(1));
}

#[test]
fn exclusive_system_sees_its_own_changes_immediately() {
    let mut world = World::new();

    run_once(&mut world, exclusive_spawn_and_modify);

    assert_eq!(positions(&world), vec![42.0]);
    assert_eq!(*world.resource::<Counter>(), Counter(1));
}

// ── Commands ──

fn spawn_with_commands(mut commands: Commands) {
    commands.spawn((Position(5.0),));
}

#[test]
fn commands_are_deferred_until_applied() {
    let mut world = World::new();
    let mut system = spawn_with_commands.into_system();

    system.run(&mut world);
    assert!(
        positions(&world).is_empty(),
        "spawn should not happen mid-system"
    );

    system.apply(&mut world);
    assert_eq!(positions(&world), vec![5.0]);
}

// ── Borrow conflicts (must panic, never alias) ──

fn conflicting_queries(mut writer: Query<&mut Position>, mut reader: Query<&Position>) {
    for _ in &mut writer {
        for _ in &mut reader {}
    }
}

#[test]
#[should_panic(expected = "conflicting access")]
fn conflicting_queries_panic() {
    let mut world = World::new();
    world.spawn((Position(0.0),));

    run_once(&mut world, conflicting_queries);
}

fn conflicting_resources(_read: Res<Counter>, _write: ResMut<Counter>) {}

#[test]
#[should_panic(expected = "conflicting access")]
fn res_and_res_mut_of_same_type_panic() {
    let mut world = World::new();
    world.insert_resource(Counter(0));

    run_once(&mut world, conflicting_resources);
}

fn needs_counter(_counter: Res<Counter>) {}

#[test]
#[should_panic(expected = "not found")]
fn missing_resource_panics_with_message() {
    let mut world = World::new();

    run_once(&mut world, needs_counter);
}

// ── Schedule ordering ──

fn log_first(mut log: ResMut<Log>) {
    log.0.push("first");
}

fn log_second(mut log: ResMut<Log>) {
    log.0.push("second");
}

#[test]
fn schedule_runs_systems_in_registration_order() {
    let mut world = World::new();
    world.insert_resource(Log::default());

    let mut schedule = Schedule::new();
    schedule.add_system(Box::new(log_first.into_system()));
    schedule.add_system(Box::new(log_second.into_system()));

    schedule.run(&mut world);
    schedule.run(&mut world);

    assert_eq!(
        world.resource::<Log>().0,
        vec!["first", "second", "first", "second"]
    );
}

// ── Access checks at registration ──

fn write_and_read_same(_a: Query<&mut Position>, _b: Query<&Position>) {}

#[test]
#[should_panic(expected = "conflicting access")]
fn conflicting_queries_panic_at_registration() {
    let _ = write_and_read_same.into_system(); // no world, no run
}

fn write_twice(_a: Query<&mut Position>, _b: Query<&mut Position>) {}

#[test]
#[should_panic(expected = "conflicting access")]
fn two_mutable_queries_of_same_type_panic() {
    let _ = write_twice.into_system();
}

fn res_and_res_mut(_a: Res<Counter>, _b: ResMut<Counter>) {}

#[test]
#[should_panic(expected = "conflicting access")]
fn res_and_res_mut_of_same_type_panic_at_registration() {
    let _ = res_and_res_mut.into_system();
}

fn option_write_and_read(_a: Query<Option<&mut Position>>, _b: Query<&Position>) {}

#[test]
#[should_panic(expected = "conflicting access")]
fn option_write_counts_as_write() {
    let _ = option_write_and_read.into_system();
}

#[test]
fn conflict_message_names_system_and_type() {
    let result = std::panic::catch_unwind(|| {
        let _ = write_and_read_same.into_system();
    });

    let payload = result.expect_err("should have panicked");
    let message = payload
        .downcast_ref::<String>()
        .cloned()
        .unwrap_or_default();

    assert!(message.contains("write_and_read_same"), "{message}");
    assert!(message.contains("Position"), "{message}");
}

fn two_reads(_a: Query<&Position>, _b: Query<&Position>, _c: Res<Counter>, _d: Res<Counter>) {}

#[test]
fn shared_reads_are_fine() {
    let _ = two_reads.into_system();
}

fn different_writes(
    _a: Query<&mut Position>,
    _b: Query<&mut Velocity>,
    _c: ResMut<Counter>,
    _d: ResMut<Log>,
) {
}

#[test]
fn writes_to_different_types_are_fine() {
    let _ = different_writes.into_system();
}

fn filtered_write(_a: Query<With<&mut Position, &Velocity>>, _b: Query<&Velocity>) {}

#[test]
fn with_filter_type_is_not_accessed() {
    // `With`'s filter (Velocity) isn't fetched, so reading it elsewhere is fine.
    let _ = filtered_write.into_system();
}

fn component_and_resource_same_type(_a: Query<&mut Counter>, _b: ResMut<Counter>) {}

#[test]
fn component_and_resource_of_same_type_do_not_conflict() {
    let _ = component_and_resource_same_type.into_system();
}

// ── The access each kind of system reports ──

fn no_world_params(_count: Local<u32>, _commands: Commands) {}

#[test]
fn zero_params_and_local_or_commands_report_none() {
    assert!(zero_params.into_system().access().is_none());
    assert!(no_world_params.into_system().access().is_none());
}

#[test]
fn exclusive_system_reports_exclusive() {
    assert!(
        exclusive_spawn_and_modify
            .into_system()
            .access()
            .is_exclusive()
    );
}

fn reads_position_writes_counter(_q: Query<&Position>, _c: ResMut<Counter>) {}

#[test]
fn shared_access_records_the_right_types() {
    let system = reads_position_writes_counter.into_system();

    let SystemAccess::Shared(access) = system.access() else {
        panic!("expected shared access");
    };

    assert!(access.components.has_read(TypeDesc::of::<Position>()));
    assert!(!access.components.has_write(TypeDesc::of::<Position>()));
    assert!(access.resources.has_write(TypeDesc::of::<Counter>()));
    assert!(!access.components.has_read(TypeDesc::of::<Counter>()));
}

#[test]
fn systems_are_compatible_or_not() {
    let reader = reads_position_writes_counter.into_system();
    let writer = apply_velocity.into_system(); // writes Position
    let other = increment.into_system(); // writes Counter
    let exclusive = exclusive_spawn_and_modify.into_system();
    let none = zero_params.into_system();

    assert!(
        !reader.access().is_compatible(writer.access()),
        "Position read vs write"
    );
    assert!(
        !reader.access().is_compatible(other.access()),
        "Counter write vs write"
    );
    assert!(!writer.access().is_compatible(exclusive.access()));
    assert!(none.access().is_compatible(exclusive.access()));
}
