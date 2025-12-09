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
//! Service bundle name validation in a loaded service bundle metadata.
use anyhow::{Context, Result};

/// Service bundle name validator according to SDV name convention.
/// Ref: https://docs.partner.android.com/automotive/sdv/core-areas/naming-conventions#service-name
pub struct ServiceBundleNameValidator {}

impl ServiceBundleNameValidator {
    /// Validates that the sdv service bundle name is valid.
    pub fn validate(name: &str) -> Result<()> {
        // Use an existing SDV comm stack validation.
        sdv_comms_id_validator::validate_service_name(name)
            .with_context(|| format!("Service bundle name is not valid: '{name}'"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    // Name convention service bundle name length limit.
    use sdv_comms_id_validator::SERVICE_NAME_MAX_LENGTH_BYTES;

    #[test]
    fn test_name_is_empty() {
        // GIVEN
        let name = "";
        // WHEN
        let result = ServiceBundleNameValidator::validate(name);
        // THEN
        assert!(result.is_err(), "Result: {result:#?}");
    }

    #[test]
    fn test_name_starts_with_lowercase() {
        // GIVEN
        let name = "serviceBundle";
        // WHEN
        let result = ServiceBundleNameValidator::validate(name);
        // THEN
        assert!(result.is_err(), "Result: {result:#?}");
    }

    #[test]
    fn test_name_is_too_big() {
        // GIVEN
        let name = String::from_iter(['A'; SERVICE_NAME_MAX_LENGTH_BYTES + 1]);
        // WHEN
        let result = ServiceBundleNameValidator::validate(&name);
        // THEN
        assert!(result.is_err(), "Result: {result:#?}");
    }

    #[test]
    fn test_name_with_consecutive_underscores() {
        // GIVEN
        let name = "Service__Name";
        // WHEN
        let result = ServiceBundleNameValidator::validate(name);
        // THEN
        assert!(result.is_err(), "Result: {result:#?}");
    }

    #[test]
    fn test_name_with_special_symbols() {
        assert!(ServiceBundleNameValidator::validate("Service.name").is_err());
        assert!(ServiceBundleNameValidator::validate("Service@name").is_err());
        assert!(ServiceBundleNameValidator::validate("Service%name").is_err());
        assert!(ServiceBundleNameValidator::validate("Service^name").is_err());
        assert!(ServiceBundleNameValidator::validate("Service*name").is_err());
        assert!(ServiceBundleNameValidator::validate("Service(name").is_err());
        assert!(ServiceBundleNameValidator::validate("Service)name").is_err());
    }

    #[test]
    fn test_name_with_max_size() {
        // GIVEN
        let name = String::from_iter(['A'; SERVICE_NAME_MAX_LENGTH_BYTES]).to_string();
        // WHEN
        let result = ServiceBundleNameValidator::validate(&name);
        // THEN
        assert!(result.is_ok(), "Result: {result:#?}");
    }

    #[test]
    fn test_name_with_letters_only() {
        // GIVEN
        let name = "ServiceBundleName";
        // WHEN
        let result = ServiceBundleNameValidator::validate(name);
        // THEN
        assert!(result.is_ok(), "Result: {result:#?}");
    }

    #[test]
    fn test_name_with_letters_and_underscore() {
        // GIVEN
        let name = "Service_Bundle_Name";
        // WHEN
        let result = ServiceBundleNameValidator::validate(name);
        // THEN
        assert!(result.is_ok(), "Result: {result:#?}");
    }

    #[test]
    fn test_name_with_letters_numbers_and_underscore() {
        // GIVEN
        let name = "Service_Bundle_Name_999";
        // WHEN
        let result = ServiceBundleNameValidator::validate(name);
        // THEN
        assert!(result.is_ok(), "Result: {result:#?}");
    }
}
