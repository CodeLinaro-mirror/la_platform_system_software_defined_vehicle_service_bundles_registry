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
//! File path(es) validation in a loaded service bundle metadata.
use anyhow::{Result, ensure};
use std::path::Component::ParentDir;
use std::path::Path;
use std::path::PathBuf;

/// File path(es) validator.
pub struct FilePathValidator {
    root_path: PathBuf,
}

impl FilePathValidator {
    /// Create a new file path validator with the provide root directory to verify.
    pub fn new<P: Into<PathBuf>>(root_path: P) -> FilePathValidator {
        Self { root_path: root_path.into() }
    }
    /// Validates that provided [file_path] exists.
    pub fn validate(&self, file_path: &Path) -> Result<()> {
        ensure!(file_path.exists(), "File not found in '{:#?}'.", file_path.display());
        ensure!(
            self.is_path_safe(file_path),
            "File path is not safe '{:#?}'.",
            file_path.display()
        );
        Ok(())
    }

    /// Validates that provided optional [file_path] is omitted or provided, but exists.
    pub fn validate_optional(&self, file_path: &Option<PathBuf>) -> Result<()> {
        let Some(file_path) = file_path.as_ref() else {
            // Optional field is not mandatory and it shall not break the validation.
            return Ok(());
        };
        self.validate(file_path)
    }

