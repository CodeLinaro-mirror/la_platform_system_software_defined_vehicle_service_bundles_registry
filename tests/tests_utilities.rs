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
//! Service Bundles Registry integration tests utility functions.
use std::cmp::Ordering;
use std::collections::HashMap;
use google_sdv_service_bundles_registry::aidl::google::sdv::service_bundles_registry::ServiceBundleMetadata::ServiceBundleMetadata;
use google_sdv_service_bundles_registry::aidl::google::sdv::service_bundles_registry::KeyValuePair::KeyValuePair;

/// Assert equality of 2 service bundles.
/// Changes the order of the custom metadata for comparison.
pub fn assert_eq_service_bundle_metadata(
    available_bundle: &mut ServiceBundleMetadata,
    expected_bundle: &mut ServiceBundleMetadata,
) {
    available_bundle.customMetadata.sort_by(key_value_pair_comparator);
    expected_bundle.customMetadata.sort_by(key_value_pair_comparator);
    assert_eq!(
        available_bundle.clone(),
        expected_bundle.clone(),
        concat!(
            "Available and expected service bundles differ.\n",
            "Available service bundle:\n{:#?}\n",
            "Expected service bundle:\n{:#?}"
        ),
        available_bundle,
        expected_bundle
    );
}

fn key_value_pair_comparator(first: &KeyValuePair, second: &KeyValuePair) -> Ordering {
    first.key.partial_cmp(&second.key).unwrap()
}

/// Returns a name of the package containing invalid service bundles metadata
/// and the only one valid service bundle in this package.
#[allow(dead_code)]
pub fn get_invalid_bundles_package() -> (String, ServiceBundleMetadata) {
    let ((package, _), bundle) = service_bundle_basic(
        "com.android.sdv.sample.service_bundles_registry.apex_with_invalid_sdv_metadata",
        "ValidServiceBundle",
        1054,
        "unversioned",
        "lib64/libservice_bundle_cpp_for_service_bundles_registry.so",
    );
    (
        package, // package containing invalid service bundles metadata
        bundle,  // the only one valid service bundle in the package
    )
}

