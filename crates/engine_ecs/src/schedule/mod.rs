use crate::world::World;
use crate::system::BoxedSystem;

pub struct Schedule {
    systems: Vec<BoxedSystem>
}

impl Schedule {
    pub fn new() -> Self {
        Self {
            systems: Vec::new()
        }
    }
    
    pub fn add_system(&mut self, system: BoxedSystem) {
        self.systems.push(system)
    }

    pub fn run(&mut self, world: &mut World) {
        for sys in &mut self.systems {
            sys.run(world);
            world.apply_commands();
        }
    }
}