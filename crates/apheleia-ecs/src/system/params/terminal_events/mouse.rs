use std::collections::VecDeque;

use apheleia_core::events::{KeyEvent, MouseEvent, TerminalEvent};

use crate::{system::definitions::SystemParam, types::WorldRunStage};

pub struct OnMouseIter<'a> {
    event: &'a Vec<TerminalEvent>,
    indices: VecDeque<usize>,
}
impl<'a> Iterator for OnMouseIter<'a> {
    type Item = &'a MouseEvent;

    fn next(&mut self) -> Option<Self::Item> {
        let Some(i) = self.indices.pop_front() else {
            return None;
        };

        match &self.event[i] {
            TerminalEvent::Mouse(mouse_event) => Some(mouse_event),
            _ => None,
        }
    }
}

pub struct OnMouse<'w> {
    iter: OnMouseIter<'w>,
}
impl SystemParam for OnMouse<'static> {
    unsafe fn fetch<'w>(world: *mut crate::world::World) -> Option<Self> {
        let world = unsafe { &mut *world };

        assert!(
            world.current_stage == WorldRunStage::Event,
            "OnKeys systemparram is used on function that is not registered on event stage"
        );

        let mut indices: VecDeque<usize> = Default::default();
        for (i, event) in world.app_events.iter().enumerate() {
            match event {
                TerminalEvent::Mouse(_) => indices.push_back(i),
                _ => (),
            }
        }

        if indices.is_empty() {
            return None;
        }

        Some(OnMouse {
            iter: OnMouseIter {
                event: &world.app_events,
                indices,
            },
        })
    }
}
impl<'w> OnMouse<'w> {
    pub fn iter(&mut self) -> &mut OnMouseIter<'w> {
        &mut self.iter
    }
}