    // Return true if path is safe.
    // Only file paths are safe. Folders are not allowed.
    // Paths with references to the parent directory (i.e. '..') are not safe.
    // Paths out of the provide [root_prefix] are also not safe.
    // Symlinks are only allowed if they point to a file under [root_prefix]
    fn is_path_safe(&self, file_path: &Path) -> bool {
        let Ok(canonical_path) = file_path.canonicalize() else {
            return false;
        };
        file_path.is_absolute()
            && canonical_path.is_file()
            && !file_path.components().any(|component| matches!(component, ParentDir))
            && canonical_path.starts_with(self.root_path.as_path())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::{self, create_dir_all};
    use tempfile::{NamedTempFile, TempDir};

    //////////////////////////////////////////////
    //  Testing is_path_safe() method.          //
    //////////////////////////////////////////////

    #[test]
    fn test_is_path_safe_path_is_safe() {
        // GIVEN
        let (apex_dir, file_path) = create_tmp_file("etc/configurations/file.json");
        // WHEN
        let result = FilePathValidator::new(apex_dir.path()).is_path_safe(&file_path);
        // THEN
        assert!(result);
    }

    #[test]
    fn test_is_path_safe_path_is_relative_and_not_safe() {
        // GIVEN
        let (apex_dir, mut file_path) = create_tmp_file("etc/config.bp");
        assert!(file_path.pop());
        file_path.push("../etc/config.bp");
        assert!(file_path.is_file(), "We should create an existing file: {}", file_path.display());
        // WHEN
        let result = FilePathValidator::new(apex_dir.path()).is_path_safe(&file_path);
        // THEN
        assert!(!result);
    }

    #[test]
    fn test_is_path_safe_path_is_absolute_and_not_safe() {
        // GIVEN
        let (apex_dir, _file_path) = create_tmp_file("package/etc/config.bp");
        let (_other_apex_dir, other_file) = create_tmp_file("OTHER.package/etc/config.bp");
        // WHEN
        let result = FilePathValidator::new(apex_dir.path()).is_path_safe(&other_file);
        // THEN
        assert!(!result);
    }

    #[test]
    fn test_is_path_safe_path_folder_not_safe() {
        // GIVEN
        let (apex_dir, mut file_path) = create_tmp_file("apex/etc/config.bp");
        assert!(file_path.pop());
        // WHEN
        let result = FilePathValidator::new(apex_dir.path()).is_path_safe(&file_path);
        // THEN
        assert!(!result);
    }

    #[test]
    fn test_symlink_is_safe_in_the_same_apex() {
        // GIVEN
        let (apex_dir, origin) = create_tmp_file("etc/config.bp");
        let symlink_path = apex_dir.path().join("symlink_in_the_same_apex.bp");
        // Create a symlink referencing the file in the same APEX.
        std::fs::soft_link(&origin, &symlink_path).unwrap();
        assert!(symlink_path.is_file(), "Symlink doesn't exist: {}", symlink_path.display());
        // WHEN
        let is_safe_result = FilePathValidator::new(apex_dir.path()).is_path_safe(&symlink_path);
        // THEN
        assert!(
            is_safe_result,
            "Symlink [{}] (canonical [{}]) should be safe for the same APEX [{}]",
            symlink_path.display(),
            symlink_path.canonicalize().map_or_else(
                |err| format!("failed to canonicalize due to '{err}'"),
                |path| path.display().to_string()
            ),
            apex_dir.path().display()
        );
    }

    #[test]
    fn test_symlink_is_not_safe_from_another_apex() {
        // GIVEN
        let (apex_dir1, origin) = create_tmp_file("etc/first_apex_config.bp");
        let (apex_dir2, _) = create_tmp_file("etc/second_apex_config.bp");
        // Two different APEX folders.
        assert_ne!(apex_dir1.path(), apex_dir2.path());
        // 2d APEX wants to have a symlink to the 1st one.
        let symlink_path = apex_dir2.path().join("etc/symlink_to_other_apex.bp");
        // Create all folders for the symlink.
        create_dir_all(symlink_path.parent().unwrap()).unwrap();
        // Create a symlink referencing the file in the OTHER APEX.
        std::fs::soft_link(&origin, &symlink_path).unwrap();
        assert!(symlink_path.is_file(), "Symlink doesn't exist: {}", symlink_path.display());
        // WHEN
        let is_safe_result = FilePathValidator::new(apex_dir2.path()).is_path_safe(&symlink_path);
        // THEN
        assert!(
            !is_safe_result,
            "Symlink [{}] (canonical [{}]) should be NOT safe from APEX [{}] to another APEX [{}]",
            symlink_path.display(),
            symlink_path.canonicalize().map_or_else(
                |err| format!("failed to canonicalize due to '{err}'"),
                |path| path.display().to_string()
            ),
            apex_dir2.path().display(),
            apex_dir1.path().display(),
        );
    }

    //////////////////////////////////////////////
    //  Testing mandatory path validation.      //
    //////////////////////////////////////////////

    #[test]
    fn test_validate_lib_path_is_empty() {
        // GIVEN
        let path = PathBuf::from("");
        // WHEN
        let result = FilePathValidator::new("").validate(&path);
        // THEN
        assert!(result.is_err(), "Result: {result:#?}");
    }

    #[test]
    fn test_validate_existing_safe_path() {
        // GIVEN
        let tmp_dir = NamedTempFile::new().unwrap();
        // WHEN
        let result = FilePathValidator::new("/").validate(tmp_dir.path());
        // THEN
        assert!(result.is_ok(), "Result: {result:#?}");
    }

    //////////////////////////////////////////////
    //  Testing optional path validation.       //
    //////////////////////////////////////////////

    #[test]
    fn test_validate_optional_path_none() {
        // GIVEN
        let none_path = None;
        // WHEN
        let result = FilePathValidator::new("/").validate_optional(&none_path);
        // THEN
        assert!(result.is_ok(), "Result: {result:#?}");
    }

    #[test]
    fn test_validate_optional_path_some() {
        // GIVEN
        let tmp_dir = NamedTempFile::new().unwrap();
        let optional_path: Option<PathBuf> = Some(tmp_dir.path().to_path_buf());
        // WHEN
        let result = FilePathValidator::new("/").validate_optional(&optional_path);
        // THEN
        assert!(result.is_ok(), "Result: {result:#?}");
    }

    //////////////////////////////////////////////
    //   Testing utility functions.             //
    //////////////////////////////////////////////

    /// Create a temporary file with [file_name] path.
    fn create_tmp_file(file_name: &str) -> (TempDir, PathBuf) {
        let temp_dir = tempfile::tempdir().unwrap();
        let temp_file_path = temp_dir.path().join(file_name);
        // Create all folders for the file.
        create_dir_all(temp_file_path.parent().unwrap()).unwrap();
        // Create an empty file.
        fs::write(&temp_file_path, "").unwrap();
        (temp_dir, temp_file_path)
    }
}
