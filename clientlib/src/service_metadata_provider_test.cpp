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

#include "service_metadata_provider.h"

#include "rust/cxx.h"
#include "sdv/identity.hpp"
#include "sdv/status.h"
#include "sdv_service_bundles_manifest.pb.h"

#include <gmock/gmock.h>
#include <gtest/gtest.h>

#include <stdexcept>

namespace android::sdv {

using ::sdv::SdvStatusCode;
using sdv_comms::id::ServiceFqin;

TEST(ServiceMetadataProviderTest, GetMetadataSuccess) {
    // The Service Bundle really exists and is by the current component
    auto valid_fqin = ServiceFqin::Create("vm",
                                          "com.android.sdv.sample.service_bundles_registry.apex_"
                                          "with_one_service_bundle_rust",
                                          "SampleRustForServiceBundlesRegistry", "instance")
                              .value();
    auto expected_metadata_name = "SampleRustForServiceBundlesRegistry";

    auto result = GetServiceBundleMetadata(valid_fqin);

    ASSERT_TRUE(result.ok());
    EXPECT_EQ(result.value().name(), expected_metadata_name);
}

TEST(ServiceMetadataProviderTest, GetMetadataFailNonexistentFqin) {
    // Not a real Service Bundle in SDV
    auto nonexistent_fqin =
            ServiceFqin::Create("vm", "com.sdv.nonexistent", "NonExistentService", "instance")
                    .value();

    auto result = GetServiceBundleMetadata(nonexistent_fqin);

    ASSERT_FALSE(result.ok());
    EXPECT_EQ(result.error().getStatusCode(), SdvStatusCode::kNotFound);
}

}  // namespace android::sdv
