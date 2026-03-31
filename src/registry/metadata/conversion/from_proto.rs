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
//! Protobuf service bundles metadata conversion to the agent internal representation.
use anyhow::Result;
use std::path::PathBuf;

// Internal representation of service bundles metadata.
use super::super::ServiceBundleMetadata as InternalServiceBundleMetadata;
// Protobuf representation of service bundles metadata.
use sdv_service_bundles_manifest::sdv_service_bundles_manifest::SdvServiceBundleManifestEntry as ProtobufServiceBundleMetadata;

/// Allows conversion from the protobuf message format to internal format.
/// Some fields related to file paths are not absolute after the conversion.
impl TryFrom<ProtobufServiceBundleMetadata> for InternalServiceBundleMetadata {
    type Error = anyhow::Error;

    fn try_from(message: ProtobufServiceBundleMetadata) -> Result<InternalServiceBundleMetadata> {
        Ok(InternalServiceBundleMetadata {
            name: message.name,
            version_number: message.version_number,
            version_name: message.version_name,
            package_name: String::new(),
            apex_path: PathBuf::new(),
            native_library_path: message.native_library_path.into(),
            scheduling_config_path: message.scheduling_config_path.map(|path| path.into()),
            log_tag: message.log_tag,
            orchestration_config_path: message.orchestration_config_path.map(|path| path.into()),
            authorization_policy_path: message
                .authorization_policy_path
                // try to obtain from deprecated field, as a fallback.
                .or(message.access_control_list_policy_path)
                .map(|path| path.into()),
            configuration_calibration_config_path: message
                .configuration_calibration_config_path
                .map(|path| path.into()),
            user_config_path: message.user_config_path.map(|path: String| path.into()),
            health_config_path: message.health_config_path.map(|path| path.into()),
            diagnostics_config_path: message.diagnostics_config_path.map(|path| path.into()),
            vsidl_schemas_path: message.vsidl_schemas_path.map(|path| path.into()),
            external_protocol_mapping_path: message
                .external_protocol_mapping_path
                .map(|path| path.into()),
            custom_metadata: message.custom_metadata,
            // Do not use '..Default' to avoid missing the newly added protobuf fields.
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use protobuf::SpecialFields;
    use std::collections::HashMap;

    #[test]
    fn test_protobuf_metadata_conversion_to_internal_metadata_succeed() {
        // GIVEN
        let protobuf_metadata = ProtobufServiceBundleMetadata {
            name: String::from("Some name"),
            version_number: 42,
            version_name: String::from("v42 final"),
            native_library_path: String::from("/lib64/megatron.so"),
            scheduling_config_path: Some(String::from("etc/config/scheduling.textproto")),
            log_tag: Some(String::from("log_tag")),
            orchestration_config_path: Some(String::from("etc/config/orchestration.textproto")),
            authorization_policy_path: Some(String::from("etc/config/authz_policy.textproto")),
            configuration_calibration_config_path: Some(String::from(
                "etc/config/concal.textproto",
            )),
            user_config_path: Some(String::from("etc/config/up.textproto")),
            health_config_path: Some(String::from("etc/config/hm.textproto")),
            diagnostics_config_path: Some(String::from("etc/config/diagnostics.textproto")),
            vsidl_schemas_path: Some(String::from("etc/config/vsidl_config.textproto")),
            external_protocol_mapping_path: Some(String::from("etc/config/someip.textproto")),
            custom_metadata: HashMap::from([
                (String::from("a"), String::from("b")),
                (String::from("c"), String::from("d")),
            ]),
            special_fields: SpecialFields::new(),
            access_control_list_policy_path: None,
        };
        // WHEN
        let conversion_result = InternalServiceBundleMetadata::try_from(protobuf_metadata.clone());
        // THEN
        assert!(conversion_result.is_ok());
        let internal_metadata = conversion_result.unwrap();
        assert_eq!(internal_metadata.name, protobuf_metadata.name);
        assert_eq!(internal_metadata.version_number, protobuf_metadata.version_number);
        assert_eq!(internal_metadata.version_name, protobuf_metadata.version_name);
        assert_eq!(internal_metadata.package_name, String::new());
        assert_eq!(internal_metadata.apex_path, PathBuf::new());
        assert_eq!(
            internal_metadata.native_library_path,
            PathBuf::from(protobuf_metadata.native_library_path)
        );
        assert_eq!(
            internal_metadata.scheduling_config_path,
            protobuf_metadata.scheduling_config_path.map(PathBuf::from)
        );
        assert_eq!(internal_metadata.log_tag, protobuf_metadata.log_tag);
        assert_eq!(
            internal_metadata.orchestration_config_path,
            protobuf_metadata.orchestration_config_path.map(PathBuf::from)
        );
        assert_eq!(
            internal_metadata.authorization_policy_path,
            protobuf_metadata.authorization_policy_path.map(PathBuf::from)
        );
        assert_eq!(
            internal_metadata.configuration_calibration_config_path,
            protobuf_metadata.configuration_calibration_config_path.map(PathBuf::from)
        );
        assert_eq!(
            internal_metadata.user_config_path,
            protobuf_metadata.user_config_path.map(PathBuf::from)
        );
        assert_eq!(
            internal_metadata.health_config_path,
            protobuf_metadata.health_config_path.map(PathBuf::from)
        );
        assert_eq!(
            internal_metadata.diagnostics_config_path,
            protobuf_metadata.diagnostics_config_path.map(PathBuf::from)
        );
        assert_eq!(
            internal_metadata.vsidl_schemas_path,
            protobuf_metadata.vsidl_schemas_path.map(PathBuf::from)
        );
        assert_eq!(
            internal_metadata.external_protocol_mapping_path,
            protobuf_metadata.external_protocol_mapping_path.map(PathBuf::from)
        );
    }

    #[test]
    fn test_protobuf_metadata_conversion_to_internal_metadata_with_absent_orchestration_config() {
        // GIVEN
        let mut protobuf_metadata = ProtobufServiceBundleMetadata::new();
        protobuf_metadata.name = String::from("Some name");
        protobuf_metadata.native_library_path = String::from("lib64/lib.so");
        protobuf_metadata.scheduling_config_path = None;
        protobuf_metadata.orchestration_config_path = None;
        protobuf_metadata.diagnostics_config_path = None;
        protobuf_metadata.vsidl_schemas_path = None;
        protobuf_metadata.external_protocol_mapping_path = None;
        // WHEN
        let conversion_result = InternalServiceBundleMetadata::try_from(protobuf_metadata.clone());
        // THEN
        assert!(conversion_result.is_ok());
        let internal_metadata = conversion_result.unwrap();
        assert_eq!(internal_metadata.scheduling_config_path, None);
        assert_eq!(internal_metadata.orchestration_config_path, None);
        assert_eq!(internal_metadata.diagnostics_config_path, None);
        assert_eq!(internal_metadata.vsidl_schemas_path, None);
        assert_eq!(internal_metadata.external_protocol_mapping_path, None);
    }

    #[test]
    fn test_protobuf_metadata_conversion_to_internal_metadata_with_absent_authz_and_acl_policy() {
        // GIVEN
        let mut protobuf_metadata = ProtobufServiceBundleMetadata::new();
        protobuf_metadata.name = String::from("Some name");
        protobuf_metadata.native_library_path = String::from("lib64/lib.so");
        protobuf_metadata.authorization_policy_path = None;
        protobuf_metadata.access_control_list_policy_path = None;
        // WHEN
        let conversion_result = InternalServiceBundleMetadata::try_from(protobuf_metadata.clone());
        // THEN
        assert!(conversion_result.is_ok());
        let internal_metadata = conversion_result.unwrap();
        assert_eq!(internal_metadata.authorization_policy_path, None)
    }

    #[test]
    fn test_protobuf_metadata_conversion_to_internal_metadata_with_absent_authz_policy_fallback() {
        // GIVEN
        let mut protobuf_metadata = ProtobufServiceBundleMetadata::new();
        protobuf_metadata.name = String::from("Some name");
        protobuf_metadata.native_library_path = String::from("lib64/lib.so");
        protobuf_metadata.authorization_policy_path = None;
        protobuf_metadata.access_control_list_policy_path =
            Some(String::from("etc/config/acl_policy.textproto"));
        // WHEN
        let conversion_result = InternalServiceBundleMetadata::try_from(protobuf_metadata.clone());
        // THEN
        assert!(conversion_result.is_ok());
        let internal_metadata = conversion_result.unwrap();
        assert_eq!(
            internal_metadata.authorization_policy_path,
            protobuf_metadata.access_control_list_policy_path.map(PathBuf::from)
        )
    }

    #[test]
    fn test_protobuf_metadata_conversion_to_internal_metadata_with_both_authz_and_acl_policy() {
        // GIVEN
        let mut protobuf_metadata = ProtobufServiceBundleMetadata::new();
        protobuf_metadata.name = String::from("Some name");
        protobuf_metadata.native_library_path = String::from("lib64/lib.so");
        protobuf_metadata.authorization_policy_path =
            Some(String::from("etc/config/authz_policy.textproto"));
        protobuf_metadata.access_control_list_policy_path =
            Some(String::from("etc/config/acl_policy.textproto"));
        // WHEN
        let conversion_result = InternalServiceBundleMetadata::try_from(protobuf_metadata.clone());
        // THEN
        assert!(conversion_result.is_ok());
        let internal_metadata = conversion_result.unwrap();
        assert_eq!(
            internal_metadata.authorization_policy_path,
            protobuf_metadata.authorization_policy_path.map(PathBuf::from)
        )
    }

    #[test]
    fn test_protobuf_metadata_conversion_to_internal_metadata_with_absent_configuration_calibration_config(
    ) {
        // GIVEN
        let mut protobuf_metadata = ProtobufServiceBundleMetadata::new();
        protobuf_metadata.name = String::from("Some name");
        protobuf_metadata.native_library_path = String::from("lib64/lib.so");
        protobuf_metadata.configuration_calibration_config_path = None;
        // WHEN
        let conversion_result = InternalServiceBundleMetadata::try_from(protobuf_metadata.clone());
        // THEN
        assert!(conversion_result.is_ok());
        let internal_metadata = conversion_result.unwrap();
        assert_eq!(internal_metadata.configuration_calibration_config_path, None)
    }

    #[test]
    fn test_protobuf_metadata_conversion_to_internal_metadata_with_absent_user_config() {
        // GIVEN
        let mut protobuf_metadata = ProtobufServiceBundleMetadata::new();
        protobuf_metadata.name = String::from("Some name");
        protobuf_metadata.native_library_path = String::from("lib64/lib.so");
        protobuf_metadata.user_config_path = None;
        // WHEN
        let conversion_result = InternalServiceBundleMetadata::try_from(protobuf_metadata.clone());
        // THEN
        assert!(conversion_result.is_ok());
        let internal_metadata = conversion_result.unwrap();
        assert_eq!(internal_metadata.user_config_path, None)
    }

    #[test]
    fn test_protobuf_metadata_conversion_to_internal_metadata_with_absent_health_config() {
        // GIVEN
        let mut protobuf_metadata = ProtobufServiceBundleMetadata::new();
        protobuf_metadata.name = String::from("Some name");
        protobuf_metadata.native_library_path = String::from("lib64/lib.so");
        protobuf_metadata.health_config_path = None;
        // WHEN
        let conversion_result = InternalServiceBundleMetadata::try_from(protobuf_metadata.clone());
        // THEN
        assert!(conversion_result.is_ok());
        let internal_metadata = conversion_result.unwrap();
        assert_eq!(internal_metadata.health_config_path, None)
    }

    #[test]
    fn test_protobuf_metadata_conversion_to_internal_metadata_with_absent_log_tag() {
        // GIVEN
        let mut protobuf_metadata = ProtobufServiceBundleMetadata::new();
        protobuf_metadata.name = String::from("Some name");
        protobuf_metadata.native_library_path = String::from("lib64/lib.so");
        protobuf_metadata.log_tag = None;
        // WHEN
        let conversion_result = InternalServiceBundleMetadata::try_from(protobuf_metadata.clone());
        // THEN
        assert!(conversion_result.is_ok());
        let internal_metadata = conversion_result.unwrap();
        assert_eq!(internal_metadata.log_tag, None)
    }
}
