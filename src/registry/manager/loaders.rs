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
//! Set of "loaders" for loading apexes, service bundles and related meta-data
//! Loader for the SDV specific meta-data.

// Set of commonly used constants.
pub mod constants;

// Scanner for all the sdv apex packages available locally on the system.
pub mod apex_scanner;

// Loader for metadata.
pub mod metadata_loader;
