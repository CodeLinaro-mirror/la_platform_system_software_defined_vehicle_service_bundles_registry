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
//! [ServiceBundlesManager] stores all the loaded and filtered service bundles metadata.

// Module for loading the data from the available apexes.
mod loaders;
// Module for verifying the validity of loaded metadata.
mod validity_filter;

use log::{debug, trace};
use std::collections::HashSet;
use std::sync::Arc;

// Internal representation of service bundles metadata.
use super::metadata::ServiceBundleMetadata as InternalServiceBundleMetadata;
// Binder representation of service bundles metadata.
use google_sdv_service_bundles_registry::aidl::google::sdv::service_bundles_registry::ServiceBundleMetadata::ServiceBundleMetadata as BinderServiceBundleMetadata;

// Apex scanner for SDV manifests.
use loaders::apex_scanner::ApexScanner;
// Loader for metadata in internal format.
use loaders::metadata_loader::ServiceBundlesMetadataLoader;
// Metadata validation and filtering.
use validity_filter::MetadataValidityFilter;

/// Container for all the loaded service bundles metadata.
#[derive(Debug)]
pub struct ServiceBundlesManager {
    // Originally loaded set of service bundles metadata.
    _bundles_set: HashSet<InternalServiceBundleMetadata>,
    // Copy of the original data for fast sending to clients.
    bundles_vec: Vec<BinderServiceBundleMetadata>,
}

impl ServiceBundlesManager {
    /// Creates the manager and fetch all the available metadata.
    #[tracing::instrument(name = "ServiceBundlesManager creation")]
    pub fn new() -> Arc<Self> {
        let bundles_set = Self::fetch_meta_data();
        let bundles_vec = bundles_set
            .iter()
            .filter_map(|i: &InternalServiceBundleMetadata| {
                BinderServiceBundleMetadata::try_from(i).ok()
            })
            .collect();

        Arc::new(Self { _bundles_set: bundles_set, bundles_vec })
    }

    /// Fetches all the available metadata in the [APEX_ROOT_FOLDER].
    #[tracing::instrument(name = "Fetching all service bundles metadata")]
    fn fetch_meta_data() -> HashSet<InternalServiceBundleMetadata> {
        debug!("Scanning available service bundles in {}", loaders::constants::APEX_ROOT_FOLDER);
        let sdv_bundles_manifests = ApexScanner::scan(loaders::constants::APEX_ROOT_FOLDER);
        let loaded_metadata = ServiceBundlesMetadataLoader::load(sdv_bundles_manifests);
        trace!("Filtering loaded service bundles: {loaded_metadata:?}");
        let filtered_metadata = MetadataValidityFilter::filter(loaded_metadata);
        debug!("Available service bundles metadata: {filtered_metadata:?}");
        filtered_metadata
    }

    /// Gets all the valid service bundles metadata.
    #[tracing::instrument(name = "Returning all available service bundles metadata", skip(self))]
    pub fn get_available_service_bundles_metadata(&self) -> Vec<BinderServiceBundleMetadata> {
        trace!("Returning service bundles metadata: {:#?}", &self.bundles_vec);
        self.bundles_vec.clone()
    }
}
