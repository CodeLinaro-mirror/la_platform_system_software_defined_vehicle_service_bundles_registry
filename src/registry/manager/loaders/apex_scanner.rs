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
//! Module for scanning sdv service bundles in apexes.

use log::{debug, warn};
use rayon::prelude::*;
use std::ffi::OsStr;
use std::fs::DirEntry;
use std::path::{Path, PathBuf};

// Scanning and loading specific constants.
use super::constants::SDV_MANIFEST_TEXTPROTO_FILENAME;

/// SDV Apex simplified structure with paths to the apex folder and manifest file.
#[derive(Debug)]
pub struct SdvApex {
    /// Path to the apex folder.
    pub apex_path: PathBuf,
    /// Apex name.
    pub apex_name: String,
    /// Path to the sdv manifest file.
    pub manifest_path: PathBuf,
}

impl SdvApex {
    /// Creates a new sdv apex structure with the provided apex and manifest paths.
    fn new(apex_path: PathBuf, manifest_path: PathBuf) -> Option<Self> {
        apex_path.file_name().and_then(OsStr::to_str).map(str::to_string).map(|apex_name| Self {
            apex_path,
            apex_name,
            manifest_path,
        })
    }
}

/// Scanner for all the mounted apexes with a sdv service bundle manifest.
pub struct ApexScanner {}

impl ApexScanner {
    // Walk through the /apex directory in a way libapexutil does (http://shortn/_Yxsbb7YsD8).
    // We don't use libapexutil directly, because it only exposes a C++
    // interface that returns std::map - currently unsupported by libcxx
    // (https://cxx.rs/bindings.html#pending-bindings).
    //
    // Ideally, we'd use libapexutil for listing APEXes, *and* use a proto
    // extension to store SDV metadata in ApexManifest proto. but we'd need
    // the ApexManifest proto to first define field ID range available for
    // use by extensions.
    // TODO(287590702): Scan the Apex original manifest.
    #[tracing::instrument(name = "Scanning mounted apexes", fields(from = root))]
    pub fn scan(root: &str) -> Vec<SdvApex> {
        let Ok(apex_directory) = std::fs::read_dir(root) else {
            warn!("Root APEX directory not found: {root}");
            return Vec::new();
        };

        // Collect into a Vec first to make it parallelizable
        let initial_paths: Vec<PathBuf> =
            apex_directory.into_iter().filter_map(Self::convert_to_path).collect();

        initial_paths
            // Convert Vec<PathBuf> to a parallel iterator
            .into_par_iter()
            // filter versioned apexes and non-apex directories
            .filter_map(Self::filter_by_name)
            // detects sdv apexes only
            .filter_map(Self::detect_sdv_bundles)
            // Log found paths
            .map(Self::log_path)
            // return the result
            .collect()
    }

    /// Converts directory entries to PathBuf.
    /// log and filters paths like '..'.
    fn convert_to_path(entry: Result<DirEntry, std::io::Error>) -> Option<PathBuf> {
        entry
            .inspect_err(|e| warn!("Skipping directory with error: {e:#?}"))
            .map(|entry| entry.path())
            .ok()
    }

    /// Filters the apex by provide [apex_path].
    /// Only allows unversioned apexes and filters out 'sharedlibs' folders.
    ///
    /// For each APEX, there are multiple directories:
    /// * /apex/apex-name
    /// * /apex/apex-name@version - one for each version installed, probably
    fn filter_by_name(apex_path: PathBuf) -> Option<PathBuf> {
        // TODO(b/287590702): consider parsing /apex/apex-info-list.xml instead of walking the filesystem
        match apex_path.file_name()?.to_str() {
            // TODO(elisei): do we need load all the versions?
            Some(name) if name.contains('@') => {
                debug!("Skipping versioned APEX directory: {name}");
                None
            }
            Some(name) if name.contains("sharedlibs") => {
                debug!("Skipping sharedlibs directory");
                None
            }
            // TODO(elisei): test empty or invalid paths
            Some(_) => {
                debug!("Available APEX directory {}", apex_path.display());
                Some(apex_path)
            }
            None => None,
        }
    }

