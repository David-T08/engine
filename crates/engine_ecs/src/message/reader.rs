use crate::access::TypeDesc;
use crate::message::Message;
use crate::message::messages::Messages;
use crate::prelude::*;
use crate::system::param::SystemParam;

pub struct MessageReader<'w, 's, M: Message> {
    messages: Res<'w, Messages<M>>,
    cursor: &'s mut usize,
}

impl<M: Message> MessageReader<'_, '_, M> {
    pub fn read(&mut self) -> impl Iterator<Item = &M> {
        let from = *self.cursor;
        *self.cursor = self.messages.count;
        self.messages.read_from(from)
    }

    pub fn is_empty(&self) -> bool {
        *self.cursor >= self.messages.count
    }

    pub fn clear(&mut self) {
        *self.cursor = self.messages.count;
    }
}

impl<M: Message> SystemParam for MessageReader<'_, '_, M> {
    const READ_ONLY: bool = true;

    type State = usize;
    type Item<'world, 'state> = MessageReader<'world, 'state, M>;

    fn init_state(_world: &mut World) -> Self::State {
        0
    }

    fn fetch<'world, 'state>(
        world: &'world World,
        state: &'state mut Self::State,
    ) -> Self::Item<'world, 'state> {
        MessageReader {
            messages: <Res<Messages<M>> as SystemParam>::fetch(world, &mut ()),
            cursor: state,
        }
    }

    fn access(access: &mut crate::access::WorldAccess) {
        access.resources.add_read(TypeDesc::of::<Messages<M>>());
    }
}
