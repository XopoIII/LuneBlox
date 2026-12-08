use std::{
    collections::HashMap,
    sync::{Arc, Mutex, PoisonError},
};

use mlua::{AppDataRef, prelude::*};
use thiserror::Error;

use super::Instance;
use crate::shared::instance::class_name_chain;

type InstanceRegistryMap = HashMap<String, HashMap<String, LuaRegistryKey>>;

/// Errors from registering instance methods and properties.
#[derive(Debug, Clone, Error)]
pub enum InstanceRegistryError {
    /// The class name is not known to the reflection database.
    #[error("class name '{0}' is not valid")]
    InvalidClassName(String),
    /// A method with the same name is already registered for the class.
    #[error("class '{class_name}' already registered method '{method_name}'")]
    MethodAlreadyExists {
        /// The class the method was registered for.
        class_name: String,
        /// The method name that was already taken.
        method_name: String,
    },
    /// A property with the same name is already registered for the class.
    #[error("class '{class_name}' already registered property '{property_name}'")]
    PropertyAlreadyExists {
        /// The class the property was registered for.
        class_name: String,
        /// The property name that was already taken.
        property_name: String,
    },
    /// Storing a value in the Lua registry failed.
    #[error("failed to store a value in the Lua registry: {0}")]
    RegistryStore(#[from] LuaError),
}

/// Lua registry keys for methods and properties, per class.
#[derive(Debug, Clone)]
pub struct InstanceRegistry {
    /// Property getters, keyed by class name and then property name.
    getters: Arc<Mutex<InstanceRegistryMap>>,
    /// Property setters, keyed by class name and then property name.
    setters: Arc<Mutex<InstanceRegistryMap>>,
    /// Methods, keyed by class name and then method name.
    methods: Arc<Mutex<InstanceRegistryMap>>,
}

impl InstanceRegistry {
    // NOTE: We lazily create the instance registry instead
    // of always creating it together with the roblox builtin
    // since it is less commonly used and it simplifies some app
    // data borrowing relationship problems we'd otherwise have
    #[expect(clippy::expect_used, reason = "the registry was just created above")]
    fn get_or_create(lua: &Lua) -> AppDataRef<'_, Self> {
        if lua.app_data_ref::<Self>().is_none() {
            lua.set_app_data(Self {
                getters: Arc::new(Mutex::new(HashMap::new())),
                setters: Arc::new(Mutex::new(HashMap::new())),
                methods: Arc::new(Mutex::new(HashMap::new())),
            });
        }
        lua.app_data_ref::<Self>()
            .expect("Missing InstanceRegistry in app data")
    }

    /**
        Inserts a method into the instance registry.

        # Errors

        - If the method already exists in the registry.
    */
    pub fn insert_method(
        lua: &Lua,
        class_name: &str,
        method_name: &str,
        method: LuaFunction,
    ) -> Result<(), InstanceRegistryError> {
        let registry = Self::get_or_create(lua);

        let mut methods = registry
            .methods
            .lock()
            .unwrap_or_else(PoisonError::into_inner);

        let class_methods = methods.entry(class_name.to_string()).or_default();
        if class_methods.contains_key(method_name) {
            return Err(InstanceRegistryError::MethodAlreadyExists {
                class_name: class_name.to_string(),
                method_name: method_name.to_string(),
            });
        }

        let key = lua
            .create_registry_value(method)
            .map_err(InstanceRegistryError::RegistryStore)?;
        class_methods.insert(method_name.to_string(), key);

        Ok(())
    }

    /**
        Inserts a property getter into the instance registry.

        # Errors

        - If the property already exists in the registry.
    */
    pub fn insert_property_getter(
        lua: &Lua,
        class_name: &str,
        property_name: &str,
        property_getter: LuaFunction,
    ) -> Result<(), InstanceRegistryError> {
        let registry = Self::get_or_create(lua);

        let mut getters = registry
            .getters
            .lock()
            .unwrap_or_else(PoisonError::into_inner);

        let class_getters = getters.entry(class_name.to_string()).or_default();
        if class_getters.contains_key(property_name) {
            return Err(InstanceRegistryError::PropertyAlreadyExists {
                class_name: class_name.to_string(),
                property_name: property_name.to_string(),
            });
        }

        let key = lua
            .create_registry_value(property_getter)
            .map_err(InstanceRegistryError::RegistryStore)?;
        class_getters.insert(property_name.to_string(), key);

        Ok(())
    }

    /**
        Inserts a property setter into the instance registry.

        # Errors

        - If the property already exists in the registry.
    */
    pub fn insert_property_setter(
        lua: &Lua,
        class_name: &str,
        property_name: &str,
        property_setter: LuaFunction,
    ) -> Result<(), InstanceRegistryError> {
        let registry = Self::get_or_create(lua);

        let mut setters = registry
            .setters
            .lock()
            .unwrap_or_else(PoisonError::into_inner);

        let class_setters = setters.entry(class_name.to_string()).or_default();
        if class_setters.contains_key(property_name) {
            return Err(InstanceRegistryError::PropertyAlreadyExists {
                class_name: class_name.to_string(),
                property_name: property_name.to_string(),
            });
        }

        let key = lua
            .create_registry_value(property_setter)
            .map_err(InstanceRegistryError::RegistryStore)?;
        class_setters.insert(property_name.to_string(), key);

        Ok(())
    }

    /**
        Finds a method in the instance registry.

        Returns `None` if the method is not found.
    */
    #[must_use]
    pub fn find_method(lua: &Lua, instance: &Instance, method_name: &str) -> Option<LuaFunction> {
        let registry = Self::get_or_create(lua);
        let methods = registry
            .methods
            .lock()
            .unwrap_or_else(PoisonError::into_inner);

        class_name_chain(&instance.class_name)
            .iter()
            .find_map(|class_name| {
                methods
                    .get(class_name.as_str())
                    .and_then(|class_methods| class_methods.get(method_name))
                    .and_then(|key| lua.registry_value::<LuaFunction>(key).ok())
            })
    }

    /**
        Finds a property getter in the instance registry.

        Returns `None` if the property getter is not found.
    */
    #[must_use]
    pub fn find_property_getter(
        lua: &Lua,
        instance: &Instance,
        property_name: &str,
    ) -> Option<LuaFunction> {
        let registry = Self::get_or_create(lua);
        let getters = registry
            .getters
            .lock()
            .unwrap_or_else(PoisonError::into_inner);

        class_name_chain(&instance.class_name)
            .iter()
            .find_map(|class_name| {
                getters
                    .get(class_name.as_str())
                    .and_then(|class_getters| class_getters.get(property_name))
                    .and_then(|key| lua.registry_value::<LuaFunction>(key).ok())
            })
    }

    /**
        Finds a property setter in the instance registry.

        Returns `None` if the property setter is not found.
    */
    #[must_use]
    pub fn find_property_setter(
        lua: &Lua,
        instance: &Instance,
        property_name: &str,
    ) -> Option<LuaFunction> {
        let registry = Self::get_or_create(lua);
        let setters = registry
            .setters
            .lock()
            .unwrap_or_else(PoisonError::into_inner);

        class_name_chain(&instance.class_name)
            .iter()
            .find_map(|class_name| {
                setters
                    .get(class_name.as_str())
                    .and_then(|class_setters| class_setters.get(property_name))
                    .and_then(|key| lua.registry_value::<LuaFunction>(key).ok())
            })
    }
}
