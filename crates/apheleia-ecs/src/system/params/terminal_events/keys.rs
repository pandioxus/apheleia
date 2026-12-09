use std::collections::VecDeque;

use apheleia_core::events::{KeyEvent, TerminalEvent};

use crate::{system::definitions::SystemParam, types::WorldRunStage};

pub struct OnKeysIter<'a> {
    event: &'a Vec<TerminalEvent>,
    indices: VecDeque<usize>,
}
impl<'a> Iterator for OnKeysIter<'a> {
    type Item = &'a KeyEvent;

    fn next(&mut self) -> Option<Self::Item> {
        let Some(i) = self.indices.pop_front() else {
            return None;
        };

        match &self.event[i] {
            TerminalEvent::Keyboard(key_event) => Some(key_event),
            _ => None,
        }
    }
}

pub struct OnKeys<'w> {
    iter: OnKeysIter<'w>,
}
impl SystemParam for OnKeys<'static> {
    unsafe fn fetch<'w>(world: *mut crate::world::World) -> Option<Self> {
        let world = unsafe { &mut *world };

        assert!(
            world.current_stage == WorldRunStage::Event,
            "OnKeys systemparram is used on function that is not registered on event stage"
        );

        let mut indices: VecDeque<usize> = Default::default();
        for (i, event) in world.app_events.iter().enumerate() {
            match event {
                TerminalEvent::Keyboard(_) => indices.push_back(i),
                _ => (),
            }
        }

        if indices.is_empty() {
            return None;
        }

        Some(OnKeys {
            iter: OnKeysIter {
                event: &world.app_events,
                indices,
            },
        })
    }
}
impl<'w> OnKeys<'w> {
    pub fn iter(&mut self) -> &mut OnKeysIter<'w> {
        &mut self.iter
    }
}
