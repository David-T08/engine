use std::num::NonZeroU32;

pub struct IdCounter {
    next: NonZeroU32,
}

impl IdCounter {
    pub fn new() -> Self {
        Self {
            next: NonZeroU32::MIN,
        }
    }

    pub fn next(&mut self) -> NonZeroU32 {
        let id = self.next;
        self.next = id.checked_add(1).expect("ran out of ids");
        id
    }
}
