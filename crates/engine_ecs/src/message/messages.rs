use std::ops::{Deref, DerefMut};

use super::{Message, MessageInstance};
use crate::resource::ResMut;

pub struct Messages<M: Message> {
    pub(crate) buf_a: MessageSequence<M>,
    pub(crate) buf_b: MessageSequence<M>,
    pub(crate) count: usize,
}

impl<M: Message> Messages<M> {
    pub fn update(&mut self) {
        std::mem::swap(&mut self.buf_a, &mut self.buf_b);
        self.buf_b.clear();
        self.buf_b.start_message_count = self.count;
    }

    pub fn write(&mut self, message: M) -> usize {
        let id = self.count;

        let instance = MessageInstance { id, message };

        self.buf_b.push(instance);
        self.count += 1;

        id
    }

    pub fn read_from(&self, id: usize) -> impl Iterator<Item = &M> {
        self.buf_a
            .iter()
            .chain(self.buf_b.iter())
            .filter(move |m| m.id >= id)
            .map(|m| &m.message)
    }

    pub fn count(&self) -> usize {
        self.count
    }
}

impl<M: Message> Default for Messages<M> {
    fn default() -> Self {
        Self {
            buf_a: Default::default(),
            buf_b: Default::default(),
            count: Default::default(),
        }
    }
}

pub(crate) struct MessageSequence<M: Message> {
    pub(crate) messages: Vec<MessageInstance<M>>,
    pub(crate) start_message_count: usize,
}

impl<M: Message> Default for MessageSequence<M> {
    fn default() -> Self {
        Self {
            messages: Default::default(),
            start_message_count: Default::default(),
        }
    }
}

impl<M: Message> Deref for MessageSequence<M> {
    type Target = Vec<MessageInstance<M>>;

    fn deref(&self) -> &Self::Target {
        &self.messages
    }
}

impl<M: Message> DerefMut for MessageSequence<M> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.messages
    }
}

pub fn update_messages<M: Message>(mut messages: ResMut<Messages<M>>) {
    messages.update();
}
