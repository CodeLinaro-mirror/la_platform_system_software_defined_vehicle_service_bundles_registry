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
/// Validation and filtering of Service bundles metadata loaded from system files.
mod file_path_validator;
mod name_validator;
mod package_validator;

use anyhow::Result;
use log::warn;
use std::collections::HashSet;

use crate::registry::metadata::ServiceBundleMetadata;
use file_path_validator::FilePathValidator;
use name_validator::ServiceBundleNameValidator;
use package_validator::ServiceBundlePackageValidator;
use rayon::prelude::*;

/// Service Bundle Metadata filter.
pub struct MetadataValidityFilter {}

impl MetadataValidityFilter {
    /// Filters SDV service bundles metadata according to SDV rules.
    #[tracing::instrument(name = "Filtering found metadata", fields(count = loaded_metadata.len()))]
    pub fn filter(loaded_metadata: Vec<ServiceBundleMetadata>) -> HashSet<ServiceBundleMetadata> {
        Self::filter_duplicates(loaded_metadata)
            .into_iter()
            .par_bridge() // Converts the sequential iterator to a parallel one
            // Validate the mandatory fields and filter out invalid metadata.
            .filter_map(Self::filter_metadata)
            .collect::<HashSet<_>>()
    }

    /// Filter metadata duplicates and log errors.
    fn filter_duplicates(
        loaded_metadata: Vec<ServiceBundleMetadata>,
    ) -> HashSet<ServiceBundleMetadata> {
        let mut result = HashSet::with_capacity(loaded_metadata.len());
        let mut duplicates = Vec::with_capacity(loaded_metadata.len() / 2);
        for m in loaded_metadata {
            // Replacing (instead of inserting) the new metadata in the set.
            // This allows to get the previously inserted value, which is a duplicate.
            if let Some(prev_value) = result.replace(m) {
                warn!("Found metadata duplicate: {prev_value:?}");
                // Save the previously inserted value for cleaning all duplicates later on.
                duplicates.push(prev_value);
            }
        }
        for m in &duplicates {
            // Taking value instead of removing to log the filtered out metadata.
            if let Some(duplicate) = result.take(m) {
                warn!("Removing metadata duplicate: {duplicate:?}")
            };
        }
        result
    }

    /// Filter metadata and log errors.
    fn filter_metadata(metadata: ServiceBundleMetadata) -> Option<ServiceBundleMetadata> {
        // Filter the valid metadata with valid mandatory fields.
        Self::sanitize_metadata(metadata.clone())
            // Log errors.
            .inspect_err(|error| {
                warn!(
                    "Metadata validation error for service bundle '{}.{}': {error:#?}",
                    metadata.package_name, metadata.name
                )
            })
            .ok()
    }

    /// Sanitizes the service bundle [metadata] fields and inspect optional fields.
    fn sanitize_metadata(mut metadata: ServiceBundleMetadata) -> Result<ServiceBundleMetadata> {
        // Validator for all the [metadata] fields with a relation to the apex root folder.
        let paths_validator = FilePathValidator::new(&metadata.apex_path);
        // Name validation.
        ServiceBundleNameValidator::validate(&metadata.name)?;
        // Package validation.
        ServiceBundlePackageValidator::validate(&metadata.package_name)?;
        // Native library path validation.
        paths_validator.validate(&metadata.native_library_path)?;

        // Inspect and clean up optional field(s).
        Self::inspect_optional_metadata(&paths_validator, &mut metadata);
        // Metadata is valid when errors are removed from optional field(s).
        Ok(metadata)
    }

