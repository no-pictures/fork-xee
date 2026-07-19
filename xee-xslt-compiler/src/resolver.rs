use std::collections::HashMap;
use std::path::PathBuf;

use xee_interpreter::error;

/// Resolves an `xsl:import` or `xsl:include` `href` to stylesheet source.
///
/// The returned key canonically identifies the resolved stylesheet and is used
/// to detect import cycles.
pub trait StylesheetResolver {
    fn resolve(&self, href: &str) -> error::SpannedResult<(String, String)>;
}

/// Reads imported stylesheets from the filesystem, resolving each `href` against
/// an optional base directory.
pub struct FileSystemResolver {
    base_dir: Option<PathBuf>,
}

impl FileSystemResolver {
    pub fn new(base_dir: Option<PathBuf>) -> Self {
        Self { base_dir }
    }
}

impl StylesheetResolver for FileSystemResolver {
    fn resolve(&self, href: &str) -> error::SpannedResult<(String, String)> {
        let path = match &self.base_dir {
            Some(base_dir) => base_dir.join(href),
            None => PathBuf::from(href),
        };
        let canonical = path.canonicalize().unwrap_or_else(|_| path.clone());
        let content = std::fs::read_to_string(&path).map_err(|e| {
            error::Error::Unsupported(format!(
                "Failed to load stylesheet '{}': {}",
                path.display(),
                e
            ))
        })?;
        Ok((content, canonical.to_string_lossy().into_owned()))
    }
}

/// Resolves imported stylesheets from an in-memory map keyed by `href`, so
/// `xsl:import` and `xsl:include` work without a filesystem.
pub struct InMemoryResolver {
    sources: HashMap<String, String>,
}

impl InMemoryResolver {
    pub fn new(sources: HashMap<String, String>) -> Self {
        Self { sources }
    }
}

impl StylesheetResolver for InMemoryResolver {
    fn resolve(&self, href: &str) -> error::SpannedResult<(String, String)> {
        self.sources
            .get(href)
            .map(|source| (source.clone(), href.to_string()))
            .ok_or_else(|| {
                error::Error::Unsupported(format!("Stylesheet not found: '{}'", href)).into()
            })
    }
}
