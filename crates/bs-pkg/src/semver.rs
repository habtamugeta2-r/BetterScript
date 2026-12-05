//! Dependency-free SemVer 2.0.0 parser and requirement matcher.

use std::cmp::Ordering;
use std::fmt;

use bs_diagnostics::{BsError, BsResult};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SemVer {
    pub major: u64,
    pub minor: u64,
    pub patch: u64,
    pub pre: Option<String>,
    pub build: Option<String>,
}

impl SemVer {
    pub fn new(major: u64, minor: u64, patch: u64) -> Self {
        Self {
            major,
            minor,
            patch,
            pre: None,
            build: None,
        }
    }

    pub fn parse(input: &str) -> BsResult<Self> {
        let s = input.trim().strip_prefix('v').unwrap_or(input.trim());
        let (core_pre, build) = match s.split_once('+') {
            Some((a, b)) => (a, Some(b.to_string())),
            None => (s, None),
        };
        let (core, pre) = match core_pre.split_once('-') {
            Some((a, b)) => (a, Some(b.to_string())),
            None => (core_pre, None),
        };
        let parts: Vec<&str> = core.split('.').collect();
        if parts.len() != 3 {
            return Err(BsError::new(
                "PKG-001",
                format!("invalid semantic version '{input}': expected major.minor.patch"),
            ));
        }
        let major = parts[0]
            .parse::<u64>()
            .map_err(|_| BsError::new("PKG-001", format!("invalid major version in '{input}'")))?;
        let minor = parts[1]
            .parse::<u64>()
            .map_err(|_| BsError::new("PKG-001", format!("invalid minor version in '{input}'")))?;
        let patch = parts[2]
            .parse::<u64>()
            .map_err(|_| BsError::new("PKG-001", format!("invalid patch version in '{input}'")))?;
        Ok(Self {
            major,
            minor,
            patch,
            pre,
            build,
        })
    }
}

impl fmt::Display for SemVer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}.{}", self.major, self.minor, self.patch)?;
        if let Some(pre) = &self.pre {
            write!(f, "-{pre}")?;
        }
        if let Some(build) = &self.build {
            write!(f, "+{build}")?;
        }
        Ok(())
    }
}

impl Ord for SemVer {
    fn cmp(&self, other: &Self) -> Ordering {
        match self.major.cmp(&other.major) {
            Ordering::Equal => {}
            ord => return ord,
        }
        match self.minor.cmp(&other.minor) {
            Ordering::Equal => {}
            ord => return ord,
        }
        match self.patch.cmp(&other.patch) {
            Ordering::Equal => {}
            ord => return ord,
        }
        match (&self.pre, &other.pre) {
            (None, None) => Ordering::Equal,
            (Some(_), None) => Ordering::Less,
            (None, Some(_)) => Ordering::Greater,
            (Some(a), Some(b)) => a.cmp(b),
        }
    }
}