    /// Inspects the service bundle [metadata] fields and clean any errors.
    fn inspect_optional_metadata(
        path_validator: &FilePathValidator,
        metadata: &mut ServiceBundleMetadata,
    ) {
        // Scheduling config path validation with cleanup.
        if let Err(e) = path_validator.validate_optional(&metadata.scheduling_config_path) {
            warn!("Scheduling configuration path is invalid: {e:#?}");
            // Remove invalid config path.
            metadata.scheduling_config_path = None;
        };

        // Orchestration config path validation with cleanup.
        if let Err(e) = path_validator.validate_optional(&metadata.orchestration_config_path) {
            warn!("Orchestration configuration path is invalid: {e:#?}");
            // Remove invalid orchestration config path.
            metadata.orchestration_config_path = None;
        };

        // ACL policy path validation with cleanup.
        if let Err(e) = path_validator.validate_optional(&metadata.access_control_list_policy_path)
        {
            warn!("ACL policy path is invalid: {e:#?}");
            // Remove invalid ACL policy path.
            metadata.access_control_list_policy_path = None;
        };

        if let Err(e) =
            path_validator.validate_optional(&metadata.configuration_calibration_config_path)
        {
            warn!("Configuration and Calibration config path is invalid: {e:#?}");
            // Remove invalid configuration and calibrration config path.
            metadata.configuration_calibration_config_path = None;
        };

        if let Err(e) = path_validator.validate_optional(&metadata.user_config_path) {
            warn!("User Configuration path is invalid: {e:#?}");
            // Remove invalid User config path.
            metadata.user_config_path = None;
        };
        if let Err(e) = path_validator.validate_optional(&metadata.health_config_path) {
            warn!("Health configuration path is invalid: {e:#?}");
            // Remove invalid Health config path.
            metadata.health_config_path = None;
        };

        // Diagnostics config path validation with cleanup.
        if let Err(e) = path_validator.validate_optional(&metadata.diagnostics_config_path) {
            warn!("Diagnostics configuration path is invalid: {e:#?}");
            // Remove invalid diagnostics config path.
            metadata.diagnostics_config_path = None;
        }

        // Vsidl config path validation with cleanup.
        if let Err(e) = path_validator.validate_optional(&metadata.vsidl_schemas_path) {
            warn!("Vsidl configuration path is invalid: {e:#?}");
            // Remove invalid VSIDL schemas path.
            metadata.vsidl_schemas_path = None;
        }

        // SOME/IP config path validation with cleanup.
        if let Err(e) = path_validator.validate_optional(&metadata.external_protocol_mapping_path) {
            warn!("SOME/IP configuration path is invalid: {e:#?}");
            // Remove invalid SOME/IP config path.
            metadata.external_protocol_mapping_path = None;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;
    use std::fs::File;
    use std::io::Write;
    use std::path::PathBuf;
    use tempfile::tempdir;
    use tempfile::TempDir;

    //////////////////////////////////////////////
    //  Testing inspect_optional_metadata().    //
    //////////////////////////////////////////////

    #[test]
    fn test_inspect_optional_metadata() {
        // GIVEN
        let (tmp_dir, mut metadata) = create_correct_metadata();
        let validator = FilePathValidator::new(tmp_dir.path());
        let metadata_clone = metadata.clone();
        // WHEN
        MetadataValidityFilter::inspect_optional_metadata(&validator, &mut metadata);
        // THEN
        deep_comparison_assert(&metadata_clone, &metadata);
    }

    //////////////////////////////////////////////
    //  Testing sanitize_metadata().            //
    //////////////////////////////////////////////

    #[test]
    fn test_sanitize_metadata_correct() {
        // GIVEN
        let (_tmp_dir, correct_metadata) = create_correct_metadata();
        // WHEN
        let result = MetadataValidityFilter::sanitize_metadata(correct_metadata.clone());
        // THEN
        assert!(result.is_ok(), "Result: {result:#?}");
        deep_comparison_assert(&result.unwrap(), &correct_metadata);
    }

    //////////////////////////////////////////////
    //  Testing filter_duplicates().            //
    //////////////////////////////////////////////

    #[test]
    fn test_filter_duplicates_with_empty_metadata() {
        // WHEN
        let result = MetadataValidityFilter::filter_duplicates(Vec::new());
        // THEN
        assert_eq!(result.len(), 0);
    }

    #[test]
    fn test_filter_duplicates_with_one_metadata() {
        // GIVEN
        let (_tmp_dir, metadata) = create_correct_metadata();
        let metadata_vector = vec![metadata.clone()];
        // WHEN
        let result = MetadataValidityFilter::filter_duplicates(metadata_vector);
        // THEN
        assert_eq!(result.len(), 1);
        deep_comparison_assert(result.get(&metadata).unwrap(), &metadata);
    }

    #[test]
    fn test_filter_duplicates_with_duplicates() {
        // GIVEN
        let (_tmp_dir, duplicate) = create_correct_metadata();
        let duplicate2 = duplicate.clone();
        let duplicate3 = ServiceBundleMetadata {
            name: duplicate.name.clone(),
            package_name: duplicate.package_name.clone(),
            ..ServiceBundleMetadata::default()
        };
        let metadata_with_different_name = ServiceBundleMetadata {
            name: duplicate.name.clone() + "different",
            package_name: duplicate.package_name.clone(),
            ..ServiceBundleMetadata::default()
        };
        let metadata_with_different_package = ServiceBundleMetadata {
            name: duplicate.name.clone(),
            package_name: duplicate.package_name.clone() + "different",
            ..ServiceBundleMetadata::default()
        };
        let different_metadata = ServiceBundleMetadata {
            name: duplicate.name.clone() + "different",
            package_name: duplicate.package_name.clone() + "different",
            ..ServiceBundleMetadata::default()
        };
        let metadata_vector = vec![
            different_metadata.clone(),
            duplicate,
            metadata_with_different_name.clone(),
            duplicate2,
            metadata_with_different_package.clone(),
            duplicate3,
        ];
        // WHEN
        let result = MetadataValidityFilter::filter_duplicates(metadata_vector);
        // THEN
        assert_eq!(result.len(), 3);
        deep_comparison_assert(
            result.get(&metadata_with_different_name).unwrap(),
            &metadata_with_different_name,
        );
        deep_comparison_assert(
            result.get(&metadata_with_different_package).unwrap(),
            &metadata_with_different_package,
        );
        deep_comparison_assert(result.get(&different_metadata).unwrap(), &different_metadata);
    }

    //////////////////////////////////////////////
    //     Testing filtering our errors.        //
    //////////////////////////////////////////////

    #[test]
    fn test_filtering_metadata_correct() {
        // GIVEN
        let (_tmp_dir, correct_metadata) = create_correct_metadata();
        // WHEN
        let result = MetadataValidityFilter::filter_metadata(correct_metadata.clone());
        // THEN
        assert!(result.is_some(), "Result: {result:#?}");
        deep_comparison_assert(&result.unwrap(), &correct_metadata);
    }

    //////////////////////////////////////////////
    //     Testing filter all method.           //
    //////////////////////////////////////////////

    #[test]
    fn test_filter() {
        // GIVEN
        let (_tmp_dir, metadata) = create_correct_metadata();
        // WHEN
        let result = MetadataValidityFilter::filter(vec![metadata.clone()]);
        // THEN
        assert_eq!(result.len(), 1, "Result: {result:#?}");
        // find a copy of stored metadata
        let stored_value = result.get(&metadata).unwrap();
        deep_comparison_assert(stored_value, &metadata);
    }

    //////////////////////////////////////////////
    //   Testing utility functions.             //
    //////////////////////////////////////////////

    // Create a temporal directory with the correct metadata structure,
    // including library and configuration path(s) to existing files.
    fn create_correct_metadata() -> (TempDir, ServiceBundleMetadata) {
        let tmp_dir = tempdir().unwrap();
        let library_path = create_temporary_file(&tmp_dir, "the-best-service-bundle-ever.so");
        let scheduling_config_path = create_temporary_file(&tmp_dir, "scheduling.textproto");
        let log_tag = String::from("log_tag");
        let orch_config_path = create_temporary_file(&tmp_dir, "orchestrator.textproto");
        let access_control_list_policy_path =
            create_temporary_file(&tmp_dir, "acl_policy.textproto");
        let configuration_calibration_config_path =
            create_temporary_file(&tmp_dir, "concal.textproto");
        let user_config_path = create_temporary_file(&tmp_dir, "up.textproto");
        let health_config_path = create_temporary_file(&tmp_dir, "hm.textproto");
        let diag_config_path = create_temporary_file(&tmp_dir, "diagnostics.textproto");
        let vsidl_schemas_path = create_temporary_file(&tmp_dir, "vsidl_config.textproto");
        let external_protocol_mapping_path = create_temporary_file(&tmp_dir, "someip.textproto");

        let metadata = ServiceBundleMetadata {
            name: "ServiceBundleName".to_string(),
            version_number: 42,
            version_name: String::from("v42 final"),
            package_name: String::from("com.sdv.sample.service_bundle"),
            // Set the apex path to the temporal directory [tmp_dir]. This allows validation of
            // path fields (like [native_library_path], [orchestration_config_path] and [access_control_list_policy_path])
            // against this path.
            apex_path: tmp_dir.path().into(),
            native_library_path: library_path,
            scheduling_config_path: Some(scheduling_config_path),
            log_tag: Some(log_tag),
            orchestration_config_path: Some(orch_config_path),
            access_control_list_policy_path: Some(access_control_list_policy_path),
            configuration_calibration_config_path: Some(configuration_calibration_config_path),
            user_config_path: Some(user_config_path),
            health_config_path: Some(health_config_path),
            diagnostics_config_path: Some(diag_config_path),
            vsidl_schemas_path: Some(vsidl_schemas_path),
            external_protocol_mapping_path: Some(external_protocol_mapping_path),
            custom_metadata: HashMap::from([
                (String::from("a"), String::from("b")),
                (String::from("c"), String::from("d")),
            ]),
        };
        (tmp_dir, metadata)
    }

    fn create_temporary_file(dir: &TempDir, name: &str) -> PathBuf {
        let new_file_path = dir.path().join(name);
        let mut tmp_file = File::create(new_file_path.clone()).unwrap();
        writeln!(tmp_file, ".").unwrap();
        new_file_path
    }

    fn deep_comparison_assert(first: &ServiceBundleMetadata, second: &ServiceBundleMetadata) {
        assert_eq!(first.name, second.name);
        assert_eq!(first.version_number, second.version_number);
        assert_eq!(first.version_name, second.version_name);
        assert_eq!(first.package_name, second.package_name);
        assert_eq!(first.apex_path, second.apex_path);
        assert_eq!(first.native_library_path, second.native_library_path);
        assert_eq!(first.scheduling_config_path, second.scheduling_config_path);
        assert_eq!(first.log_tag, second.log_tag);
        assert_eq!(first.orchestration_config_path, second.orchestration_config_path);
        assert_eq!(first.access_control_list_policy_path, second.access_control_list_policy_path);
        assert_eq!(
            first.configuration_calibration_config_path,
            second.configuration_calibration_config_path
        );
        assert_eq!(first.user_config_path, second.user_config_path);
        assert_eq!(first.health_config_path, second.health_config_path);
        assert_eq!(first.diagnostics_config_path, second.diagnostics_config_path);
        assert_eq!(first.vsidl_schemas_path, second.vsidl_schemas_path);
        assert_eq!(first.external_protocol_mapping_path, second.external_protocol_mapping_path);
        assert_eq!(first.custom_metadata, second.custom_metadata);
    }
}
