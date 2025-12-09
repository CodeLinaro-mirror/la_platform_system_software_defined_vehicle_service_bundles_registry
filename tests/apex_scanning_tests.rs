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
//! Service Bundles Registry integration test for scanning apexes
//! and loading metadata for the expected set of service bundles.

mod tests_utilities;

#[cfg(test)]
mod tests {
    use crate::tests_utilities::assert_eq_service_bundle_metadata;
    use crate::tests_utilities::get_expected_service_bundles;
    use crate::tests_utilities::get_invalid_bundles_package;
    use sdv_service_bundles_registry::registry::manager::ServiceBundlesManager;
    use std::collections::HashMap;

    #[test]
    fn test_service_bundles_manager_scan_apexes_and_found_all_expected_bundles() {
        // GIVEN
        let mut expected_service_bundles = get_expected_service_bundles();
        let manager = ServiceBundlesManager::new();
        // WHEN
        let mut available_service_bundles = manager
            .get_available_service_bundles_metadata()
            .into_iter()
            .map(|bundle|
            // key
            ((bundle.packageName.clone(), bundle.name.clone()),
            //value
            bundle))
            .collect::<HashMap<_, _>>();
        // THEN
        for (key, expected_bundle) in &mut expected_service_bundles {
            let available_bundle = available_service_bundles.get_mut(key);
            assert!(
                available_bundle.is_some(),
                "Service bundle [{}#{}] not found in:\n{available_service_bundles:#?}",
                expected_bundle.packageName,
                expected_bundle.name
            );
            assert_eq_service_bundle_metadata(available_bundle.unwrap(), expected_bundle);
        }
    }

    #[test]
    fn test_service_bundles_manager_scan_apexes_and_not_found_invalid_bundles() {
        // GIVEN
        let (invalid_bundles_packages, allowed_bundle) = get_invalid_bundles_package();
        let manager = ServiceBundlesManager::new();
        // WHEN
        let available_service_bundles = manager.get_available_service_bundles_metadata();
        // THEN
        let bundles_from_invalid_bundles_packages = available_service_bundles
            .iter()
            .filter_map(|bundle| {
                (bundle.packageName == invalid_bundles_packages).then_some(bundle.clone())
            })
            .collect::<Vec<_>>();
        assert!(
            bundles_from_invalid_bundles_packages.len() == 1,
            "Only one allowed service bundle {allowed_bundle:#?} should be in {available_service_bundles:#?}"
        );
        assert_eq!(bundles_from_invalid_bundles_packages[0], allowed_bundle);
    }
}
