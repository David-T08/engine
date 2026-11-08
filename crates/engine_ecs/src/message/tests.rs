use crate::prelude::*;
use crate::system::System;

// ── Test types ──

#[derive(Debug, Clone, Copy, PartialEq)]
struct Hit(u32);

#[derive(Debug, Default)]
struct Seen(Vec<u32>);

#[derive(Debug, Default)]
struct SeenB(Vec<u32>);

// ── Helpers ──

fn world_with_hits() -> World {
    let mut world = World::new();
    world.insert_resource(Messages::<Hit>::default());
    world.insert_resource(Seen::default());
    world.insert_resource(SeenB::default());
    world
}

fn write(world: &World, value: u32) {
    world.resource_mut::<Messages<Hit>>().write(Hit(value));
}

fn update(world: &World) {
    world.resource_mut::<Messages<Hit>>().update();
}

fn seen(world: &World) -> Vec<u32> {
    world.resource::<Seen>().0.clone()
}

fn seen_b(world: &World) -> Vec<u32> {
    world.resource::<SeenB>().0.clone()
}

fn read_all(messages: &Messages<Hit>, from: usize) -> Vec<u32> {
    messages.read_from(from).map(|hit| hit.0).collect()
}

// ── Messages<T> on its own ──

#[test]
fn write_assigns_increasing_ids() {
    let mut messages = Messages::<Hit>::default();

    messages.write(Hit(1));
    messages.write(Hit(2));
    messages.write(Hit(3));

    assert_eq!(messages.count, 3);
    assert_eq!(read_all(&messages, 0), vec![1, 2, 3]);
}

#[test]
fn read_from_skips_already_read_ids() {
    let mut messages = Messages::<Hit>::default();
    messages.write(Hit(1));
    messages.write(Hit(2));
    messages.write(Hit(3));

    assert_eq!(read_all(&messages, 1), vec![2, 3]);
    assert_eq!(read_all(&messages, 3), Vec::<u32>::new());
}

#[test]
fn messages_survive_one_update_then_drop() {
    let mut messages = Messages::<Hit>::default();
    messages.write(Hit(1));

    messages.update(); // frame 2: Hit(1) moves to the older buffer
    assert_eq!(
        read_all(&messages, 0),
        vec![1],
        "still readable one frame later"
    );

    messages.update(); // frame 3: Hit(1) is dropped
    assert_eq!(
        read_all(&messages, 0),
        Vec::<u32>::new(),
        "gone after two updates"
    );
}

#[test]
fn ids_are_stable_across_updates() {
    let mut messages = Messages::<Hit>::default();
    messages.write(Hit(1)); // id 0
    messages.update();
    messages.write(Hit(2)); // id 1

    // Both buffers hold one message; reading from id 1 must skip the older one.
    assert_eq!(read_all(&messages, 0), vec![1, 2]);
    assert_eq!(read_all(&messages, 1), vec![2]);
    assert_eq!(messages.count, 2);
}

#[test]
fn read_order_is_oldest_first_across_buffers() {
    let mut messages = Messages::<Hit>::default();
    messages.write(Hit(1));
    messages.write(Hit(2));
    messages.update();
    messages.write(Hit(3));

    assert_eq!(read_all(&messages, 0), vec![1, 2, 3]);
}

// ── MessageReader as a system param ──

fn record(mut hits: MessageReader<Hit>, mut seen: ResMut<Seen>) {
    for hit in hits.read() {
        seen.0.push(hit.0);
    }
}

fn record_b(mut hits: MessageReader<Hit>, mut seen: ResMut<SeenB>) {
    for hit in hits.read() {
        seen.0.push(hit.0);
    }
}

#[test]
fn reader_sees_each_message_exactly_once() {
    let mut world = world_with_hits();
    let mut reader = record.into_system();

    write(&world, 1);
    write(&world, 2);
    reader.run(&mut world);
    reader.run(&mut world); // nothing new: must not re-read

    assert_eq!(seen(&world), vec![1, 2]);

    write(&world, 3);
    reader.run(&mut world);

    assert_eq!(seen(&world), vec![1, 2, 3]);
}

#[test]
fn two_readers_are_independent() {
    let mut world = world_with_hits();
    let mut a = record.into_system();
    let mut b = record_b.into_system();

    write(&world, 1);
    a.run(&mut world); // a reads first; must not consume for b
    write(&world, 2);
    b.run(&mut world);
    a.run(&mut world);

    assert_eq!(seen(&world), vec![1, 2]);
    assert_eq!(seen_b(&world), vec![1, 2]);
}

