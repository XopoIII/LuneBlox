use std::{cell::Cell, rc::Rc};

use crate::events::OnceEvent;

#[derive(Debug, Clone)]
pub(crate) struct Exit {
    code: Rc<Cell<Option<u8>>>,
    event: OnceEvent,
}

impl Exit {
    pub(crate) fn new() -> Self {
        Self {
            code: Rc::new(Cell::new(None)),
            event: OnceEvent::new(),
        }
    }

    pub(crate) fn set(&self, code: u8) {
        self.code.set(Some(code));
        self.event.notify();
    }

    pub(crate) fn get(&self) -> Option<u8> {
        self.code.get()
    }

    pub(crate) async fn listen(&self) {
        self.event.listen().await;
    }
}
