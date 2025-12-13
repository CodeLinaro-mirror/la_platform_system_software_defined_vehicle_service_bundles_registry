//
// Copyright (C) 2024 The Android Open Source Project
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
//! # [ServiceBundlesRegistry] is a top-level entity
//! for storing all the registry entities like Binder, managers.
use binder::RegistryBinder;
use manager::ServiceBundlesManager;
use std::sync::Arc;

// Different representations of a service bundles metadata.
pub mod metadata;
// Service bundles manager stores all the service bundles metadata,
// verifies specific SDV rules and allows querying all and/or specific metadata.
pub mod manager;
// AIDL/Binder agent interfaces implementation and registration.
pub mod binder;

/// Service Bundles Registry agent.
/// Creates Agent binder interface and bind it to the [ServiceBundlesManager].
pub struct ServiceBundlesRegistry {
    provider: Arc<ServiceBundlesManager>,
}

#[allow(clippy::new_without_default)]
impl ServiceBundlesRegistry {
    /// Creates an empty new Service Bundles Registry.
    pub fn new() -> Self {
        Self { provider: ServiceBundlesManager::new() }
    }

    /// Starts the agent execution and initializes [IRegistry] binder.
    pub fn start_agent(&mut self) -> anyhow::Result<()> {
        RegistryBinder::register(Arc::clone(&self.provider))?;
        RegistryBinder::execute();
        Ok(())
    }
}
