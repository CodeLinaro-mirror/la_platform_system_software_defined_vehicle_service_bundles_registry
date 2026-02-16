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

//! Internal service bundles metadata conversion to AIDL representation.

use anyhow::{bail, Result};
use std::{
    collections::HashMap,
    path::{Path, PathBuf},
};

// Internal representation of service bundles metadata.
use super::super::ServiceBundleMetadata as InternalServiceBundleMetadata;
// Binder representation of service bundles metadata.
use google_sdv_service_bundles_registry::aidl::google::sdv::service_bundles_registry::{
    KeyValuePair::KeyValuePair,
    ServiceBundleMetadata::ServiceBundleMetadata as BinderServiceBundleMetadata,
};

/// Allows conversion from the internal agent format of Metadata to the Binder/AIDL format.
impl TryFrom<&InternalServiceBundleMetadata> for BinderServiceBundleMetadata {
    type Error = anyhow::Error;

    /// Tries to convert from [InternalServiceBundleMetadata] to [BinderServiceBundleMetadata]
    fn try_from(value: &InternalServiceBundleMetadata) -> Result<BinderServiceBundleMetadata> {
        Ok(BinderServiceBundleMetadata {
            name: value.name.clone(),
            versionNumber: value.version_number,
            versionName: value.version_name.clone(),
            nativeLibraryPath: get_path_string(&value.native_library_path)?,
            schedulingConfigPath: get_optional_path_string(&value.scheduling_config_path)?,
            logTag: value.log_tag.clone(),
            orchestrationConfigPath: get_optional_path_string(&value.orchestration_config_path)?,
            // deprecated field: populate for backward compatibility
            accessControlListPolicyPath: get_optional_path_string(
                &value.authorization_policy_path,
            )?,
            authorizationPolicyPath: get_optional_path_string(&value.authorization_policy_path)?,
            configurationCalibrationConfigPath: get_optional_path_string(
                &value.configuration_calibration_config_path,
            )?,
            userConfigPath: get_optional_path_string(&value.user_config_path)?,
            healthConfigPath: get_optional_path_string(&value.health_config_path)?,
            diagnosticsConfigPath: get_optional_path_string(&value.diagnostics_config_path)?,
            vsidlSchemasPath: get_optional_path_string(&value.vsidl_schemas_path)?,
            externalProtocolMappingPath: get_optional_path_string(
                &value.external_protocol_mapping_path,
            )?,
            packageName: value.package_name.clone(),
            customMetadata: convert_custom_metadata(&value.custom_metadata),
        })
    }
}

/// Converts the path to string.
fn get_path_string(path: &Path) -> Result<String> {
    match path.to_str() {
        // OsString uses the 'OsString' type as an error in Result<String, OsString>
        None => bail!("Invalid path: {:?}", path.display()),
        // Converting from Result<String, OsString> to anyhow::Result
        Some(str) => Ok(str.to_string()),
    }
}

/// Converts optional path to optional string.
fn get_optional_path_string(optional_path: &Option<PathBuf>) -> Result<Option<String>> {
    optional_path.as_ref().map(|path| get_path_string(path)).transpose()
}

