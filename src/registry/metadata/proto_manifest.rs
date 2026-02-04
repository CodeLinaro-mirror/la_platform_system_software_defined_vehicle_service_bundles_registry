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
//! [ProtobufServiceBundlesManifest] is a wrapper around protobuf format of SDV service bundles metadata representation.

use anyhow::{ensure, Context, Result};
use protobuf::text_format::parse_from_str;
use std::fs;
use std::path::PathBuf;

// A protobuf representation of the manifest data.
use sdv_service_bundles_manifest::sdv_service_bundles_manifest::{
    // A structure of entire [SDV_MANIFEST_TEXTPROTO_FILENAME] file.
    SdvServiceBundleManifest,
    // Metadata of one service bundle.
    SdvServiceBundleManifestEntry,
};

/// Protobuf representation of the sdv service bundle manifest.
pub struct ProtobufServiceBundlesManifest {
    /// List of services bundles metadata loaded from the sdv apex.
    pub service_bundles: Vec<SdvServiceBundleManifestEntry>,
}

impl ProtobufServiceBundlesManifest {
    /// Creates a new manifest by loading from provided [PathBuf].
    pub fn new(path: &PathBuf) -> Result<Self> {
        let manifest_text = fs::read_to_string(path).with_context(|| {
            format!("Path {:?} not found, but was available previously.", path.display())
        })?;
        Self::from_protobuf_string(manifest_text)
            .with_context(|| format!("Corrupted protobuf message in [{:?}].", path.display()))
    }

    /// Creates a new manifest from [protobuf_message] string.
    fn from_protobuf_string(protobuf_message: String) -> Result<Self> {
        let manifest_proto_message = parse_from_str::<SdvServiceBundleManifest>(&protobuf_message)?;
        let service_bundles = manifest_proto_message.sdv_service_bundle_metadata;
        ensure!(!service_bundles.is_empty(), "Empty manifest");
        Ok(Self { service_bundles })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn test_nonexisting_path() {
        // GIVEN
        let unknown_file = PathBuf::from("");
        // WHEN
        let manifest_data = ProtobufServiceBundlesManifest::new(&unknown_file);
        // THEN
        assert!(manifest_data.is_err());
    }

    #[test]
    fn test_proto_structure_empty() {
        // GIVEN
        let protobuf_message = String::from("");
        // WHEN
        let manifest_data = ProtobufServiceBundlesManifest::from_protobuf_string(protobuf_message);
        // THEN
        assert!(manifest_data.is_err());
    }

    #[test]
    fn test_proto_structure_zero_service_bundles() {
        // GIVEN
        let protobuf_message = String::from("{}");
        // WHEN
        let manifest_data = ProtobufServiceBundlesManifest::from_protobuf_string(protobuf_message);
        // THEN
        assert!(manifest_data.is_err());
    }

    #[test]
    fn test_correct_proto_structure_one_bundle() {
        // GIVEN
        let protobuf_message = r##"
        sdv_service_bundle_metadata {
            name: "One"
            version_number: 42
            version_name: "Version name"
            native_library_path: "lib64/liboem_service_bundle_rust_sample.so"
        }"##;
        // WHEN
        let manifest_data =
            ProtobufServiceBundlesManifest::from_protobuf_string(protobuf_message.into());
        // THEN
        assert!(manifest_data.is_ok());
        let manifest = &manifest_data.unwrap().service_bundles[0];
        assert_eq!(manifest.name, "One");
        assert_eq!(manifest.version_number, 42);
        assert_eq!(&manifest.version_name, "Version name");
        assert_eq!(&manifest.native_library_path, "lib64/liboem_service_bundle_rust_sample.so");
        assert!(manifest.custom_metadata.is_empty());
    }

    #[test]
    fn test_correct_proto_structure_several_bundles() {
        // GIVEN
        let protobuf_message = r##"
        sdv_service_bundle_metadata { }
        sdv_service_bundle_metadata {
            name: "One"
        }
        sdv_service_bundle_metadata {
            name: "Two"
        }
        sdv_service_bundle_metadata {
            name: "Three"
        }
        sdv_service_bundle_metadata {
            name: "Drink"
        }"##;
        // WHEN
        let manifest_data =
            ProtobufServiceBundlesManifest::from_protobuf_string(protobuf_message.into());
        // THEN
        assert!(manifest_data.is_ok());
        let manifest_data = manifest_data.unwrap();
        assert_eq!(manifest_data.service_bundles[0].name, "");
        assert_eq!(manifest_data.service_bundles[1].name, "One");
        assert_eq!(manifest_data.service_bundles[2].name, "Two");
        assert_eq!(manifest_data.service_bundles[3].name, "Three");
        assert_eq!(manifest_data.service_bundles[4].name, "Drink");
    }
}
