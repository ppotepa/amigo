//! Contract through which a domain plugin installs its own Rhai namespace.
//!
//! A plugin implements [`RhaiDomainBindings`] and registers it with
//! [`register_rhai_domain_bindings`]. The Rhai backend reads the
//! [`RhaiDomainBindingsRegistry`] and exposes each namespace as `world.<namespace>`.

use std::collections::BTreeMap;
use std::sync::{Arc, RwLock};

use amigo_core::{AmigoError, AmigoResult};
use amigo_runtime::ServiceRegistry;

/// Rhai surface owned by one domain plugin.
pub trait RhaiDomainBindings: Send + Sync {
    /// Namespace exposed to scripts as `world.<namespace>`.
    fn namespace(&self) -> &'static str;

    /// Registers the domain's Rhai types and functions on the engine.
    fn register_api(&self, engine: &mut rhai::Engine);

    /// Value exposed as `world.<namespace>`; `None` means the domain is inactive.
    ///
    /// Resolved from the service registry when the scripting runtime is built,
    /// so only services registered before the scripting plugin are visible.
    fn world_value(&self, services: &ServiceRegistry) -> Option<rhai::Dynamic>;
}

/// Shared registry of domain bindings, keyed by namespace.
#[derive(Clone, Default)]
pub struct RhaiDomainBindingsRegistry {
    inner: Arc<RwLock<BTreeMap<&'static str, Arc<dyn RhaiDomainBindings>>>>,
}

impl RhaiDomainBindingsRegistry {
    /// Registers bindings; a duplicate namespace is an error.
    pub fn register(&self, bindings: Arc<dyn RhaiDomainBindings>) -> AmigoResult<()> {
        let namespace = bindings.namespace();
        let mut inner = self.inner.write().expect("rhai domain registry poisoned");
        if inner.contains_key(namespace) {
            return Err(AmigoError::Message(format!(
                "rhai domain bindings for namespace `{namespace}` are already registered"
            )));
        }
        inner.insert(namespace, bindings);
        Ok(())
    }

    pub fn get(&self, namespace: &str) -> Option<Arc<dyn RhaiDomainBindings>> {
        self.inner
            .read()
            .expect("rhai domain registry poisoned")
            .get(namespace)
            .cloned()
    }

    pub fn namespaces(&self) -> Vec<&'static str> {
        self.inner
            .read()
            .expect("rhai domain registry poisoned")
            .keys()
            .copied()
            .collect()
    }

    /// Snapshot of all registered bindings in namespace order.
    pub fn all(&self) -> Vec<Arc<dyn RhaiDomainBindings>> {
        self.inner
            .read()
            .expect("rhai domain registry poisoned")
            .values()
            .cloned()
            .collect()
    }

    /// Resolves `world.<namespace>` values for every active domain.
    pub fn world_values(&self, services: &ServiceRegistry) -> BTreeMap<String, rhai::Dynamic> {
        self.all()
            .into_iter()
            .filter_map(|bindings| {
                bindings
                    .world_value(services)
                    .map(|value| (bindings.namespace().to_owned(), value))
            })
            .collect()
    }
}

/// Domain bindings plus their `world.<namespace>` values, resolved once per runtime build.
#[derive(Clone, Default)]
pub struct ResolvedRhaiDomains {
    pub bindings: Vec<Arc<dyn RhaiDomainBindings>>,
    pub values: BTreeMap<String, rhai::Dynamic>,
}

impl ResolvedRhaiDomains {
    pub fn namespaces(&self) -> impl Iterator<Item = &'static str> + '_ {
        self.bindings.iter().map(|bindings| bindings.namespace())
    }
}

impl RhaiDomainBindingsRegistry {
    pub fn resolve(&self, services: &ServiceRegistry) -> ResolvedRhaiDomains {
        ResolvedRhaiDomains {
            bindings: self.all(),
            values: self.world_values(services),
        }
    }
}

/// Registers domain bindings for the Rhai backend.
///
/// Creates the [`RhaiDomainBindingsRegistry`] service when it is missing, so plugin
/// registration order does not matter: the Rhai backend only reads the registry.
pub fn register_rhai_domain_bindings(
    registry: &mut ServiceRegistry,
    bindings: impl RhaiDomainBindings + 'static,
) -> AmigoResult<()> {
    if !registry.has::<RhaiDomainBindingsRegistry>() {
        registry.register(RhaiDomainBindingsRegistry::default())?;
    }
    registry
        .required::<RhaiDomainBindingsRegistry>()?
        .register(Arc::new(bindings))
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Probe(&'static str, bool);

    impl RhaiDomainBindings for Probe {
        fn namespace(&self) -> &'static str {
            self.0
        }
        fn register_api(&self, _engine: &mut rhai::Engine) {}
        fn world_value(&self, _services: &ServiceRegistry) -> Option<rhai::Dynamic> {
            self.1.then(|| rhai::Dynamic::from(7_i64))
        }
    }

    #[test]
    fn registers_and_lists_namespaces() {
        let mut services = ServiceRegistry::default();
        register_rhai_domain_bindings(&mut services, Probe("b", true)).unwrap();
        register_rhai_domain_bindings(&mut services, Probe("a", false)).unwrap();
        let registry = services.required::<RhaiDomainBindingsRegistry>().unwrap();
        assert_eq!(registry.namespaces(), vec!["a", "b"]);
        assert!(registry.get("a").is_some());
        let values = registry.world_values(&services);
        assert_eq!(values.len(), 1);
        assert!(values.contains_key("b"));
    }

    #[test]
    fn duplicate_namespace_is_an_error() {
        let mut services = ServiceRegistry::default();
        register_rhai_domain_bindings(&mut services, Probe("a", true)).unwrap();
        assert!(register_rhai_domain_bindings(&mut services, Probe("a", true)).is_err());
    }
}
