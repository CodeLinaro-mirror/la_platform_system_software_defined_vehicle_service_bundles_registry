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
//! Service Bundles Registry agent device integration tests.

mod tests_utilities;

#[cfg(test)]
mod tests {
    use crate::tests_utilities::assert_eq_service_bundle_metadata;
    use crate::tests_utilities::get_expected_service_bundles;
    use crate::tests_utilities::get_invalid_bundles_package;
    use std::collections::HashMap;
    use google_sdv_service_bundles_registry::aidl::google::sdv::service_bundles_registry::IRegistry::{
        BpRegistry, IRegistry,
    };

    #[test]
    fn test_service_bundles_registry_binder_registered() {
        // WHEN
        let service_bundles_registry = get_service_bundles_registry();
        // THEN
        assert!(service_bundles_registry.is_ok());
    }

    #[test]
    fn test_service_bundles_registry_available_bundles_no_errors() {
        // GIVEN
        let service_bundles_registry = get_service_bundles_registry().unwrap();
        // WHEN
        let available_service_bundles =
            service_bundles_registry.getAvailableServiceBundlesMetadata();
        // THEN
        assert!(
            available_service_bundles.is_ok(),
            "Error getting available service bundles: {available_service_bundles:#?}"
        );
    }

    #[test]
    fn test_service_bundles_registry_available_bundles_has_no_duplicates() {
        // GIVEN
        let service_bundles_registry = get_service_bundles_registry().unwrap();
        let available_service_bundles =
            service_bundles_registry.getAvailableServiceBundlesMetadata().unwrap();
        // WHEN
        let available_service_bundles_map = available_service_bundles
            .clone()
            .into_iter()
            .map(|bundle|
            // key
            ((bundle.packageName.clone(), bundle.name.clone()),
            //value
            bundle))
            .collect::<HashMap<_, _>>();
        // THEN
        assert!(
            available_service_bundles.len() == available_service_bundles_map.len(),
            concat!(
                "Available service contains (package+name) duplicates:\n",
                "Available service bundles:\n{:#?}\n",
                "Result map:\n{:#?}"
            ),
            available_service_bundles,
            available_service_bundles_map
        );
    }

    #[test]
    fn test_service_bundles_registry_available_bundles_found_all_expected_bundles() {
        // GIVEN
        let mut expected_service_bundles = get_expected_service_bundles();
        let service_bundles_registry = get_service_bundles_registry().unwrap();
        // WHEN
        let mut available_service_bundles = service_bundles_registry
            .getAvailableServiceBundlesMetadata()
            .unwrap()
            .clone()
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
    fn test_service_bundles_registry_available_bundles_no_invalid_bundles() {
        // GIVEN
        let (invalid_bundles_packages, allowed_bundle) = get_invalid_bundles_package();
        let service_bundles_registry = get_service_bundles_registry().unwrap();
        // WHEN
        let available_service_bundles =
            service_bundles_registry.getAvailableServiceBundlesMetadata().unwrap();
        // THEN
        let bundles_from_invalid_bundles_packages = available_service_bundles
            .iter()
            .filter_map(|b| (b.packageName == invalid_bundles_packages).then_some(b.clone()))
            .collect::<Vec<_>>();
        assert!(
            bundles_from_invalid_bundles_packages.len() == 1,
            "Only one allowed service bundle {allowed_bundle:#?} should be in {available_service_bundles:#?}"
        );
        assert_eq!(bundles_from_invalid_bundles_packages[0], allowed_bundle);
    }

    //////////////////////////////////////////////
    //   Testing utility functions.             //
    //////////////////////////////////////////////

    /// Gets IRegistry binder service.
    fn get_service_bundles_registry() -> binder::Result<binder::Strong<dyn IRegistry>> {
        let descriptor = <BpRegistry as IRegistry>::get_descriptor().to_owned() + "/default";
        let expect_str = "Unable to find {descriptor}";
        Ok(binder::wait_for_interface(&descriptor).expect(expect_str))
    }
}
