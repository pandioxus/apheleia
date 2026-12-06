use std::any::{Any, TypeId};

use rustc_hash::FxHashMap;
use tracing::info;

use crate::resource::traits::Resource;

#[derive(Default)]
pub struct ResourceStore {
    resources: FxHashMap<TypeId, Box<dyn Any>>,
}
impl ResourceStore {
    pub fn add<T: Resource>(&mut self, res: T) {
        let type_id = TypeId::of::<T>();
        if let Some(resource) = self.resources.get_mut(&type_id) {
            info!(target: "ECS", "Resource type exists. Overridding with ${:#?}", res);
            *resource = Box::new(res);
            return;
        }

        info!(target: "ECS", "Adding Resource ${:#?}", res);
        self.resources.insert(type_id, Box::new(res));
    }

    pub fn get<T: Resource>(&self) -> Option<&T> {
        self.resources.get(&TypeId::of::<T>())?.downcast_ref::<T>()
    }
    pub fn get_mut<T: Resource>(&mut self) -> Option<&mut T> {
        self.resources
            .get_mut(&TypeId::of::<T>())?
            .downcast_mut::<T>()
    }
}