fn convert_custom_metadata(custom_metadata: &HashMap<String, String>) -> Vec<KeyValuePair> {
    custom_metadata
        .iter()
        .map(|(map_key, map_value)| KeyValuePair { key: map_key.clone(), value: map_value.clone() })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;
    use std::ffi::OsStr;
    use std::os::unix::ffi::OsStrExt;
    use std::path::PathBuf;
    // [invalid] unicode bytes array from [OsStr::to_string_lossy] doc.
    const INVALID_UNICODE_ARRAY: [u8; 4] = [0x66, 0x6f, 0x80, 0x6f];

    // Testing section for [get_path_string()].

    #[test]
    fn test_get_path_string_with_correct_path() {
        // GIVEN
        let correct_path: &str = "/apex/test/";
        // WHEN
        let result = get_path_string(&PathBuf::from(correct_path));
        // THEN
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), correct_path);
    }

    #[test]
    fn test_get_path_string_with_non_unicode_path() {
        // GIVEN
        let malformed_path = OsStr::from_bytes(&INVALID_UNICODE_ARRAY[..]);
        // WHEN
        let result = get_path_string(&PathBuf::from(malformed_path));
        // THEN
        assert!(result.is_err());
    }

    // Testing section for [get_path_optional_string()].

    #[test]
    fn test_get_path_optional_string_with_correct_path() {
        // GIVEN
        let correct_path: &str = "/apex/test/";
        // WHEN
        let result = get_optional_path_string(&Some(PathBuf::from(correct_path)));
        // THEN
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), Some(correct_path.to_string()));
    }

    #[test]
    fn test_get_path_optional_string_with_non_unicode_path() {
        // GIVEN
        let malformed_path = OsStr::from_bytes(&INVALID_UNICODE_ARRAY[..]);
        // WHEN
        let result = get_optional_path_string(&Some(PathBuf::from(malformed_path)));
        // THEN
        assert!(result.is_err());
    }

    #[test]
    fn test_get_path_optional_string_none() {
        // GIVEN / WHEN
        let result = get_optional_path_string(&None);
        // THEN
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), None);
    }

    // Testing section for [convert_custom_metadata()].

    #[test]
    fn test_convert_custom_metadata() {
        // GIVEN
        let metadata_map = HashMap::from([
            (String::from(""), String::from("empty")),
            (String::from("a"), String::from("test")),
            (String::from("b"), String::from("42")),
        ]);
        // WHEN
        let result: Vec<KeyValuePair> = convert_custom_metadata(&metadata_map);
        // THEN
        for key in metadata_map.keys() {
            assert!(
                result.contains(&KeyValuePair {
                    key: key.to_string(),
                    value: metadata_map[key].clone()
                }),
                "unexpected conversion result : {result:#?}"
            );
        }
        assert_eq!(result.len(), metadata_map.keys().len());
    }

    // Testing section for [TryFrom()] implementation.

    #[test]
    fn test_internal_metadata_conversion_to_binder_metadata_succeed() {
        // GIVEN
        let internal_metadata: InternalServiceBundleMetadata = create_internal_metadata();
        // WHEN
        let conversion_result = BinderServiceBundleMetadata::try_from(&internal_metadata);
        // THEN
        assert!(conversion_result.is_ok());
        let binder_metadata = conversion_result.unwrap();
        assert_eq!(binder_metadata.name, internal_metadata.name);
        assert_eq!(binder_metadata.versionNumber, internal_metadata.version_number);
        assert_eq!(binder_metadata.versionName, internal_metadata.version_name);
        assert_eq!(binder_metadata.packageName, internal_metadata.package_name);
        assert_eq!(
            PathBuf::from(binder_metadata.nativeLibraryPath),
            internal_metadata.native_library_path
        );
        assert_eq!(
            PathBuf::from(binder_metadata.schedulingConfigPath.unwrap()),
            internal_metadata.scheduling_config_path.unwrap()
        );
        assert_eq!(binder_metadata.logTag.unwrap(), internal_metadata.log_tag.unwrap());
        assert_eq!(
            binder_metadata.customMetadata,
            convert_custom_metadata(&internal_metadata.custom_metadata)
        );
    }

    #[test]
    fn test_internal_metadata_conversion_to_binder_metadata_fail_from_malformed_native_library_path(
    ) {
        // GIVEN
        let mut internal_metadata = create_internal_metadata();
        let malformed_path = OsStr::from_bytes(&INVALID_UNICODE_ARRAY[..]);
        internal_metadata.native_library_path = PathBuf::from(malformed_path);
        // WHEN
        let conversion_result = BinderServiceBundleMetadata::try_from(&internal_metadata);
        // THEN
        assert!(conversion_result.is_err());
    }

    fn create_internal_metadata() -> InternalServiceBundleMetadata {
        InternalServiceBundleMetadata {
            name: "ServiceBundleName".to_string(),
            version_number: 42,
            version_name: String::from("v42 final"),
            package_name: String::from("com.sdv.sample.service_bundle"),
            apex_path: PathBuf::from("/apex/test/com.sdv.sample.service_bundle"),
            native_library_path: PathBuf::from("/apex/test/lib64/bundle.so"),
            scheduling_config_path: Some(PathBuf::from("etc/config/scheduling.textproto")),
            log_tag: Some(String::from("log_tag")),
            orchestration_config_path: Some(PathBuf::from("etc/config/orchestrator.textproto")),
            authorization_policy_path: Some(PathBuf::from("etc/config/authz_policy.textproto")),
            configuration_calibration_config_path: Some(PathBuf::from(
                "etc/config/concal.textproto",
            )),
            user_config_path: Some(PathBuf::from("etc/config/up.textproto")),
            health_config_path: Some(PathBuf::from("etc/config/hm.textproto")),
            diagnostics_config_path: Some(PathBuf::from("etc/config/diagnostics.textproto")),
            vsidl_schemas_path: Some(PathBuf::from("etc/config/vsidl_config.textproto")),
            external_protocol_mapping_path: Some(PathBuf::from("etc/config/someip.textproto")),
            custom_metadata: HashMap::from([
                (String::from("a"), String::from("b")),
                (String::from("c"), String::from("d")),
            ]),
        }
    }
}
