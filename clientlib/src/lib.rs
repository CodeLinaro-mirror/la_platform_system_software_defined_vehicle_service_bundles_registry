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

//! The library provides the service bundle metadata to service bundle.
//! The library allows to read own metadata from apex and be propagated
//! to the service bundle library.

use anyhow::{anyhow, ensure, Context, Result};
use protobuf::text_format::parse_from_str;
use std::path::PathBuf;

// Service Bundle FQIN.
use sdv_comms::id::ServiceFqin;
// A protobuf representation of the manifest data.
use sdv_service_bundles_manifest::sdv_service_bundles_manifest::{
    // A structure of entire manifest file.
    SdvServiceBundleManifest,
    // Metadata of one service bundle.
    SdvServiceBundleManifestEntry as SdvServiceBundleMetadata,
};

// The path to the apex mounted folder.
const APEX_ROOT_PATH: &str = "/apex";
// The path of the SDV metadata file to load, relative to APEX root directory.
const SDV_MANIFEST_TEXTPROTO_FILENAME: &str = "etc/sdv_service_bundles_manifest.textproto";

/// Provide the SDV metadata for the service bundle with `service_fqin`.
/// In case of errors, provide anyhow::Result.
pub fn get_current_apex_service_bundles_metadata(
    service_fqin: &ServiceFqin,
) -> Result<SdvServiceBundleMetadata> {
    // Build an absolute path /apex/PACKAGE_NAME/etc/manifest.
    let mut path = PathBuf::from(APEX_ROOT_PATH);
    path.push(service_fqin.get_sdv_package_name());
    path.push(SDV_MANIFEST_TEXTPROTO_FILENAME);
    // Read manifest data.
    let manifest_text = std::fs::read_to_string(&path)
        .with_context(|| format!("Can not read SDV metadata from path {path:?}."))?;
    // Convert to protobuf.
    let manifest_proto_message = parse_from_str::<SdvServiceBundleManifest>(&manifest_text)
        .with_context(|| format!("Corrupted protobuf message in {path:?}."))?;
    // Get all service bundles in the manifest.
    let service_bundles = manifest_proto_message.sdv_service_bundle_metadata;
    ensure!(!service_bundles.is_empty(), "Empty manifest file");
    service_bundles
        .into_iter()
        .find(|metadata| metadata.name == service_fqin.get_service_bundle_name())
        .ok_or(anyhow!("No metadata found for FQIN: {:?}", service_fqin))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::str::FromStr;

    #[test]
    fn test_get_service_bundles_metadata_returns_error_on_non_existing_bundle_package_name() {
        let fqin = ServiceFqin::from_str(
            "vm:com.google.sdv.nonexisting.SampleRustForServiceBundlesRegistry/sample",
        )
        .unwrap();

        let metadata = get_current_apex_service_bundles_metadata(&fqin);
        assert!(metadata.is_err());
    }

    #[test]
    fn test_get_service_bundles_metadata_returns_error_on_non_existing_bundle_name() {
        let fqin = ServiceFqin::from_str(
            "vm:com.android.sdv.sample.service_bundles_registry.apex_with_one_service_bundle_rust\
            .NonExistingBundle/sample",
        )
        .unwrap();

        let metadata = get_current_apex_service_bundles_metadata(&fqin);
        assert!(metadata.is_err());
    }

    #[test]
    fn test_get_service_bundles_metadata_returns_metadata_on_correct_fqin() {
        let fqin = ServiceFqin::from_str(
            "vm:com.android.sdv.sample.service_bundles_registry.apex_with_one_service_bundle_rust\
            .SampleRustForServiceBundlesRegistry/instance",
        )
        .unwrap();

        let metadata = get_current_apex_service_bundles_metadata(&fqin);
        assert!(metadata.is_ok());

        let metadata = metadata.unwrap();
        assert_eq!(metadata.name, "SampleRustForServiceBundlesRegistry");
        assert_eq!(metadata.version_number, 0);
        assert_eq!(metadata.version_name, "0.1 Alpha");
        assert_eq!(
            metadata.native_library_path,
            "lib64/libservice_bundle_rust_for_service_bundles_registry.so"
        );
    }
}