/// Generate a list of all service bundles should be available on the system image.
/// Includes Service Bundles Registry, Lifecycle and Orchestrator samples.
/// Returns a map where the pair of (package + name) is a key.
pub fn get_expected_service_bundles() -> HashMap<(String, String), ServiceBundleMetadata> {
    HashMap::from([
        // SBR cpp sample from isolated apex.
        service_bundle_basic(
            "com.android.sdv.sample.service_bundles_registry.apex_with_one_service_bundle_cpp",
            "SampleCppForServiceBundlesRegistry",
            0,
            "0.1 Alpha",
            "lib64/libservice_bundle_cpp_for_service_bundles_registry.so",
        ),
        // SBR rust sample from isolated apex.
        service_bundle_basic(
            "com.android.sdv.sample.service_bundles_registry.apex_with_one_service_bundle_rust",
            "SampleRustForServiceBundlesRegistry",
            0,
            "0.1 Alpha",
            "lib64/libservice_bundle_rust_for_service_bundles_registry.so",
        ),
        // SBR rust AND cpp samples from one apex.
        service_bundle_extended(
            "com.android.sdv.sample.service_bundles_registry.apex_with_two_service_bundles_cpp_rust",
            "AdditionalSampleRust",
            0,
            "0.1 Alpha",
            "lib64/libservice_bundle_rust_for_service_bundles_registry.so",
            SDVConfig::new(),
            vec![KeyValuePair { key: "key".to_string(), value: "value".to_string() }],
        ),
        service_bundle_extended(
            "com.android.sdv.sample.service_bundles_registry.apex_with_two_service_bundles_cpp_rust",
            "AdditionalSampleCpp",
            0,
            "0.1 Alpha",
            "lib64/libservice_bundle_cpp_for_service_bundles_registry.so",
            SDVConfig::new(),
            vec![
                KeyValuePair { key: "answer".to_string(), value: "42".to_string() },
                KeyValuePair {
                    key: "question".to_string(),
                    value: "Answer to the Ultimate Question of Life, the Universe, and Everything"
                        .to_string(),
                },
            ],
        ),
        // SBR configurable apex sample.
        service_bundle_extended(
            "com.android.sdv.sample.service_bundles_registry.apex_configurable",
            "ExternalServiceBundle",
            1,
            "1",
            "etc/sdv_service_bundles_manifest.textproto",
            SDVConfig::new().with_external_mapping("etc/external_protocol_mapping.binpb"),
            Vec::new(),
        ),
        // LC sample(s).
        service_bundle_extended(
            "com.android.sdv.sample.lifecycle",
            "LifecycleRustSampleServiceBundle",
            0,
            "0.1 Alpha",
            "lib64/liboem_rust_multi_bundle_sample.so",
            SDVConfig::new()
                .with_orch("etc/orchestration/LifecycleRustSampleServiceBundle.textproto"),
            Vec::new(),
        ),
        service_bundle_extended(
            "com.android.sdv.sample.lifecycle",
            "LifecycleCppSampleServiceBundle",
            0,
            "0.1 Alpha",
            "lib64/liboem_service_bundle_cpp_sample.so",
            SDVConfig::new()
                .with_authorization("etc/permissions/LifecycleCppSampleServiceBundle.textproto")
                // In to_binder.rs the ACL is populated with authorization
                // path for backward compatibility.
                .with_acls("etc/permissions/LifecycleCppSampleServiceBundle.textproto")
                .with_orch("etc/orchestration/LifecycleCppSampleServiceBundle.textproto"),
            Vec::new(),
        ),
        // LC integration tests.
        service_bundle_basic(
            "com.android.sdv.sample.lifecycle",
            "LifecycleCppTestServiceBundle",
            0,
            "0.1 Alpha",
            "lib64/liblifecycle_cpp_service_bundle_test.so",
        ),
        service_bundle_basic(
            "com.android.sdv.sample.lifecycle",
            "LifecycleRustTestServiceBundle",
            0,
            "0.1 Alpha",
            "lib64/liboem_rust_multi_bundle_sample.so",
        ),
        // Orchestration sample(s).
        service_bundle_extended(
            "com.android.sdv.test.orchestrator",
            "OrchestratorSampleRustServiceBundle",
            0,
            "0.1 Alpha",
            "lib64/liboem_orchestrator_service_bundle_rust_sample.so",
            SDVConfig::new().with_orch(
                "etc/config/orchestration/OrchestratorSampleRustServiceBundle.textproto",
            ),
            Vec::new(),
        ),
        service_bundle_extended(
            "com.android.sdv.test.orchestrator",
            "OrchestratorSampleCppServiceBundle",
            0,
            "0.1 Alpha",
            "lib64/liboem_orchestrator_service_bundle_cpp_sample.so",
            SDVConfig::new()
                .with_orch("etc/config/orchestration/OrchestratorSampleCppServiceBundle.textproto")
                .with_authorization(
                    "etc/config/permissions/OrchestratorSampleCppServiceBundle.textproto",
                )
                // In to_binder.rs the ACL is populated with authorization
                // path for backward compatibility.
                .with_acls("etc/config/permissions/OrchestratorSampleCppServiceBundle.textproto"),
            Vec::new(),
        ),
        // Authz test(s).
        service_bundle_extended(
            "com.android.sdv.test.authz.local_vm_acl_policy_provider",
            "AuthzTest",
            0,
            "0.1 Alpha",
            "lib64/liboem_authz_service_bundle_test.so",
            SDVConfig::new().with_acls("etc/config/access_control/AuthzTestAclPolicy.textproto"),
            vec![],
        ),
    ])
}

/// Creates service bundle with the mandatory fields.
/// Returns the pair of (package + name) and generated service bundle.
fn service_bundle_basic(
    package: &str,
    name: &str,
    version_number: i64,
    version_name: &str,
    lib: &str,
) -> ((String, String), ServiceBundleMetadata) {
    service_bundle_extended(
        package,
        name,
        version_number,
        version_name,
        lib,
        SDVConfig::new(),
        Vec::new(),
    )
}

