//! Build-time discovery of the Enlightenment Foundation Libraries. This crate is a *build dependency*: used from `build.rs` files, never in the shipped artifact. It exists because the EFL's install layout is not uniform and getting it wrong produces failures that name something other than what is wrong.
//!
//! # Why this is not a one-liner
//!
//! `pkg-config` finds the EFL installed on the machine, frequently not the one intended. Two failure modes, both silent until runtime: headers from one prefix and shared libraries from another (links, then loads the wrong ABI); or the library directory on the link line but not the runtime search path (builds, then fails to start with `error while loading shared libraries`). Both are addressed by making the prefix an explicit input ([`discover_in`]) and emitting an explicit runtime search path ([`EflInstall::emit_rpath`]).
//!
//! # Example
//!
//! ```no_run
//! // build.rs of a binary that links the EFL
//! let efl = enkindle_build::discover().expect("the EFL must be installed");
//! efl.emit_cargo_directives();
//! // A library crate cannot set the runtime path of the binary that links it, so the binary's own build script has to do it.
//! efl.emit_rpath();
//! ```

use std::fmt;
use std::path::{Path, PathBuf};
use std::process::Command;

/// The pkg-config modules the bindings need, in link order. `ecore` comes before `elementary` because Elementary depends on it; the linker resolves left to right for static archives and does not care for shared objects, but keeping the order stable makes the emitted command lines comparable between builds.
pub const MODULES: &[&str] = &[
    "eina",
    "eo",
    "ecore",
    "ecore-file",
    "ecore-evas",
    "evas",
    "edje",
    "elementary",
];

/// The modules the manifest tool links, in link order. `eolian` is not in [`MODULES`]: consumer builds must not load libeolian, which is a parser and not part of the runtime.
const EOLIAN_MODULES: &[&str] = &["eina", "eolian"];

/// The oldest EFL the bindings are written against.
pub const MINIMUM_VERSION: (u32, u32) = (1, 30);

/// The newest EFL the bindings are written against, exclusive.
pub const MAXIMUM_VERSION: (u32, u32) = (2, 0);

/// The development version string the 1.30 branch reports before release. The branch is the 1.30 API, but `meson.build` still says `1.28.99` until the release version is bumped. Accept it only when the caller opts in with `ENKINDLE_EFL_DEV=1`, so a real 1.28 tree is still refused.
pub const DEVELOPMENT_VERSION: (u32, u32, u32) = (1, 29, 99);

/// A discovered EFL installation.
#[derive(Debug, Clone)]
pub struct EflInstall {
    pub prefix: PathBuf,
    pub version: Version,
    pub lib_dirs: Vec<PathBuf>,
    pub libs: Vec<String>,
    /// Header directories pkg-config reports for the same modules. The bindings do not read headers, but the C shim does. The list also holds include directories of the EFL's own dependencies, so only the EFL's directories are guaranteed under [`Self::prefix`].
    pub include_dirs: Vec<PathBuf>,
}

/// A dotted EFL version, e.g. `1.28.99`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Version {
    pub major: u32,
    pub minor: u32,
    pub patch: u32,
}

impl Version {
    /// Parses `1.28.99`. A missing patch component is read as `0`.
    pub fn parse(text: &str) -> Result<Self, DiscoverError> {
        let mut parts = text.split('.');
        let major = parts.next().unwrap_or_default();
        let minor = parts.next().unwrap_or("0");
        let patch = parts.next().unwrap_or("0");

        let parse = |s: &str, what: &str| -> Result<u32, DiscoverError> {
            s.parse::<u32>()
                .map_err(|_| DiscoverError::MalformedVersion {
                    text: text.to_owned(),
                    component: what.to_owned(),
                })
        };

        Ok(Self {
            major: parse(major, "major")?,
            minor: parse(minor, "minor")?,
            patch: parse(patch, "patch")?,
        })
    }
}

impl fmt::Display for Version {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}.{}", self.major, self.minor, self.patch)
    }
}

