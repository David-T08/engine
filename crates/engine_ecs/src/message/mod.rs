mod messages;
mod reader;
mod writer;

#[cfg(test)]
mod tests;

pub use messages::{Messages, update_messages};
pub use reader::MessageReader;
pub use writer::MessageWriter;

pub trait Message: Send + Sync + 'static {}

impl<E: Send + Sync + 'static> Message for E {}

// pub struct MessageId(pub usize);

pub(crate) struct MessageInstance<M: Message> {
    pub id: usize,
    pub message: M
}