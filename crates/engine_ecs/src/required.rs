use std::any::TypeId;
use std::collections::HashSet;

use hecs::{Component, Entity};

type Rule = Box<dyn Fn(&mut hecs::World) -> usize + Send + Sync>;

#[derive(Default)]
pub(super) struct RequiredComponents {
    rules: Vec<Rule>,
    registered: HashSet<(TypeId, TypeId)>,
}

impl RequiredComponents {
    pub fn register<A: Component, B: Component>(
        &mut self,
        ctor: impl Fn() -> B + Send + Sync + 'static,
    ) {
        if !self
            .registered
            .insert((TypeId::of::<A>(), TypeId::of::<B>()))
        {
            return;
        }

        self.rules.push(Box::new(move |world| {
            let missing: Vec<Entity> = world
                .query::<Entity>()
                .with::<&A>()
                .without::<&B>()
                .iter()
                .collect();
            for &entity in &missing {
                let _ = world.insert_one(entity, ctor());
            }
            missing.len()
        }));
    }

    pub fn apply(&self, world: &mut hecs::World) {
        loop {
            let inserted: usize = self.rules.iter().map(|rule| rule(world)).sum();
            if inserted == 0 {
                break;
            }
        }
    }
}