/// Why the EFL could not be found or could not be used.
#[derive(Debug)]
pub enum DiscoverError {
    /// `pkg-config` is not on the path.
    PkgConfigMissing,
    /// `pkg-config` exited non-zero for one of the requested modules.
    PkgConfigFailed {
        module: String,
        status: Option<i32>,
        stderr: String,
    },
    /// A `.pc` file could not be parsed.
    MalformedVersion { text: String, component: String },
    /// The installation was found but its version is outside the supported range.
    UnsupportedVersion { found: Version },
    /// The prefix holds no `pkgconfig` directory.
    NoPkgConfigDirectory { prefix: PathBuf },
    /// A library or include directory that is not an absolute path. The linker or compiler would treat it as relative to the working directory, and would not find the library or the header.
    NotADirectory { path: String },
    /// The pkg-config `prefix` variable is empty. Without a prefix the build cannot locate headers, libraries or the pkgconfig directory.
    EmptyPrefix,
    /// The pkg-config `prefix` variable is not an absolute path. A relative prefix would not locate the installation.
    NotAbsolute { path: PathBuf },
}

impl fmt::Display for DiscoverError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::PkgConfigMissing => write!(
                f,
                "pkg-config was not found. The EFL is located through pkg-config, \
                 because the EFL's install layout is not uniform enough to guess."
            ),
            Self::PkgConfigFailed {
                module,
                status,
                stderr,
            } => {
                write!(f, "pkg-config could not resolve the '{module}' module")?;
                if let Some(status) = status {
                    write!(f, " (exit status {status})")?;
                }
                if !stderr.trim().is_empty() {
                    write!(f, ":\n{}", stderr.trim())?;
                }
                Ok(())
            }
            Self::MalformedVersion { text, component } => {
                write!(f, "the version '{text}' has an unparsable {component}")
            }
            Self::UnsupportedVersion { found } => write!(
                f,
                "the EFL {found} was found, but these bindings target EFL \
                 {}.{} and newer, below {}.{}. A 1.28.99 development tree is \
                 accepted only with ENKINDLE_EFL_DEV=1.",
                MINIMUM_VERSION.0, MINIMUM_VERSION.1, MAXIMUM_VERSION.0, MAXIMUM_VERSION.1
            ),
            Self::NoPkgConfigDirectory { prefix } => write!(
                f,
                "there is no pkgconfig directory under '{}'. The prefix must be the \
                 directory that contains include/ and one of lib/ or lib64/.",
                prefix.display()
            ),
            Self::NotADirectory { path } => write!(
                f,
                "'{path}' is not an absolute path. The linker or compiler would \
                 treat it as relative to the working directory."
            ),
            Self::EmptyPrefix => write!(
                f,
                "pkg-config reported an empty prefix for 'elementary'. The EFL \
                 install prefix could not be determined."
            ),
            Self::NotAbsolute { path } => write!(
                f,
                "the prefix '{}' is not an absolute path. The EFL install \
                 prefix must be absolute.",
                path.display()
            ),
        }
    }
}

impl std::error::Error for DiscoverError {}

/// Finds the EFL the way the system is configured to find it. Honours `PKG_CONFIG_PATH`, so a caller that needs a specific installation sets the environment rather than this function's arguments.
pub fn discover() -> Result<EflInstall, DiscoverError> {
    discover_modules(MODULES, "elementary")
}

fn discover_modules(modules: &[&str], version_module: &str) -> Result<EflInstall, DiscoverError> {
    let mut libs = Vec::new();
    let mut lib_dirs = Vec::new();
    let mut include_dirs = Vec::new();

    for module in modules {
        let libs_out = pkg_config_output(&["--libs-only-l", module])?;
        for lib in libs_out.split_whitespace() {
            // pkg-config --libs-only-l prints -lfoo per library; strip -l to get the name, or "leina" is not a library.
            let name = lib.strip_prefix("-l").unwrap_or(lib);
            if !libs.iter().any(|l: &String| l == name) {
                libs.push(name.to_owned());
            }
        }

        let dirs_out = pkg_config_output(&["--libs-only-L", module])?;
        for dir in dirs_out.split_whitespace() {
            // pkg-config --libs-only-L prints -L<dir> per directory; strip -L or the path stays relative to the linker.
            let dir = dir.strip_prefix("-L").unwrap_or(dir);
            if !dir.starts_with('/') {
                return Err(DiscoverError::NotADirectory {
                    path: dir.to_owned(),
                });
            }
            let path = PathBuf::from(dir);
            if !lib_dirs.contains(&path) {
                lib_dirs.push(path);
            }
        }

        let includes_out = pkg_config_output(&["--cflags-only-I", module])?;
        for dir in includes_out.split_whitespace() {
            let dir = dir.strip_prefix("-I").unwrap_or(dir);
            if !dir.starts_with('/') {
                return Err(DiscoverError::NotADirectory {
                    path: dir.to_owned(),
                });
            }
            let path = PathBuf::from(dir);
            if !include_dirs.contains(&path) {
                include_dirs.push(path);
            }
        }
    }

    let version = Version::parse(&pkg_config_output(&["--modversion", version_module])?)?;
    check_version(&version)?;

    let prefix = pkg_config_output(&["--variable=prefix", version_module])
        .map(PathBuf::from)
        .unwrap_or_default();

    if prefix.as_os_str().is_empty() {
        return Err(DiscoverError::EmptyPrefix);
    }
    if !prefix.is_absolute() {
        return Err(DiscoverError::NotAbsolute {
            path: prefix.clone(),
        });
    }

    Ok(EflInstall {
        prefix,
        version,
        lib_dirs,
        libs,
        include_dirs,
    })
}

