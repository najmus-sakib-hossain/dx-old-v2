//! PubGrub-based dependency resolver with full backtracking support
//!
//! This module implements a proper PubGrub resolver using the pubgrub crate,
//! providing:
//! - Full backtracking for conflict resolution
//! - Detailed conflict explanation generation
//! - Integration with the existing VersionProvider trait

use std::borrow::Borrow;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::fmt::{self, Display};

use pubgrub::range::Range;
use pubgrub::report::{DefaultStringReporter, Reporter};
use pubgrub::solver::{Dependencies, DependencyProvider};
use pubgrub::version::Version;

use dx_py_core::version::PackedVersion;

use super::{Dependency, ResolvedPackage, Resolution, VersionConstraint, VersionProvider};
use crate::{Error, Result};

/// A semantic version wrapper that implements pubgrub's Version trait
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SemanticVersion {
    pub major: u32,
    pub minor: u32,
    pub patch: u32,
}

impl SemanticVersion {
    pub fn new(major: u32, minor: u32, patch: u32) -> Self {
        Self { major, minor, patch }
    }

    pub fn from_packed(packed: &PackedVersion) -> Self {
        Self {
            major: packed.major,
            minor: packed.minor,
            patch: packed.patch,
        }
    }

    pub fn to_packed(&self) -> PackedVersion {
        PackedVersion::new(self.major, self.minor, self.patch)
    }
}

impl Display for SemanticVersion {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}.{}", self.major, self.minor, self.patch)
    }
}

impl Version for SemanticVersion {
    fn lowest() -> Self {
        Self::new(0, 0, 0)
    }

    fn bump(&self) -> Self {
        // Bump patch version
        Self::new(self.major, self.minor, self.patch + 1)
    }
}

/// Package identifier for the resolver
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Package(pub String);

impl Display for Package {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl Borrow<str> for Package {
    fn borrow(&self) -> &str {
        &self.0
    }
}

/// Convert VersionConstraint to pubgrub Range
fn constraint_to_range(constraint: &VersionConstraint) -> Range<SemanticVersion> {
    match constraint {
        VersionConstraint::Any => Range::full(),
        VersionConstraint::Exact(v) => {
            let sv = SemanticVersion::from_packed(v);
            Range::singleton(sv)
        }
        VersionConstraint::Gte(v) => {
            let sv = SemanticVersion::from_packed(v);
            Range::higher_than(sv)
        }
        VersionConstraint::Lt(v) => {
            let sv = SemanticVersion::from_packed(v);
            Range::strictly_lower_than(sv)
        }
        VersionConstraint::Range { min, max } => {
            let min_sv = SemanticVersion::from_packed(min);
            let max_sv = SemanticVersion::from_packed(max);
            Range::between(min_sv, max_sv)
        }
        VersionConstraint::Compatible(v) => {
            // ~=1.2.3 means >=1.2.3,<1.3.0
            let min_sv = SemanticVersion::from_packed(v);
            let max_sv = SemanticVersion::new(v.major, v.minor + 1, 0);
            Range::between(min_sv, max_sv)
        }
    }
}

/// PubGrub dependency provider implementation
pub struct PubGrubProvider<P: VersionProvider> {
    /// The underlying version provider
    provider: P,
    /// Cache of available versions per package
    version_cache: HashMap<String, Vec<SemanticVersion>>,
    /// Cache of dependencies per (package, version)
    dep_cache: HashMap<(String, SemanticVersion), Vec<(Package, Range<SemanticVersion>)>>,
}

impl<P: VersionProvider> PubGrubProvider<P> {
    pub fn new(provider: P) -> Self {
        Self {
            provider,
            version_cache: HashMap::new(),
            dep_cache: HashMap::new(),
        }
    }

    /// Get available versions for a package (cached)
    fn get_versions(&mut self, package: &str) -> Result<Vec<SemanticVersion>> {
        if let Some(cached) = self.version_cache.get(package) {
            return Ok(cached.clone());
        }

        let versions = self.provider.get_versions(package)?;
        let semantic_versions: Vec<SemanticVersion> = versions
            .into_iter()
            .map(|(pv, _)| SemanticVersion::from_packed(&pv))
            .collect();

        self.version_cache
            .insert(package.to_string(), semantic_versions.clone());
        Ok(semantic_versions)
    }

