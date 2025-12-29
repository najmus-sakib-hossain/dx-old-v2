//! dx-py-package-manager: High-performance Python package manager
//!
//! This crate provides binary package operations including DPP format handling,
//! dependency resolution, and zero-copy installation.

pub mod build;
pub mod cache;
pub mod converter;
pub mod download;
pub mod formats;
pub mod installer;
pub mod publish;
pub mod registry;
pub mod resolver;

pub use build::{BuildEnvironment, BuildFrontend, DEFAULT_BUILD_BACKEND, DEFAULT_BUILD_REQUIRES};
pub use cache::GlobalCache;
pub use converter::{DppBuilder, WheelFile};
pub use download::{
    compute_sha256, verify_sha256, DownloadManager, DownloadRequest, DownloadResult,
};
pub use dx_py_core::{Error, Result};
pub use formats::{DplBuilder, DplLockFile, DppPackage};
pub use installer::{
    EditableInstall, EditableInstaller, InstallFile, InstallPackage, InstallResult,
    InstallStrategy, InstalledPackage, Installer, RecordEntry, WheelInstaller,
};
pub use publish::{PublishClient, UploadResult, DEFAULT_REPOSITORY_URL, TEST_PYPI_URL};
pub use registry::{
    AsyncPyPiClient, CredentialProvider, DependencySpec, EnvironmentCredentialProvider,
    FileDigests, NetrcCredentialProvider, PackageInfo, PyPiClient, PyPiPackageInfo, RegistryConfig,
    RegistryCredentials, RegistryManager, ReleaseFile, SslConfig,
};
pub use resolver::{
    ConflictExplanation, Dependency, HintCache, InMemoryProvider, PubGrubResolver, PyPiResolver,
    Resolution, ResolutionSnapshot, ResolvedPackage, Resolver, SemanticVersion, VersionConstraint,
    VersionProvider,
};
