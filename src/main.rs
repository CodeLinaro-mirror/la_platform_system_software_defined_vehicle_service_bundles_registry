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
//! # SDV Service Bundles registry agent main execution function.
//!
//! Service Bundles Registry is a SDV Agent with a responsibility to:
//! * Scan, detect and cache the locally available SDV Service Bundles meta-data.
//! * Verify the security restrictions for locally available SDV Service Bundles.
//! * Provide the cached meta-data to a limited set of SDV Agents and SDV Automotive Services.
//!
//! Other SDV Agents shall use the [IRegistry.aidl] to query the service bundles metadata.

use log::{info, warn};
/// Exporting registry to be tested by integration test.
pub mod registry;

/// Main function for the Service Bundles Registry agent to run.
fn main() -> anyhow::Result<()> {
    sdv_log::init_logger("service_bundles_registry")?;
    info!("Service Bundles Registry is running.");
    // Tracing collection (even for early boot) is initialized ~500ms later than the Registry.
    // To gather the startup tracing we need to postpone the metadata scanning by using
    // std::thread::sleep(std::time::Duration::from_millis(800));
    if let Err(err) = sdv_tracing::try_init_tracing() {
        warn!("Failed to init service bundles registry tracing: {err}");
    }
    let mut registry = registry::ServiceBundlesRegistry::new();
    let result = registry.start_agent();
    info!("Service Bundles Registry is shutting down.");
    result
}
