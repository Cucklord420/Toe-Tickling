// SPDX-License-Identifier: AGPL-3.0-only

/// Resolve only the OS temporary parent before creating the fixture. A system
/// alias (common on macOS) must not mask the symlinks under test. Production
/// source and target paths still pass through the lexical ancestry guards.
pub fn tempdir() -> tempfile::TempDir {
    let parent = std::env::temp_dir();
    #[cfg(unix)]
    let parent = parent.canonicalize().expect("resolve temporary parent");
    tempfile::tempdir_in(parent).expect("create disposable fixture")
}
