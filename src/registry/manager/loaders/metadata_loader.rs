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
//! Module for loading sdv service bundles manifests from apexes.

use log::{debug, warn};
use rayon::prelude::*;
use std::path::Path;

// protobuf representation of metadata loaded from apex.
use crate::registry::metadata::proto_manifest::ProtobufServiceBundlesManifest;
// Internal representation of metadata.
use crate::registry::metadata::ServiceBundleMetadata as InternalServiceBundleMetadata;
// Scanning and loading specific constants.
use super::constants::SDV_MANIFEST_TEXTPROTO_FILENAME;
// Sdv apex simplified structure with paths to the apex folder and manifest file.
use super::apex_scanner::SdvApex;

/// Loader of the sdv service bundles metadata manifests.
pub struct ServiceBundlesMetadataLoader {}

impl ServiceBundlesMetadataLoader {
    /// Loads all the SDV service bundles metadata within provided [sdv_apex.manifest_path].
    #[tracing::instrument(name = "Loading found metadata", skip(sdv_apexes), fields(count = sdv_apexes.len()))]
    pub fn load(sdv_apexes: Vec<SdvApex>) -> Vec<InternalServiceBundleMetadata> {
        debug!("Loading available service bundles from {sdv_apexes:#?}");
        sdv_apexes
            .into_par_iter()
            .filter_map(|sdv_apex| Self::read_apex_metadata(&sdv_apex))
            // Apex may contain several service bundles, - flatten all of them.
            .flatten()
            .collect()
    }

    /// Reads metadata from [sdv_apex] in one of the supported formats.
    fn read_apex_metadata(sdv_apex: &SdvApex) -> Option<Vec<InternalServiceBundleMetadata>> {
        let manifest_path = &sdv_apex.manifest_path;
        debug!("Loading metadata from {manifest_path:#?}");
        match manifest_path {
            path if path.ends_with(SDV_MANIFEST_TEXTPROTO_FILENAME) => {
                Self::read_textproto_metadata(sdv_apex)
            }
            path => {
                warn!("Unknown manifest format: {path:#?}");
                None
            }
        }
    }

    /// Reads textproto metadata from [sdv_apex].
    fn read_textproto_metadata(sdv_apex: &SdvApex) -> Option<Vec<InternalServiceBundleMetadata>> {
        let manifest_path = &sdv_apex.manifest_path;
        // TODO(b/287591717): can we add protobuf extensions to ApexManifest proto, so that SDV
        // service bundles can include metadata in the same file?
        match ProtobufServiceBundlesManifest::new(manifest_path) {
            Ok(result) => Self::convert_bundles(result.service_bundles, sdv_apex),
            Err(err) => {
                warn!("Failed to parse {}.\n {err:#?}", manifest_path.display());
                None
            }
        }
    }

    /// Converts loaded metadata into vector of [InternalServiceBundleMetadata].
    fn convert_bundles<LoadedMetadata>(
        service_bundles: Vec<LoadedMetadata>,
        sdv_apex: &SdvApex,
    ) -> Option<Vec<InternalServiceBundleMetadata>>
    where
        LoadedMetadata: TryInto<InternalServiceBundleMetadata, Error = anyhow::Error>,
    {
        let result: Vec<_> = service_bundles
            .into_iter()
            // Convert from manifest to internal metadata format and filter out loading errors.
            .filter_map(Self::convert_with_logging)
            // Set the apex path to the [InternalServiceBundleMetadata].
            .map(|mut metadata| {
                metadata.apex_path.clone_from(&sdv_apex.apex_path);
                metadata.package_name.clone_from(&sdv_apex.apex_name);
                metadata.native_library_path =
                    Path::join(&sdv_apex.apex_path, metadata.native_library_path);
                metadata.scheduling_config_path = metadata
                    .scheduling_config_path
                    .map(|relative_path| Path::join(&sdv_apex.apex_path, relative_path));
                metadata.orchestration_config_path = metadata
                    .orchestration_config_path
                    .map(|relative_path| Path::join(&sdv_apex.apex_path, relative_path));
                metadata.access_control_list_policy_path = metadata
                    .access_control_list_policy_path
                    .map(|relative_path| Path::join(&sdv_apex.apex_path, relative_path));
                metadata.configuration_calibration_config_path = metadata
                    .configuration_calibration_config_path
                    .map(|relative_path| Path::join(&sdv_apex.apex_path, relative_path));
                metadata.user_config_path = metadata
                    .user_config_path
                    .map(|relative_path| Path::join(&sdv_apex.apex_path, relative_path));
                metadata.health_config_path = metadata
                    .health_config_path
                    .map(|relative_path| Path::join(&sdv_apex.apex_path, relative_path));
                metadata.diagnostics_config_path = metadata
                    .diagnostics_config_path
                    .map(|relative_path| Path::join(&sdv_apex.apex_path, relative_path));
                metadata.vsidl_schemas_path = metadata
                    .vsidl_schemas_path
                    .map(|relative_path| Path::join(&sdv_apex.apex_path, relative_path));
                metadata.external_protocol_mapping_path = metadata
                    .external_protocol_mapping_path
                    .map(|relative_path| Path::join(&sdv_apex.apex_path, relative_path));

                metadata
            })
            .collect();
        // Return only non-empty list of bundles, otherwise None.
        (!result.is_empty()).then_some(result)
    }

