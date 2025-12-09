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

#pragma once

#include "sdv_service_bundles_manifest.pb.h"

#include <sdv/identity.hpp>
#include <sdv/status.hpp>

namespace android::sdv {
// Retrieves the metadata of a given Service Bundle identified by FQIN.
::sdv::SdvResult<::SdvServiceBundleManifestEntry> GetServiceBundleMetadata(
        const sdv_comms::id::ServiceFqin& service_fqin);
}  // namespace android::sdv
