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

//! CXX bridge for the Service Bundles Registry client library.

use protobuf::Message;
use sdv_comms::id::ServiceFqin;
use std::str::FromStr;

/// A CXX bridge to allow the Rust function to be called from C++.
#[cxx::bridge]
pub mod ffi {
    extern "Rust" {
        /// Retrieves the Service Bundle metadata for a service FQIN.
        ///
        /// The metadata is returned as a serialized protobuf byte vector.
        /// On the following errors, this function will throw a C++ exception:
        /// 1. `service_fqin_str` fails to be parsed into `ServiceFqin`
        /// 2. the metadata file fails to be read or is empty
        /// 3. the metadata fails to be deserialized into proto
        /// 4. the specific FQIN is not configured in any metadata file
        /// 5. the metadata proto returned from Rust fails to be serialized into bytes
        pub fn get_service_bundles_metadata_cxx(service_fqin_str: &str) -> Result<Vec<u8>>;
    }
}

/// Implementation of the function callable from C++ that returns metadata of a specific Service Bundle.
pub fn get_service_bundles_metadata_cxx(service_fqin_str: &str) -> anyhow::Result<Vec<u8>> {
    let fqin = ServiceFqin::from_str(service_fqin_str)
        .map_err(|e| anyhow::anyhow!("Failed to parse ServiceFqin: {}", e))?;

    let metadata_proto =
        sdv_service_bundle_metadata::get_current_apex_service_bundles_metadata(&fqin)?;

    metadata_proto.write_to_bytes().map_err(anyhow::Error::from)
}

#[cfg(test)]
mod tests {
    use super::*;
    use sdv_service_bundles_manifest::sdv_service_bundles_manifest::SdvServiceBundleManifestEntry;

    #[test]
    fn test_get_service_bundles_metadata_cxx_fail_with_invalid_fqin() {
        let fqin_str = "invalid-fqin";

        let result = get_service_bundles_metadata_cxx(fqin_str);

        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("Failed to parse ServiceFqin"));
    }

    #[test]
    fn test_get_service_bundles_metadata_cxx_fail_with_nonexisting_metadata() {
        let fqin_str = "vm:com.sdv.nonexisting.Bundle/service";

        let result = get_service_bundles_metadata_cxx(fqin_str);

        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("Can not read SDV metadata from path"));
    }

    #[test]
    fn test_get_service_bundles_metadata_cxx_success() {
        let fqin_str = "vm:com.android.sdv.sample.service_bundles_registry.apex_with_one_service_bundle_rust.SampleRustForServiceBundlesRegistry/instance";
        let service_bundle_name = "SampleRustForServiceBundlesRegistry";

        let result = get_service_bundles_metadata_cxx(fqin_str);

        assert!(result.is_ok());

        let bytes = result.unwrap();
        let metadata = SdvServiceBundleManifestEntry::parse_from_bytes(&bytes).unwrap();
        assert_eq!(metadata.name, service_bundle_name);
    }
}
