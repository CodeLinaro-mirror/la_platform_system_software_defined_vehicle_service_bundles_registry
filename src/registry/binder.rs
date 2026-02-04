//
// Copyright (C) 2025 The Android Open Source Project
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//      http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.
//
//! [RegistryBinder] is an AIDL/Binder [IRegistry] interface implementation.

use super::manager::ServiceBundlesManager;
use anyhow::{Context, Result};
use log::debug;
use std::sync::Arc;
use tracing::Level;
// AIDL/Binder generated interfaces and code.
use google_sdv_service_bundles_registry::aidl::google::sdv::service_bundles_registry::{
    IRegistry::{BnRegistry, BpRegistry, IRegistry},
    ServiceBundleMetadata::ServiceBundleMetadata,
};

/// [RegistryBinder] implements the AIDL/Binder IRegistry interface.
/// It does not store any metadata itself, but delegates querying to [ServiceBundlesManager].
pub struct RegistryBinder {
    agent: Arc<ServiceBundlesManager>,
}

impl RegistryBinder {
    /// Private [RegistryBinder] construction.
    /// The object will be created as a part of [RegistryBinder::register] call.
    fn new(agent: Arc<ServiceBundlesManager>) -> Self {
        RegistryBinder { agent }
    }

    /// Triggers the [RegistryBinder] registration.
    #[tracing::instrument(name = "Registering IRegistry Binder")]
    pub fn register(agent: Arc<ServiceBundlesManager>) -> Result<()> {
        binder::ProcessState::start_thread_pool();
        let identifier = Self::registry_descriptor();
        debug!("Registering binder {identifier}");
        let registry = RegistryBinder::new(agent);
        let defaults = binder::BinderFeatures::default();
        let binder_service = BnRegistry::new_binder(registry, defaults);
        binder::add_service(&identifier, binder_service.as_binder())
            .context("Failed to register {identifier}")
    }

    /// Joins the binder thread pool.
    pub fn execute() {
        log::debug!("sdv_service_bundles_registry_agent has started successfully");
        if let Err(e) =
            rustutils::android::system_properties::write("ro.sdv.sbr.state.ready", "true")
        {
            log::error!("Couldn't write property 'ro.sdv.sbr.state.ready': {e}");
        }
        tracing::event!(
            Level::DEBUG,
            "sdv_service_bundles_registry_agent has started successfully"
        );

        binder::ProcessState::join_thread_pool();
    }

    fn registry_descriptor() -> String {
        <BpRegistry as IRegistry>::get_descriptor().to_owned() + "/default"
    }
}

/// Implement the binder::Interface and enforce Sync/Send requirements.
impl binder::Interface for RegistryBinder {}

/// Implement the [IRegistry] binder methods.
impl IRegistry for RegistryBinder {
    /// Gets all the valid service bundles metadata.
    #[allow(non_snake_case)]
    fn getAvailableServiceBundlesMetadata(&self) -> binder::Result<Vec<ServiceBundleMetadata>> {
        Ok(self.agent.get_available_service_bundles_metadata())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_registry_descriptor() {
        assert_eq!(
            RegistryBinder::registry_descriptor(),
            "google.sdv.service_bundles_registry.IRegistry/default"
        );
    }
}