/// Directories pkg-config may read `.pc` files from under `prefix`. Meson uses lib64, distros use lib, multiarch uses lib/<triplet>; triplets are discovered, not named. lib64 and lib come first so a meson install beats a multiarch dir that would sort first, and triplets are sorted for deterministic order.
pub fn pkgconfig_candidates(prefix: &Path) -> Vec<PathBuf> {
    let mut candidates = Vec::new();

    for dir in [
        prefix.join("lib64").join("pkgconfig"),
        prefix.join("lib").join("pkgconfig"),
    ] {
        if dir.is_dir() {
            candidates.push(dir);
        }
    }

    let mut multiarch = Vec::new();
    if let Ok(entries) = std::fs::read_dir(prefix.join("lib")) {
        for entry in entries.flatten() {
            let dir = entry.path().join("pkgconfig");
            if dir.is_dir() {
                multiarch.push(dir);
            }
        }
    }
    multiarch.sort();
    candidates.extend(multiarch);
    candidates
}

/// Finds the EFL under an explicit prefix. Prefer this when more than one EFL is installed: the prefix is checked directly, so linked and loaded libraries come from the same place.
pub fn discover_in(prefix: &Path) -> Result<EflInstall, DiscoverError> {
    with_pkgconfig_path(prefix, discover)
}

/// Finds the Eina and Eolian modules under `prefix`. Only the manifest tool calls this: it reads Eolian units and must link libeolian, which consumers never do. `prefix` resolves like [`discover_in`]; `None` defers to the environment.
pub fn discover_eolian(prefix: Option<&Path>) -> Result<EflInstall, DiscoverError> {
    match prefix {
        Some(prefix) => with_pkgconfig_path(prefix, || discover_modules(EOLIAN_MODULES, "eolian")),
        None => discover_modules(EOLIAN_MODULES, "eolian"),
    }
}

fn with_pkgconfig_path<T>(
    prefix: &Path,
    search: impl FnOnce() -> Result<T, DiscoverError>,
) -> Result<T, DiscoverError> {
    let candidates = pkgconfig_candidates(prefix);
    if candidates.is_empty() {
        return Err(DiscoverError::NoPkgConfigDirectory {
            prefix: prefix.to_path_buf(),
        });
    }

    let path =
        std::env::join_paths(candidates).map_err(|_| DiscoverError::NoPkgConfigDirectory {
            prefix: prefix.to_path_buf(),
        })?;

    let old = std::env::var_os("PKG_CONFIG_PATH");
    // SAFETY: set_var is unsafe in multithreaded programs, and build scripts may be. --define-variable is not supported by every pkg-config; build scripts are single-threaded in practice and the previous value is restored immediately.
    unsafe { std::env::set_var("PKG_CONFIG_PATH", &path) };
    let result = search();
    match old {
        Some(value) => unsafe { std::env::set_var("PKG_CONFIG_PATH", value) },
        None => unsafe { std::env::remove_var("PKG_CONFIG_PATH") },
    }
    result
}

fn check_version(version: &Version) -> Result<(), DiscoverError> {
    let dev = std::env::var_os("ENKINDLE_EFL_DEV").is_some_and(|value| value.to_str() == Some("1"));

    if is_supported(version, dev) {
        Ok(())
    } else {
        Err(DiscoverError::UnsupportedVersion {
            found: version.clone(),
        })
    }
}

fn is_supported(version: &Version, dev: bool) -> bool {
    let (min_major, min_minor) = MINIMUM_VERSION;
    let (max_major, max_minor) = MAXIMUM_VERSION;

    let series = (version.major, version.minor);
    if series >= (min_major, min_minor) && series < (max_major, max_minor) {
        return true;
    }

    dev && (version.major, version.minor, version.patch) == DEVELOPMENT_VERSION
}