    /// Converts one loaded metadata item into [InternalServiceBundleMetadata] or logs errors.
    fn convert_with_logging<LoadedMetadata>(
        service_bundle: LoadedMetadata,
    ) -> Option<InternalServiceBundleMetadata>
    where
        LoadedMetadata: TryInto<InternalServiceBundleMetadata, Error = anyhow::Error>,
    {
        service_bundle
            .try_into()
            .map_err(|err: LoadedMetadata::Error| warn!("Conversion error : {err:#?}"))
            .ok()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;
    use std::fs::create_dir_all;
    use std::fs::File;
    use std::io::Write;
    use tempfile::tempdir;
    use tempfile::TempDir;

    #[test]
    fn test_loading_empty_vector() {
        // WHEN
        let result = ServiceBundlesMetadataLoader::load(Vec::new());
        // THEN
        assert!(result.is_empty());
    }

    #[test]
    fn test_loading_basic_apexes() {
        // GIVEN
        let apex1_name = "";
        let sb1_name = "";
        let apex2_name = "com.sdv.google";
        let sb2_name = "SampleServiceBundle";
        let apex3_name = "sample";
        let sb3_name = "AnotherBundleName";

        let (_tmp_dir, apexes) = create_sdv_apexes(vec![
            // valid, protobuf based, empty name
            (apex1_name, SDV_MANIFEST_TEXTPROTO_FILENAME, "sdv_service_bundle_metadata {}"),
            // valid, protobuf based, some name
            (
                apex2_name,
                SDV_MANIFEST_TEXTPROTO_FILENAME,
                &format!("sdv_service_bundle_metadata {{ name: \"{sb2_name}\" }}"),
            ),
            // valid, protobuf based, some different name
            (
                apex3_name,
                SDV_MANIFEST_TEXTPROTO_FILENAME,
                &format!("sdv_service_bundle_metadata {{ name: \"{sb3_name}\" }}"),
            ),
            // invalid, protobuf based
            ("some package name", SDV_MANIFEST_TEXTPROTO_FILENAME, "999"),
            // non-sdv apex metadata
            ("apex_name", "apex_manifest.json", ""),
        ]);
        assert_eq!(apexes.len(), 5);
        // WHEN
        let result = ServiceBundlesMetadataLoader::load(apexes);
        // THEN
        assert!(
            result.contains(&InternalServiceBundleMetadata {
                name: sb1_name.to_string(),
                package_name: apex1_name.to_string(),
                // 'contains' takes into account only name and package_name
                ..InternalServiceBundleMetadata::default()
            }),
            "Result: {result:#?}"
        );
        assert!(
            result.contains(&InternalServiceBundleMetadata {
                name: sb2_name.to_string(),
                package_name: apex2_name.to_string(),
                ..InternalServiceBundleMetadata::default()
            }),
            "Result: {result:#?}"
        );
        assert!(
            result.contains(&InternalServiceBundleMetadata {
                name: sb3_name.to_string(),
                package_name: apex3_name.to_string(),
                ..InternalServiceBundleMetadata::default()
            }),
            "Result: {result:#?}"
        );
        assert_eq!(result.len(), 3);
    }

    #[test]
    fn test_loading_complex_apex() {
        // GIVEN
        let apex_name = "com.sdv.oem";
        let sb1_name = "ServiceBundle1";
        let sb2_name = "ServiceBundle2";
        let (_tmp_dir, apexes) = create_sdv_apexes(vec![(
            apex_name,
            SDV_MANIFEST_TEXTPROTO_FILENAME,
            &format!(
                r###"
                # SDV metadata contains two service bundles.
                # Service bundle 1 with all fields.
                sdv_service_bundle_metadata {{
                    name:  "{sb1_name}"
                    version_number: 2024
                    version_name: "v2024"
                    native_library_path: "lib64/lib.so"
                    scheduling_config_path: "etc/scheduling_config_path_config"
                    orchestration_config_path: "etc/orch_config"
                    access_control_list_policy_path: "etc/acl_policy"
                    configuration_calibration_config_path: "etc/concal_config"
                    user_config_path: "etc/up_config"
                    health_config_path: "etc/hm_config"
                    diagnostics_config_path: "etc/diag_config"
                    vsidl_schemas_path: "etc/vsidl_config"
                    external_protocol_mapping_path: "etc/epm_config"
                    custom_metadata {{
                        key: "key" value: "value"
                    }}
                }}

                # Service bundle 2 with several metadata field. (line 15)
                sdv_service_bundle_metadata {{
                    name: "{sb2_name}"
                    custom_metadata {{
                        key: "key1" value: "value1"
                    }}

                    custom_metadata {{
                        key: "key2" value: "value2"
                    }}

                    custom_metadata {{
                        key: "key3" value: "value3"
                    }}

                }}"###
            ),
        )]);
        // WHEN
        let result = ServiceBundlesMetadataLoader::load(apexes);
        // THEN
        let service_bundle = result.clone().into_iter().find(|sb| sb.name == sb1_name);
        let service_bundle = service_bundle.expect("Not found 1st service bundle.");
        assert_eq!(service_bundle.package_name, apex_name);
        assert_eq!(service_bundle.version_number, 2024);
        assert_eq!(service_bundle.version_name, "v2024");
        assert!(service_bundle.native_library_path.ends_with("lib64/lib.so"));
        assert!(service_bundle.orchestration_config_path.unwrap().ends_with("etc/orch_config"));
        assert!(service_bundle
            .access_control_list_policy_path
            .unwrap()
            .ends_with("etc/acl_policy"));
        assert!(service_bundle
            .configuration_calibration_config_path
            .unwrap()
            .ends_with("etc/concal_config"));
        assert!(service_bundle.user_config_path.unwrap().ends_with("etc/up_config"));
        assert!(service_bundle.health_config_path.unwrap().ends_with("etc/hm_config"));
        assert!(service_bundle.diagnostics_config_path.unwrap().ends_with("etc/diag_config"));
        assert!(service_bundle.vsidl_schemas_path.unwrap().ends_with("etc/vsidl_config"));
        assert!(service_bundle.external_protocol_mapping_path.unwrap().ends_with("etc/epm_config"));
        assert_eq!(
            service_bundle.custom_metadata,
            HashMap::from([("key".to_string(), "value".to_string())])
        );
        assert_ne!(sb1_name, sb2_name);
        let service_bundle = result.into_iter().find(|sb| sb.name == sb2_name);
        let service_bundle = service_bundle.expect("Not found 2d service bundle.");
        assert_eq!(service_bundle.package_name, apex_name);
        assert_eq!(
            service_bundle.custom_metadata,
            HashMap::from([
                ("key1".to_string(), "value1".to_string()),
                ("key2".to_string(), "value2".to_string()),
                ("key3".to_string(), "value3".to_string()),
            ])
        );
    }

    //////////////////////////////////////////////
    //   Testing utility functions.             //
    //////////////////////////////////////////////

    fn create_sdv_apexes(apexes: Vec<(&str, &str, &str)>) -> (TempDir, Vec<SdvApex>) {
        let new_dir = tempdir().unwrap();
        let generated_apexes = apexes
            .into_iter()
            .map(|(apex_name, file_path, file_content)| {
                create_apex(&new_dir, apex_name, file_path, file_content)
            })
            .collect();
        (new_dir, generated_apexes)
    }

    /// Creates in [tmp_dir] a new apex folder [apex_name] with the provided [file_name].
    fn create_apex(
        tmp_dir: &TempDir,
        apex_name: &str,
        file_name: &str,
        file_content: &str,
    ) -> SdvApex {
        // Generate full apex path.
        let apex_path = tmp_dir.path().join(apex_name);
        // Generate full file path.
        let manifest_path = apex_path.join(file_name);
        // Create all folders for the file.
        create_dir_all(manifest_path.parent().unwrap()).unwrap();
        // Create an empty file.
        let mut tmp_file = File::create(manifest_path.clone()).unwrap();
        writeln!(tmp_file, "{file_content}").unwrap();
        SdvApex { apex_path, apex_name: String::from(apex_name), manifest_path }
    }
}