    /// Get dependencies for a package version (cached)
    fn get_deps(
        &mut self,
        package: &str,
        version: &SemanticVersion,
    ) -> Result<Vec<(Package, Range<SemanticVersion>)>> {
        let key = (package.to_string(), *version);
        if let Some(cached) = self.dep_cache.get(&key) {
            return Ok(cached.clone());
        }

        let packed = version.to_packed();
        let deps = self.provider.get_dependencies(package, &packed)?;

        let converted: Vec<(Package, Range<SemanticVersion>)> = deps
            .into_iter()
            .map(|d| (Package(d.name), constraint_to_range(&d.constraint)))
            .collect();

        self.dep_cache.insert(key, converted.clone());
        Ok(converted)
    }
}

impl<P: VersionProvider> DependencyProvider<Package, SemanticVersion> for PubGrubProvider<P> {
    fn choose_package_version<T: Borrow<Package>, U: Borrow<Range<SemanticVersion>>>(
        &self,
        potential_packages: impl Iterator<Item = (T, U)>,
    ) -> Result<(T, Option<SemanticVersion>), Box<dyn std::error::Error + Send + Sync>> {
        // Choose the package with the fewest available versions (fail-first heuristic)
        let mut best: Option<(T, Option<SemanticVersion>, usize)> = None;

        for (package, range) in potential_packages {
            let pkg_name = package.borrow();
            
            // Get versions from cache (we can't mutate self here, so use cached data)
            let versions = self.version_cache.get(&pkg_name.0).cloned().unwrap_or_default();
            
            // Filter versions that satisfy the range
            let matching: Vec<_> = versions
                .iter()
                .filter(|v| range.borrow().contains(v))
                .cloned()
                .collect();

            let count = matching.len();
            let chosen = matching.into_iter().max(); // Pick highest version

            match &best {
                None => best = Some((package, chosen, count)),
                Some((_, _, best_count)) if count < *best_count => {
                    best = Some((package, chosen, count));
                }
                _ => {}
            }
        }

        match best {
            Some((package, version, _)) => Ok((package, version)),
            None => Err("No packages to choose from".into()),
        }
    }

    fn get_dependencies(
        &self,
        package: &Package,
        version: &SemanticVersion,
    ) -> Result<Dependencies<Package, SemanticVersion>, Box<dyn std::error::Error + Send + Sync>>
    {
        // Get dependencies from cache
        let key = (package.0.clone(), *version);
        if let Some(deps) = self.dep_cache.get(&key) {
            let dep_map: BTreeMap<Package, Range<SemanticVersion>> =
                deps.iter().cloned().collect();
            return Ok(Dependencies::Known(dep_map));
        }

        // If not cached, return empty (should have been pre-populated)
        Ok(Dependencies::Known(BTreeMap::new()))
    }
}

/// Conflict explanation with detailed information
#[derive(Debug, Clone)]
pub struct ConflictExplanation {
    /// Human-readable explanation
    pub message: String,
    /// Packages involved in the conflict
    pub packages: Vec<String>,
    /// Suggested resolutions
    pub suggestions: Vec<String>,
}

impl Display for ConflictExplanation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "Dependency conflict detected:")?;
        writeln!(f)?;
        writeln!(f, "{}", self.message)?;
        writeln!(f)?;
        writeln!(f, "Packages involved:")?;
        for pkg in &self.packages {
            writeln!(f, "  - {}", pkg)?;
        }
        if !self.suggestions.is_empty() {
            writeln!(f)?;
            writeln!(f, "Suggestions:")?;
            for suggestion in &self.suggestions {
                writeln!(f, "  • {}", suggestion)?;
            }
        }
        Ok(())
    }
}

/// Full PubGrub resolver with backtracking
pub struct PubGrubResolver<P: VersionProvider> {
    provider: P,
}

impl<P: VersionProvider> PubGrubResolver<P> {
    pub fn new(provider: P) -> Self {
        Self { provider }
    }

    /// Resolve dependencies using PubGrub algorithm
    pub fn resolve(&mut self, deps: &[Dependency]) -> Result<Resolution> {
        let start = std::time::Instant::now();

        // Create the provider wrapper
        let mut pubgrub_provider = PubGrubProvider::new(&self.provider);

        // Pre-populate version cache for all packages we might need
        self.populate_caches(&mut pubgrub_provider, deps)?;

        // Create root package with dependencies
        let root = Package("__root__".to_string());
        let root_version = SemanticVersion::new(0, 0, 0);

        // Add root to version cache
        pubgrub_provider
            .version_cache
            .insert("__root__".to_string(), vec![root_version]);

        // Add root dependencies
        let root_deps: Vec<(Package, Range<SemanticVersion>)> = deps
            .iter()
            .map(|d| (Package(d.name.clone()), constraint_to_range(&d.constraint)))
            .collect();
        pubgrub_provider
            .dep_cache
            .insert(("__root__".to_string(), root_version), root_deps);

        // Run PubGrub resolution
        match pubgrub::solver::resolve(&pubgrub_provider, root.clone(), root_version) {
            Ok(solution) => {
                let packages = self.convert_solution(solution)?;
                let elapsed = start.elapsed();
                Ok(Resolution::new(packages, elapsed.as_millis() as u64))
            }
            Err(pubgrub::error::PubGrubError::NoSolution(derivation)) => {
                let explanation = self.explain_conflict(&derivation);
                Err(Error::DependencyConflict(explanation.to_string()))
            }
            Err(e) => Err(Error::Resolution(format!("Resolution failed: {}", e))),
        }
    }
