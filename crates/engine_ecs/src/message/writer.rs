use crate::access::TypeDesc;
use crate::message::Message;
use crate::message::messages::Messages;
use crate::prelude::*;
use crate::system::param::SystemParam;

pub struct MessageWriter<'w, M: Message> {
    messages: ResMut<'w, Messages<M>>,
}

impl<M: Message> MessageWriter<'_, M> {
    pub fn write(&mut self, message: M) -> usize {
        self.messages.write(message)
    }
}

impl<M: Message> SystemParam for MessageWriter<'_, M> {
    type State = usize;
    type Item<'world, 'state> = MessageWriter<'world, M>;

    fn init_state(_world: &mut World) -> Self::State {
        0
    }

    fn fetch<'world, 'state>(
        world: &'world World,
        _state: &'state mut Self::State,
    ) -> Self::Item<'world, 'state> {
        MessageWriter {
            messages: <ResMut<Messages<M>> as SystemParam>::fetch(world, &mut ()),
        }
    }

    fn access(access: &mut crate::access::WorldAccess) {
        access.resources.add_write(TypeDesc::of::<Messages<M>>());
    }
}
