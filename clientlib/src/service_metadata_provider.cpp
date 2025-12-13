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
//
// The library provides the service bundle metadata to service bundle.
// The library allows to read own metadata from apex and be propagated
// to the service bundle library.

#include "service_metadata_provider.h"

#include "sdv_service_bundle_metadata/cxx_bridge.rs.h"

#include <android-base/expected.h>
#include <rust/cxx.h>

using sdv::SdvResult;
using sdv::SdvStatus;
using sdv::SdvStatusCode;

namespace android::sdv {
SdvResult<SdvServiceBundleManifestEntry> GetServiceBundleMetadata(
        const sdv_comms::id::ServiceFqin& service_fqin) {
    try {
        const std::string fqin_str = service_fqin.ToString();
        rust::Vec<uint8_t> metadata_bytes = get_service_bundles_metadata_cxx(fqin_str);
        SdvServiceBundleManifestEntry metadata;
        if (!metadata.ParseFromArray(metadata_bytes.data(), metadata_bytes.size())) {
            return android::base::unexpected<SdvStatus>(SdvStatusCode::kFailedPrecondition);
        }
        return metadata;
    } catch (const rust::Error& e) {
        // An extern "Rust" function returning a Result turns into a throw in C++ if the Rust side
        // produces an error.
        return android::base::unexpected<SdvStatus>(SdvStatusCode::kNotFound);
    }
}
}  // namespace android::sdv
