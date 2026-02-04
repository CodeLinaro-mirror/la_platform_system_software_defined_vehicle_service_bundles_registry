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
//! [ServiceBundleMetadata] is an internal format of metadata representation.
//! This internal format makes the code independent from the exact format of
//! metadata loaded or/and provide for other sdv subsystems.

use std::collections::HashMap;
use std::hash::{Hash, Hasher};
use std::path::PathBuf;

// Protobuf representation of the sdv service bundle metadata loaded from APEX.
pub mod proto_manifest;
// Converters from manifest to internal representation and to Binder format.
pub mod conversion;

/// A service bundle metadata internal representation.
/// No validation is done when converted to/from this type.
/// The exact validation is done by [MetadataValidityFilter] module in [ServiceBundlesManager].
#[derive(Debug, Clone, Default)]
pub struct ServiceBundleMetadata {
    /// Name of the service bundle.
    pub name: String,
    /// Service Bundle Version Number.
    pub version_number: i64,
    /// Service Bundle Version Name.
    pub version_name: String,
    /// Name of the package the service bundle is located.
    pub package_name: String,
    /// Absolute path to the APEX root folder.
    pub apex_path: PathBuf,
    /// Absolute path to the native library to be loaded as service bundle.
    pub native_library_path: PathBuf,
    /// Absolute path to the scheduling config file.
    pub scheduling_config_path: Option<PathBuf>,
    /// Service Bundle log tag.
    pub log_tag: Option<String>,
    /// Absolute path to the orchestration config file.
    pub orchestration_config_path: Option<PathBuf>,
    /// Absolute path to the ACL policy file.
    pub access_control_list_policy_path: Option<PathBuf>,
    /// Absolute path to the configuration and calibration config file.
    pub configuration_calibration_config_path: Option<PathBuf>,
    /// Absolute path to the User Preferences config file.
    pub user_config_path: Option<PathBuf>,
    /// Absolute path to the Health config file.
    pub health_config_path: Option<PathBuf>,
    /// Absolute path to the diagnostics config file.
    pub diagnostics_config_path: Option<PathBuf>,
    /// Absolute path to the vsidl schemas file.
    pub vsidl_schemas_path: Option<PathBuf>,
    /// Absolute path to the SOME/IP config file.
    pub external_protocol_mapping_path: Option<PathBuf>,
    /// Custom service bundle metadata.
    pub custom_metadata: HashMap<String, String>,
}

// Hash function for storing in Set/Map.
impl Hash for ServiceBundleMetadata {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.package_name.hash(state);
        self.name.hash(state);
    }
}

// Partial equality for storing in Set/Map.
impl PartialEq for ServiceBundleMetadata {
    fn eq(&self, other: &Self) -> bool {
        self.package_name == other.package_name && self.name == other.name
    }
}
// Partial equality for storing in Set/Map.
impl Eq for ServiceBundleMetadata {}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;
    // Testing ServiceBundleMetadata storage in Set by name and package only.
    #[test]
    fn test_metadata_storing_in_set() {
        // GIVEN
        let metadata = ServiceBundleMetadata {
            name: "ServiceBundleName".to_string(),
            version_number: 42,
            version_name: "v42 final".to_string(),
            package_name: "com.sdv.sample.service_bundle".to_string(),
            apex_path: PathBuf::from("/apex/test/com.sdv.sample.service_bundle"),
            native_library_path: PathBuf::from("/apex/test/lib64/bundle.so"),
            scheduling_config_path: Some(PathBuf::from(
                "/apex/test/etc/config/scheduling.textproto",
            )),
            log_tag: Some(String::from("log_tag")),
            orchestration_config_path: Some(PathBuf::from("/apex/test/etc/config/orch.textproto")),
            access_control_list_policy_path: Some(PathBuf::from(
                "/apex/test/etc/config/acl_policy.textproto",
            )),
            configuration_calibration_config_path: Some(PathBuf::from(
                "/apex/test/etc/config/concal.textproto",
            )),
            user_config_path: Some(PathBuf::from("/apex/test/etc/config/up.textproto")),
            health_config_path: Some(PathBuf::from("/apex/test/etc/config/hm.textproto")),
            diagnostics_config_path: Some(PathBuf::from(
                "/apex/test/etc/config/diagnostics.textproto",
            )),
            vsidl_schemas_path: Some(PathBuf::from("/apex/test/etc/config/vsidl_config.textproto")),
            external_protocol_mapping_path: Some(PathBuf::from(
                "/apex/test/etc/config/someip.textproto",
            )),
            custom_metadata: HashMap::from([(String::from("a"), String::from("b"))]),
        };
        let metadata_same_name_package = ServiceBundleMetadata {
            version_number: 9999,
            version_name: "9999".to_string(),
            apex_path: PathBuf::new(),
            native_library_path: PathBuf::new(),
            scheduling_config_path: None,
            log_tag: None,
            orchestration_config_path: None,
            access_control_list_policy_path: None,
            configuration_calibration_config_path: None,
            user_config_path: None,
            health_config_path: None,
            diagnostics_config_path: None,
            vsidl_schemas_path: None,
            external_protocol_mapping_path: None,
            custom_metadata: HashMap::new(),
            ..metadata.clone()
        };
        let metadata_new_package = ServiceBundleMetadata {
            package_name: "com.sdv.new.package".to_string(),
            ..metadata_same_name_package.clone()
        };
        let metadata_new_name = ServiceBundleMetadata {
            name: "new service bundle name".to_string(),
            ..metadata_new_package.clone()
        };

        // WHEN
        let metadata_set = HashSet::from([
            metadata.clone(),
            metadata_same_name_package,
            metadata_new_package.clone(),
            metadata_new_name.clone(),
        ]);

        // THEN
        assert!(metadata_set.contains(&metadata));
        assert!(metadata_set.contains(&metadata_new_package));
        assert!(metadata_set.contains(&metadata_new_name));
        assert_eq!(metadata_set.len(), 3);
    }
}