impl PartialOrd for SemVer {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Comparator {
    Exact(SemVer),
    Gt(SemVer),
    Gte(SemVer),
    Lt(SemVer),
    Lte(SemVer),
    Caret {
        major: u64,
        minor: Option<u64>,
        patch: Option<u64>,
    },
    Tilde {
        major: u64,
        minor: Option<u64>,
        patch: Option<u64>,
    },
    Wildcard {
        major: Option<u64>,
        minor: Option<u64>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VersionReq {
    pub comparators: Vec<Comparator>,
    pub raw: String,
}

impl VersionReq {
    pub fn any() -> Self {
        Self {
            comparators: vec![Comparator::Wildcard {
                major: None,
                minor: None,
            }],
            raw: "*".to_string(),
        }
    }

    pub fn parse(input: &str) -> BsResult<Self> {
        let trimmed = input.trim();
        if trimmed.is_empty() || trimmed == "*" {
            return Ok(Self::any());
        }
        let mut comparators = Vec::new();
        for raw_part in trimmed.split(',') {
            let part = raw_part.trim();
            if part.is_empty() {
                continue;
            }
            comparators.push(parse_comparator(part)?);
        }
        if comparators.is_empty() {
            comparators.push(Comparator::Wildcard {
                major: None,
                minor: None,
            });
        }
        Ok(Self {
            comparators,
            raw: trimmed.to_string(),
        })
    }

    pub fn matches(&self, ver: &SemVer) -> bool {
        self.comparators.iter().all(|c| comparator_matches(c, ver))
    }
}

impl fmt::Display for VersionReq {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.raw)
    }
}

fn parse_partial_tuple(s: &str) -> BsResult<(u64, Option<u64>, Option<u64>)> {
    let core = s.split(['-', '+']).next().unwrap_or(s);
    let parts: Vec<&str> = core.split('.').collect();
    if parts.is_empty() || parts.len() > 3 {
        return Err(BsError::new(
            "PKG-001",
            format!("invalid version requirement '{s}'"),
        ));
    }
    let major = parts[0]
        .parse::<u64>()
        .map_err(|_| BsError::new("PKG-001", format!("invalid major version in '{s}'")))?;
    let minor = if parts.len() >= 2 && parts[1] != "*" {
        Some(
            parts[1]
                .parse::<u64>()
                .map_err(|_| BsError::new("PKG-001", format!("invalid minor version in '{s}'")))?,
        )
    } else {
        None
    };
    let patch = if parts.len() == 3 && parts[2] != "*" {
        Some(
            parts[2]
                .parse::<u64>()
                .map_err(|_| BsError::new("PKG-001", format!("invalid patch version in '{s}'")))?,
        )
    } else {
        None
    };
    Ok((major, minor, patch))
}

fn parse_comparator(part: &str) -> BsResult<Comparator> {
    if part == "*" {
        return Ok(Comparator::Wildcard {
            major: None,
            minor: None,
        });
    }
    if let Some(rest) = part.strip_prefix(">=") {
        return Ok(Comparator::Gte(parse_full_or_pad(rest.trim())?));
    }
    if let Some(rest) = part.strip_prefix("<=") {
        return Ok(Comparator::Lte(parse_full_or_pad(rest.trim())?));
    }
    if let Some(rest) = part.strip_prefix('>') {
        return Ok(Comparator::Gt(parse_full_or_pad(rest.trim())?));
    }
    if let Some(rest) = part.strip_prefix('<') {
        return Ok(Comparator::Lt(parse_full_or_pad(rest.trim())?));
    }
    if let Some(rest) = part.strip_prefix('=') {
        return Ok(Comparator::Exact(parse_full_or_pad(rest.trim())?));
    }
    if let Some(rest) = part.strip_prefix('^') {
        let (major, minor, patch) = parse_partial_tuple(rest.trim())?;
        return Ok(Comparator::Caret {
            major,
            minor,
            patch,
        });
    }
    if let Some(rest) = part.strip_prefix('~') {
        let (major, minor, patch) = parse_partial_tuple(rest.trim())?;
        return Ok(Comparator::Tilde {
            major,
            minor,
            patch,
        });
    }
    if part.contains('*') {
        let segs: Vec<&str> = part.split('.').collect();
        let major = segs.first().and_then(|s| s.parse::<u64>().ok());
        let minor = segs.get(1).and_then(|s| s.parse::<u64>().ok());
        return Ok(Comparator::Wildcard { major, minor });
    }
    // Bare `1.2.3` or `1.2` behaves like `^` in Cargo/npm conventions, or exact when 3 components?
    // Keep bare `1.2.3` matching `^1.2.3` if caret-compatible, or exact? Using caret for bare `x.y.z` matches Cargo convention!
    let (major, minor, patch) = parse_partial_tuple(part)?;
    Ok(Comparator::Caret {
        major,
        minor,
        patch,
    })
}

fn parse_full_or_pad(s: &str) -> BsResult<SemVer> {
    let (maj, min, pat) = parse_partial_tuple(s)?;
    Ok(SemVer::new(maj, min.unwrap_or(0), pat.unwrap_or(0)))
}

fn comparator_matches(c: &Comparator, v: &SemVer) -> bool {
    match c {
        Comparator::Exact(req) => v == req,
        Comparator::Gt(req) => v > req,
        Comparator::Gte(req) => v >= req,
        Comparator::Lt(req) => v < req,
        Comparator::Lte(req) => v <= req,
        Comparator::Wildcard { major, minor } => {
            if let Some(m) = major {
                if v.major != *m {
                    return false;
                }
            }
            if let Some(n) = minor {
                if v.minor != *n {
                    return false;
                }
            }
            true
        }
        Comparator::Tilde {
            major,
            minor,
            patch,
        } => {
            let min = minor.unwrap_or(0);
            let pat = patch.unwrap_or(0);
            let lower = SemVer::new(*major, min, pat);
            let upper = if minor.is_some() {
                SemVer::new(*major, min + 1, 0)
            } else {
                SemVer::new(*major + 1, 0, 0)
            };
            v >= &lower && v < &upper
        }
        Comparator::Caret {
            major,
            minor,
            patch,
        } => {
            let min = minor.unwrap_or(0);
            let pat = patch.unwrap_or(0);
            let lower = SemVer::new(*major, min, pat);
            let upper = if *major > 0 {
                SemVer::new(*major + 1, 0, 0)
            } else if let Some(m) = minor {
                if *m > 0 {
                    SemVer::new(0, *m + 1, 0)
                } else if patch.is_some() {
                    SemVer::new(0, 0, pat + 1)
                } else {
                    SemVer::new(0, 1, 0)
                }
            } else {
                SemVer::new(1, 0, 0)
            };
            v >= &lower && v < &upper
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn semver_ordering_and_reqs() {
        let v100 = SemVer::parse("1.0.0").unwrap();
        let v120 = SemVer::parse("1.2.0").unwrap();
        let v200 = SemVer::parse("2.0.0").unwrap();
        assert!(v100 < v120 && v120 < v200);

        let caret = VersionReq::parse("^1.0.0").unwrap();
        assert!(caret.matches(&v100));
        assert!(caret.matches(&v120));
        assert!(!caret.matches(&v200));

        let range = VersionReq::parse(">=1.0.0, <1.5.0").unwrap();
        assert!(range.matches(&v120));
        assert!(!range.matches(&SemVer::parse("1.5.0").unwrap()));

        let zero_caret = VersionReq::parse("^0.2.1").unwrap();
        assert!(zero_caret.matches(&SemVer::parse("0.2.5").unwrap()));
        assert!(!zero_caret.matches(&SemVer::parse("0.3.0").unwrap()));
    }
}
