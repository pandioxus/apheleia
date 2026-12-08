use apheleia_core::events::{KeyEvent, TerminalEvent};

use crate::{system::definitions::SystemParam, types::WorldRunStage};

pub struct OnKeys<'w> {
    event: &'w KeyEvent,
}
impl SystemParam for OnKeys<'static> {
    unsafe fn fetch<'w>(world: *mut crate::world::World) -> Option<Self> {
        let world = unsafe { &mut *world };

        assert!(
            world.current_stage != WorldRunStage::Event,
            "OnKeys systemparram is used on function that is not registered on event stage"
        );

        let Some(terminal_event) = &world.terminal_event else {
            return None;
        };

        match terminal_event {
            TerminalEvent::Keyboard(event) => Some(OnKeys { event: &event }),
            _ => None,
        }
    }
}
impl<'w> OnKeys<'w> {
    pub fn get_events(&self) -> &'w KeyEvent {
        &self.event
    }
}
