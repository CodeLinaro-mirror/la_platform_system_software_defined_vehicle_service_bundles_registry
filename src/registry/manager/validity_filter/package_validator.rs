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
//! Service bundle package name validation in a loaded service bundle metadata.
use anyhow::{Context, Result};

/// Package name validator according to SDV name convention.
/// Ref: https://docs.partner.android.com/automotive/sdv/core-areas/naming-conventions#package-name
pub struct ServiceBundlePackageValidator {}

impl ServiceBundlePackageValidator {
    /// Validates that the sdv service bundle package is valid.
    pub fn validate(package: &str) -> Result<()> {
        // Use an existing SDV comm stack validation.
        sdv_comms_id_validator::validate_package_namespace(package)
            .with_context(|| format!("Service bundle package is not valid: '{package}'"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_package_is_empty() {
        // GIVEN
        let package = "";
        // WHEN
        let result = ServiceBundlePackageValidator::validate(package);
        // THEN
        assert!(result.is_err(), "Result: {result:#?}");
    }

    #[test]
    fn test_package_ends_with_dot() {
        // GIVEN
        let package = "com.sdv.oem.";
        // WHEN
        let result = ServiceBundlePackageValidator::validate(package);
        // THEN
        assert!(result.is_err(), "Result: {result:#?}");
    }

    #[test]
    fn test_package_correct() {
        // GIVEN
        let package = "com.sdv.oem.tire_pressure";
        // WHEN
        let result = ServiceBundlePackageValidator::validate(package);
        // THEN
        assert!(result.is_ok(), "Result: {result:#?}");
    }
}
