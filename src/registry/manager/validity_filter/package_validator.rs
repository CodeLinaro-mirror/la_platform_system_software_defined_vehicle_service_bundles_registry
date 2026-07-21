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
use anyhow::{Context, Result, bail};

/// Package name validator according to SDV name convention.
/// Ref: https://docs.partner.android.com/automotive/sdv/core-areas/naming-conventions#package-name
pub struct ServiceBundlePackageValidator {}

impl ServiceBundlePackageValidator {
    /// Validates that the sdv service bundle package is valid.
    pub fn validate(package: &str) -> Result<()> {
        if sdv_middleware_flags::spiffe_id() {
            if package.starts_with("com.android.sdv.sys.") || package.starts_with("sui.") {
                bail!(
                    "Package name cannot start with reserved namespaces 'com.android.sdv.sys.' \
                    or 'sui.'"
                );
            }
        }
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

    #[test]
    fn test_package_restricted_namespaces_when_spiffe_id_enabled() {
        // GIVEN
        sdv_middleware_flags::set_spiffe_id(true);

        let sys_package = "com.android.sdv.sys.some_package";
        let sui_package = "sui.another_package";

        // WHEN
        let sys_result = ServiceBundlePackageValidator::validate(sys_package);
        let sui_result = ServiceBundlePackageValidator::validate(sui_package);

        // THEN
        assert!(sys_result.is_err(), "Expected error for sys package. Result: {sys_result:#?}");
        assert!(sui_result.is_err(), "Expected error for sui package. Result: {sui_result:#?}");
    }

    #[test]
    fn test_package_restricted_namespaces_when_spiffe_id_disabled() {
        // GIVEN
        sdv_middleware_flags::set_spiffe_id(false);

        let sys_package = "com.android.sdv.sys.some_package";
        let sui_package = "sui.another_package";

        // WHEN
        let sys_result = ServiceBundlePackageValidator::validate(sys_package);
        let sui_result = ServiceBundlePackageValidator::validate(sui_package);

        // THEN
        assert!(sys_result.is_ok(), "Expected success for sys package. Result: {sys_result:#?}");
        assert!(sui_result.is_ok(), "Expected success for sui package. Result: {sui_result:#?}");
    }
}