fn pkg_config_output(args: &[&str]) -> Result<String, DiscoverError> {
    let output = Command::new("pkg-config")
        .args(args)
        .output()
        .map_err(|_| DiscoverError::PkgConfigMissing)?;

    if !output.status.success() {
        return Err(DiscoverError::PkgConfigFailed {
            module: args.last().copied().unwrap_or_default().to_owned(),
            status: output.status.code(),
            stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
        });
    }

    Ok(String::from_utf8_lossy(&output.stdout).trim().to_owned())
}

impl EflInstall {
    /// Emits the `cargo:` directives that make the EFL linkable. Include directories are deliberately not emitted: the C ABI is declared by hand, so no header is read at build time and no include path can point at a different EFL than the libraries.
    pub fn emit_cargo_directives(&self) {
        for dir in &self.lib_dirs {
            println!("cargo:rustc-link-search=native={}", dir.display());
        }
        for lib in &self.libs {
            println!("cargo:rustc-link-lib=dylib={lib}");
        }
        println!("cargo:rerun-if-changed=build.rs");
        println!("cargo:rustc-env=ENKINDLE_VERSION={}", self.version);
        println!("cargo:rustc-env=ENKINDLE_PREFIX={}", self.prefix.display());
    }

    /// Emits the runtime search path for binaries linking the EFL. A library crate cannot set a binary's runtime path, so call this from the binary's build script. `--disable-new-dtags` makes the path transitive: DT_RUNPATH covers only direct dependencies, and libeo arrives via libelementary.
    pub fn emit_rpath(&self) {
        for dir in &self.lib_dirs {
            println!("cargo:rustc-link-arg=-Wl,--disable-new-dtags");
            println!("cargo:rustc-link-arg=-Wl,-rpath,{}", dir.display());
        }
    }
}

/// The libraries the bindings link against, for callers that need to reason about the load order.
pub fn module_libraries() -> impl Iterator<Item = &'static str> {
    MODULES.iter().copied()
}

/// A convenience for build scripts that only need the library names.
pub fn library_names() -> Vec<String> {
    MODULES
        .iter()
        .filter_map(|m| {
            pkg_config_output(&["--libs-only-l", m]).ok().map(|s| {
                s.split_whitespace()
                    .map(|l| l.to_owned())
                    .collect::<Vec<_>>()
            })
        })
        .flatten()
        .collect()
}

#[cfg(test)]
mod tests {
    use super::{
        discover_eolian, discover_in, is_supported, pkgconfig_candidates, DiscoverError, Version,
        MODULES,
    };
    use std::path::{Path, PathBuf};
    use std::sync::atomic::{AtomicUsize, Ordering};

    static NEXT_TREE: AtomicUsize = AtomicUsize::new(0);

    /// A throwaway directory that is removed when the test ends.
    struct TempTree(PathBuf);

    impl TempTree {
        fn new() -> Self {
            let id = NEXT_TREE.fetch_add(1, Ordering::Relaxed);
            let path =
                std::env::temp_dir().join(format!("enkindle-build-{}-{id}", std::process::id()));
            std::fs::create_dir_all(&path).expect("the temporary tree must be creatable");
            Self(path)
        }

        fn path(&self) -> &Path {
            &self.0
        }

        fn with_pkgconfig_dirs(names: &[&str]) -> Self {
            let tree = Self::new();
            for name in names {
                std::fs::create_dir_all(tree.path().join(name))
                    .expect("the pkgconfig directory must be creatable");
            }
            tree
        }
    }

    impl Drop for TempTree {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn version(major: u32, minor: u32, patch: u32) -> Version {
        Version {
            major,
            minor,
            patch,
        }
    }

    #[test]
    fn finds_every_pkgconfig_layout_in_a_stable_order() {
        let tree = TempTree::with_pkgconfig_dirs(&[
            "lib64/pkgconfig",
            "lib/pkgconfig",
            "lib/other-linux/pkgconfig",
        ]);

        assert_eq!(
            pkgconfig_candidates(tree.path()),
            vec![
                tree.path().join("lib64/pkgconfig"),
                tree.path().join("lib/pkgconfig"),
                tree.path().join("lib/other-linux/pkgconfig"),
            ]
        );
    }