/// Creates service bundle with all the provided fields.
fn service_bundle_extended(
    package: &str,
    name: &str,
    version_number: i64,
    version_name: &str,
    lib: &str,
    sdv_config: SDVConfig,
    custom_metadata: Vec<KeyValuePair>,
) -> ((String, String), ServiceBundleMetadata) {
    (
        (String::from(package), String::from(name)),
        ServiceBundleMetadata {
            name: String::from(name),
            packageName: String::from(package),
            versionNumber: version_number,
            versionName: String::from(version_name),
            nativeLibraryPath: create_full_path(package, lib),
            logTag: None,
            schedulingConfigPath: sdv_config
                .scheduling_config
                .map(|config| create_full_path(package, &config)),
            orchestrationConfigPath: sdv_config
                .orch_config
                .map(|config| create_full_path(package, &config)),
            accessControlListPolicyPath: sdv_config
                .acls_config
                .clone()
                .map(|config| create_full_path(package, &config)),
            authorizationPolicyPath: sdv_config
                .acls_config
                .map(|config| create_full_path(package, &config)),
            configurationCalibrationConfigPath: sdv_config
                .concal_config
                .map(|config| create_full_path(package, &config)),
            userConfigPath: sdv_config.user_config.map(|config| create_full_path(package, &config)),
            healthConfigPath: sdv_config
                .health_config
                .map(|config| create_full_path(package, &config)),
            diagnosticsConfigPath: sdv_config
                .diagnostics_config_path
                .map(|config| create_full_path(package, &config)),
            vsidlSchemasPath: sdv_config
                .vsidl_schemas_path
                .map(|config| create_full_path(package, &config)),
            externalProtocolMappingPath: sdv_config
                .external_protocol_mapping_path
                .map(|config| create_full_path(package, &config)),
            customMetadata: custom_metadata,
            // ..ServiceBundleMetadata::default();
        },
    )
}

/// SDVConfig is an internal testing structure containing all the optional fields.
struct SDVConfig {
    scheduling_config: Option<String>,
    acls_config: Option<String>,
    orch_config: Option<String>,
    concal_config: Option<String>,
    user_config: Option<String>,
    health_config: Option<String>,
    diagnostics_config_path: Option<String>,
    vsidl_schemas_path: Option<String>,
    external_protocol_mapping_path: Option<String>,
    authorization_config: Option<String>,
}

// Allows dead code for the testing only config.
// Some fields and methods may be used or not by the test.
#[allow(dead_code)]
impl SDVConfig {
    fn new() -> Self {
        Self {
            scheduling_config: None,
            orch_config: None,
            acls_config: None,
            concal_config: None,
            user_config: None,
            health_config: None,
            diagnostics_config_path: None,
            vsidl_schemas_path: None,
            external_protocol_mapping_path: None,
            authorization_config: None,
        }
    }

    fn with_scheduling(mut self, config: &str) -> Self {
        self.scheduling_config = Some(config.to_string());
        self
    }

    fn with_orch(mut self, config: &str) -> Self {
        self.orch_config = Some(config.to_string());
        self
    }

    fn with_acls(mut self, config: &str) -> Self {
        self.acls_config = Some(config.to_string());
        self
    }

    fn with_authorization(mut self, config: &str) -> Self {
        self.authorization_config = Some(config.to_string());
        self
    }

    #[allow(dead_code)]
    fn with_concal(mut self, config: &str) -> Self {
        self.concal_config = Some(config.to_string());
        self
    }

    #[allow(dead_code)]
    fn with_user_config(mut self, config: &str) -> Self {
        self.user_config = Some(config.to_string());
        self
    }

    #[allow(dead_code)]
    fn with_health_monitoring(mut self, config: &str) -> Self {
        self.health_config = Some(config.to_string());
        self
    }

    #[allow(dead_code)]
    fn with_diag(mut self, config: &str) -> Self {
        self.diagnostics_config_path = Some(config.to_string());
        self
    }

    #[allow(dead_code)]
    fn with_vsidl(mut self, config: &str) -> Self {
        self.vsidl_schemas_path = Some(config.to_string());
        self
    }

    #[allow(dead_code)]
    fn with_external_mapping(mut self, config: &str) -> Self {
        self.external_protocol_mapping_path = Some(config.to_string());
        self
    }
}

/// Creates an absolute path for file.
fn create_full_path(package: &str, file: &str) -> String {
    format!("/apex/{package}/{file}")
}