    /// Detects service bundle by checking different types of manifest files in the [apex_path].
    fn detect_sdv_bundles(apex_path: PathBuf) -> Option<SdvApex> {
        // Textproto manifest
        Self::detect_sdv_bundles_by_manifest_file(
            apex_path.clone(),
            SDV_MANIFEST_TEXTPROTO_FILENAME,
        )
        // TODO(357066862): add fallback to binary protobuf format
    }

    /// Detects service bundle by checking a [manifest_file] in the [apex_path].
    fn detect_sdv_bundles_by_manifest_file(
        apex_path: PathBuf,
        manifest_file: &str,
    ) -> Option<SdvApex> {
        // create a full path to the metadata files
        let manifest_path = Path::join(&apex_path, PathBuf::from(manifest_file));
        debug!("{:?} path exists: {}", manifest_path.display(), manifest_path.exists());
        // checks if the metadata exists
        manifest_path.exists().then_some(SdvApex::new(apex_path, manifest_path)?)
    }

    /// Utility function for logging one sdv apex.
    fn log_path(sdv_apex: SdvApex) -> SdvApex {
        debug!("Found sdv bundle manifest: {:#?}", sdv_apex.manifest_path.display());
        sdv_apex
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::create_dir_all;
    use std::fs::File;
    use std::os::unix::ffi::OsStrExt;
    use std::path::PathBuf;
    use tempfile::tempdir;
    use tempfile::TempDir;
    // [invalid] unicode bytes array from [OsStr::to_string_lossy] doc.
    const INVALID_UNICODE_ARRAY: [u8; 4] = [0x66, 0x6f, 0x80, 0x6f];

    //////////////////////////////////////////////
    //  Testing SdvApex::new() method.          //
    //////////////////////////////////////////////

    #[test]
    fn test_sdvapex_creation() {
        // GIVEN
        let apex_path = PathBuf::from("/apex/com.sdv.test/");
        let manifest_path = PathBuf::from("/apex/com.sdv.test/etc/manifest.file");
        // WHEN
        let result = SdvApex::new(apex_path.clone(), manifest_path.clone());
        // THEN
        assert!(result.is_some());
        let result = result.unwrap();
        assert_eq!(&result.apex_path, &apex_path);
        assert_eq!(&result.apex_name, "com.sdv.test");
        assert_eq!(&result.manifest_path, &manifest_path);
    }

    #[test]
    fn test_sdvapex_creation_failure() {
        // GIVEN
        let malformed_path = PathBuf::from(OsStr::from_bytes(&INVALID_UNICODE_ARRAY[..]));
        let manifest_path = PathBuf::from("/apex/com.sdv.test/etc/manifest.file");
        // WHEN
        let result = SdvApex::new(malformed_path, manifest_path);
        // THEN
        assert!(result.is_none());
    }

    //////////////////////////////////////////////
    //  Testing ApexScanner::scan() method.     //
    //////////////////////////////////////////////

    #[test]
    fn test_nonexisting_folder() {
        // GIVEN
        let nonexisting_dir = String::from("");
        // WHEN
        let result = ApexScanner::scan(&nonexisting_dir);
        // THEN
        assert!(result.is_empty());
    }

    #[test]
    fn test_empty_folder() {
        // GIVEN
        let empty_dir = tempdir().unwrap();
        // WHEN
        let result = ApexScanner::scan(&empty_dir.path().to_string_lossy());
        // THEN
        assert!(result.is_empty());
    }

    #[test]
    fn test_folder_with_no_sdv_apexes() {
        // GIVEN
        let new_dir = tempdir().unwrap();
        create_sdv_apex_folder(&new_dir, "folder", "non_manifest.file");
        // WHEN
        let result = ApexScanner::scan(&new_dir.path().to_string_lossy());
        // THEN
        assert!(result.is_empty());
    }

    #[test]
    fn test_folder_with_sdv_apex() {
        // GIVEN
        let new_dir = tempdir().unwrap();
        let (apex_path, apex_name, manifest_file_path) =
            create_sdv_apex_folder(&new_dir, "com.sdv.google", SDV_MANIFEST_TEXTPROTO_FILENAME);
        // WHEN
        let result = ApexScanner::scan(&new_dir.path().to_string_lossy());
        // THEN
        assert_eq!(result.len(), 1);
        assert_eq!(result[0].apex_path, apex_path);
        assert_eq!(result[0].apex_name, apex_name);
        assert_eq!(result[0].manifest_path, manifest_file_path);
    }

    #[test]
    fn test_folder_with_complex_structure() {
        // GIVEN
        let new_dir = tempdir().unwrap();
        // non-sdv apex.
        create_sdv_apex_folder(&new_dir, "com.sdv.android.adbd", "sample.txt");
        // non-sdv apex.
        create_sdv_apex_folder(&new_dir, "com.sdv.non.sdv", "tst.protobuf");
        // scanner should skip sharedlibs.
        create_sdv_apex_folder(&new_dir, "sharedlibs", SDV_MANIFEST_TEXTPROTO_FILENAME);

        // SBR sample #0 to be found
        let (apex_path_0, apex_name_0, manifest_file_path_0) =
            create_sdv_apex_folder(&new_dir, "sbr_sample", SDV_MANIFEST_TEXTPROTO_FILENAME);
        // Versioned version of SBR sample #1 to be skipped.
        create_sdv_apex_folder(&new_dir, "sbr_sample@999", SDV_MANIFEST_TEXTPROTO_FILENAME);

        // SBR sample #1 to be found
        let (apex_path_1, apex_name_1, manifest_file_path_1) =
            create_sdv_apex_folder(&new_dir, "sbr_sample_2", SDV_MANIFEST_TEXTPROTO_FILENAME);
        // Versioned version of SBR sample #2 to be skipped.
        create_sdv_apex_folder(&new_dir, "sbr_sample_2@352090000", SDV_MANIFEST_TEXTPROTO_FILENAME);

        // Only versioned version of SBR sample #3 to be skipped.
        create_sdv_apex_folder(&new_dir, "sbr_sample_3@", SDV_MANIFEST_TEXTPROTO_FILENAME);

        // WHEN
        let result = ApexScanner::scan(&new_dir.path().to_string_lossy());
        // THEN
        assert_eq!(result.len(), 2);
        assert_eq!(result[0].apex_path, apex_path_0);
        assert_eq!(result[0].apex_name, apex_name_0);
        assert_eq!(result[0].manifest_path, manifest_file_path_0);
        assert_eq!(result[1].apex_path, apex_path_1);
        assert_eq!(result[1].apex_name, apex_name_1);
        assert_eq!(result[1].manifest_path, manifest_file_path_1);
    }

    //////////////////////////////////////////////
    //   Testing utility functions.             //
    //////////////////////////////////////////////

    /// Creates in [tmp_dir] a new apex folder [apex_name] with the provided [file_name].
    fn create_sdv_apex_folder(
        tmp_dir: &TempDir,
        apex_name: &str,
        file_name: &str,
    ) -> (PathBuf, String, PathBuf) {
        // Generate full apex path.
        let apex_path = tmp_dir.path().join(apex_name);
        // Generate full file path.
        let file_path = apex_path.join(file_name);
        // Create all folders for the file.
        create_dir_all(file_path.parent().unwrap()).unwrap();
        // Create an empty file.
        File::create(file_path.clone()).unwrap();
        (apex_path, String::from(apex_name), file_path)
    }
}