#[test]
fn same_function_twice_gets_two_cursors() {
    let mut world = world_with_hits();
    let mut first = record.into_system();
    let mut second = record.into_system();

    write(&world, 7);
    first.run(&mut world);
    second.run(&mut world);

    // Each system has its own cursor, so both recorded the message.
    assert_eq!(seen(&world), vec![7, 7]);
}

#[test]
fn reader_running_before_writer_sees_it_next_frame() {
    let mut world = world_with_hits();
    let mut reader = record.into_system();

    // frame 1: reader runs, then the writer
    update(&world);
    reader.run(&mut world);
    write(&world, 1);
    assert!(seen(&world).is_empty());

    // frame 2: the message is still in the older buffer
    update(&world);
    reader.run(&mut world);
    assert_eq!(seen(&world), vec![1]);
}

#[test]
fn reader_that_falls_behind_reads_only_what_remains() {
    let mut world = world_with_hits();
    let mut reader = record.into_system();

    write(&world, 1);
    update(&world);
    write(&world, 2);
    update(&world); // Hit(1) dropped
    write(&world, 3);

    reader.run(&mut world); // first run, cursor at 0

    assert_eq!(seen(&world), vec![2, 3]);
}

fn check_empty_then_clear(mut hits: MessageReader<Hit>, mut seen: ResMut<Seen>) {
    seen.0.push(if hits.is_empty() { 0 } else { 1 });
    hits.clear();
}

#[test]
fn is_empty_and_clear() {
    let mut world = world_with_hits();
    let mut system = check_empty_then_clear.into_system();

    system.run(&mut world); // nothing written yet
    write(&world, 5);
    system.run(&mut world); // has unread, then clears
    system.run(&mut world); // cleared, nothing new

    assert_eq!(seen(&world), vec![0, 1, 0]);
}

fn needs_hits(_hits: MessageReader<Hit>) {}

#[test]
#[should_panic(expected = "not found")]
fn reader_without_registered_messages_panics() {
    let mut world = World::new(); // no Messages<Hit> inserted
    let mut system = needs_hits.into_system();

    system.run(&mut world);
}

// ── MessageWriter ──

fn send_two(mut hits: MessageWriter<Hit>) {
    hits.write(Hit(10));
    hits.write(Hit(20));
}

#[test]
fn writer_appends_messages() {
    let mut world = world_with_hits();
    let mut writer = send_two.into_system();

    writer.run(&mut world);

    let messages = world.resource::<Messages<Hit>>();
    assert_eq!(messages.count, 2);
    assert_eq!(read_all(&messages, 0), vec![10, 20]);
}

#[test]
fn writer_then_reader_in_same_schedule_same_frame() {
    let mut world = world_with_hits();

    let mut schedule = Schedule::new();
    schedule.add_system(Box::new(send_two.into_system()));
    schedule.add_system(Box::new(record.into_system()));

    schedule.run(&mut world);

    // Writer ran first, so the reader sees both messages this frame.
    assert_eq!(seen(&world), vec![10, 20]);
}

#[test]
fn reader_then_writer_across_frames_with_updates() {
    let mut world = world_with_hits();

    let mut schedule = Schedule::new();
    schedule.add_system(Box::new(record.into_system())); // reader first
    schedule.add_system(Box::new(send_two.into_system()));

    // frame 1
    update(&world);
    schedule.run(&mut world);
    assert!(seen(&world).is_empty(), "reader ran before the writer");

    // frame 2: frame 1's messages are still retained
    update(&world);
    schedule.run(&mut world);
    assert_eq!(seen(&world), vec![10, 20]);

    // frame 3: reads frame 2's messages, never frame 1's again
    update(&world);
    schedule.run(&mut world);
    assert_eq!(seen(&world), vec![10, 20, 10, 20]);
}

fn send_and_read(mut writer: MessageWriter<Hit>, mut seen: ResMut<Seen>) {
    writer.write(Hit(1));
    seen.0.push(1);
}

#[test]
fn writer_alongside_other_params() {
    let mut world = world_with_hits();
    let mut system = send_and_read.into_system();

    system.run(&mut world);
    system.run(&mut world);

    assert_eq!(world.resource::<Messages<Hit>>().count, 2);
    assert_eq!(seen(&world), vec![1, 1]);
}

fn needs_writer(_hits: MessageWriter<Hit>) {}

#[test]
#[should_panic(expected = "not found")]
fn writer_without_registered_messages_panics() {
    let mut world = World::new();
    let mut system = needs_writer.into_system();

    system.run(&mut world);
}

fn read_and_write_same_message(_r: MessageReader<Hit>, _w: MessageWriter<Hit>) {}

#[test]
#[should_panic(expected = "conflicting access")]
fn reader_and_writer_of_same_message_conflict() {
    let _ = read_and_write_same_message.into_system();
}
