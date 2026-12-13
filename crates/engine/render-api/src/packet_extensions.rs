//! Type-keyed slot for domain data that rides along with a render packet.
//!
//! Domains that the engine core must not know about (for example a stylised
//! renderer) insert their own frame data here and read it back by type.

use std::any::{Any, TypeId};
use std::collections::HashMap;
use std::fmt;

trait ExtensionValue: Any + Send + Sync {
    fn clone_boxed(&self) -> Box<dyn ExtensionValue>;
    fn debug_fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result;
    fn as_any(&self) -> &dyn Any;
    fn as_any_mut(&mut self) -> &mut dyn Any;
}

impl<T> ExtensionValue for T
where
    T: Any + Send + Sync + Clone + fmt::Debug,
{
    fn clone_boxed(&self) -> Box<dyn ExtensionValue> {
        Box::new(self.clone())
    }

    fn debug_fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(self, formatter)
    }

    fn as_any(&self) -> &dyn Any {
        self
    }

    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
}

/// Map from a Rust type to one value of that type.
#[derive(Default)]
pub struct RenderPacketExtensions {
    entries: HashMap<TypeId, Box<dyn ExtensionValue>>,
}

impl RenderPacketExtensions {
    pub fn new() -> Self {
        Self::default()
    }

    /// Stores `value`, returning nothing; an earlier value of the same type is replaced.
    pub fn insert<T>(&mut self, value: T)
    where
        T: Any + Send + Sync + Clone + fmt::Debug,
    {
        self.entries.insert(TypeId::of::<T>(), Box::new(value));
    }

    pub fn get<T: Any>(&self) -> Option<&T> {
        self.entries
            .get(&TypeId::of::<T>())
            .and_then(|value| value.as_any().downcast_ref::<T>())
    }

    pub fn get_mut<T: Any>(&mut self) -> Option<&mut T> {
        self.entries
            .get_mut(&TypeId::of::<T>())
            .and_then(|value| value.as_any_mut().downcast_mut::<T>())
    }

    /// Returns the stored value, inserting `T::default()` first when absent.
    pub fn get_or_default<T>(&mut self) -> &mut T
    where
        T: Any + Send + Sync + Clone + fmt::Debug + Default,
    {
        self.entries
            .entry(TypeId::of::<T>())
            .or_insert_with(|| Box::new(T::default()))
            .as_any_mut()
            .downcast_mut::<T>()
            .expect("extension entry is keyed by its own type")
    }

    pub fn remove<T: Any>(&mut self) -> bool {
        self.entries.remove(&TypeId::of::<T>()).is_some()
    }

    pub fn clear(&mut self) {
        self.entries.clear();
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

impl Clone for RenderPacketExtensions {
    fn clone(&self) -> Self {
        Self {
            entries: self
                .entries
                .iter()
                .map(|(key, value)| (*key, value.clone_boxed()))
                .collect(),
        }
    }
}

impl fmt::Debug for RenderPacketExtensions {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut list = formatter.debug_list();
        for value in self.entries.values() {
            list.entry(&DebugValue(value.as_ref()));
        }
        list.finish()
    }
}

struct DebugValue<'a>(&'a dyn ExtensionValue);

impl fmt::Debug for DebugValue<'_> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.debug_fmt(formatter)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Debug, Clone, Default, PartialEq)]
    struct Counter(u32);

    #[test]
    fn inserts_reads_and_clones_by_type() {
        let mut extensions = RenderPacketExtensions::new();
        assert!(extensions.get::<Counter>().is_none());
        extensions.get_or_default::<Counter>().0 += 2;
        let copy = extensions.clone();
        extensions.insert(Counter(9));
        assert_eq!(copy.get::<Counter>(), Some(&Counter(2)));
        assert_eq!(extensions.get::<Counter>(), Some(&Counter(9)));
        extensions.clear();
        assert!(extensions.is_empty());
    }
}