    #[test]
    fn a_prefix_without_a_pkgconfig_directory_has_no_candidates() {
        let tree = TempTree::new();

        assert!(pkgconfig_candidates(tree.path()).is_empty());
    }

    #[test]
    fn discover_in_names_the_prefix_when_no_pkgconfig_directory_exists() {
        let tree = TempTree::new();

        match discover_in(tree.path()) {
            Err(DiscoverError::NoPkgConfigDirectory { prefix }) => {
                assert_eq!(prefix, tree.path());
            }
            other => panic!("expected NoPkgConfigDirectory, got {other:?}"),
        }
    }

    #[test]
    #[ignore = "requires the EFL installed at ENKINDLE_PREFIX and ENKINDLE_EFL_DEV=1"]
    fn discovers_the_efl_under_the_named_prefix() {
        let prefix = std::env::var_os("ENKINDLE_PREFIX")
            .expect("this ignored test needs ENKINDLE_PREFIX to name the EFL installation");
        let prefix = PathBuf::from(prefix);

        assert!(
            !pkgconfig_candidates(&prefix).is_empty(),
            "no pkgconfig directory under {}",
            prefix.display()
        );

        let install =
            discover_in(&prefix).expect("the EFL under ENKINDLE_PREFIX must be discoverable");
        assert!(!install.libs.is_empty(), "pkg-config reported no libraries");
        assert!(install.lib_dirs.iter().all(|dir| dir.is_absolute()));
    }

    #[test]
    fn consumers_do_not_link_the_eolian_parser() {
        assert!(!MODULES.contains(&"eolian"));
    }

    #[test]
    #[ignore = "requires the EFL installed at ENKINDLE_PREFIX and ENKINDLE_EFL_DEV=1"]
    fn discovers_the_include_directories_the_shim_needs() {
        let prefix = std::env::var_os("ENKINDLE_PREFIX")
            .expect("this ignored test needs ENKINDLE_PREFIX to name the EFL installation");
        let prefix = PathBuf::from(prefix);

        let install =
            discover_in(&prefix).expect("the EFL under ENKINDLE_PREFIX must be discoverable");
        assert!(
            !install.include_dirs.is_empty(),
            "pkg-config reported no include directory"
        );
        for dir in &install.include_dirs {
            assert!(
                dir.is_dir(),
                "pkg-config reported '{}', which is not a directory",
                dir.display()
            );
        }
        // --cflags-only-I also reports dependency system dirs; only the EFL's own headers must come from the prefix, or the shim compiles against another EFL's layout.
        for module in ["eo-1", "eina-1"] {
            let expected = prefix.join("include").join(module);
            assert!(
                install.include_dirs.contains(&expected),
                "the include directory '{}' is missing from {:?}",
                expected.display(),
                install.include_dirs
            );
        }
    }

    #[test]
    #[ignore = "requires the EFL installed at ENKINDLE_PREFIX and ENKINDLE_EFL_DEV=1"]
    fn discovers_eolian_under_the_named_prefix() {
        let prefix = std::env::var_os("ENKINDLE_PREFIX")
            .expect("this ignored test needs ENKINDLE_PREFIX to name the EFL installation");
        let prefix = PathBuf::from(prefix);

        let install = discover_eolian(Some(&prefix))
            .expect("Eina and Eolian must be discoverable under ENKINDLE_PREFIX");
        assert!(install.libs.iter().any(|lib| lib == "eolian"));
        assert!(install.libs.iter().any(|lib| lib == "eina"));
        assert!(install.lib_dirs.iter().all(|dir| dir.is_absolute()));
    }

    #[test]
    fn accepts_the_target_series() {
        assert!(is_supported(&version(1, 30, 0), false));
        assert!(is_supported(&version(1, 30, 4), false));
        assert!(is_supported(&version(1, 31, 0), false));
    }

    #[test]
    fn rejects_the_old_series() {
        assert!(!is_supported(&version(1, 28, 1), false));
        assert!(!is_supported(&version(1, 28, 99), false));
    }

    #[test]
    fn accepts_the_development_tree_only_with_the_flag() {
        assert!(!is_supported(&version(1, 28, 99), false));
        assert!(is_supported(&version(1, 28, 99), true));
    }

    #[test]
    fn rejects_the_next_major_series() {
        assert!(!is_supported(&version(2, 0, 0), false));
        assert!(!is_supported(&version(2, 0, 0), true));
    }
}
