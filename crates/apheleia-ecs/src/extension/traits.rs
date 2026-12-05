use std::{any::Any, fmt::Debug, sync::atomic::AtomicUsize};

static COMPONENT_ID_COUNT: AtomicUsize = AtomicUsize::new(0);
pub trait Extension: Any + Debug + 'static {}
