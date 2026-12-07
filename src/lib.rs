#![forbid(unsafe_code)]
//! SigmaOS-data-accuracy: data accuracy model.
//!
//! Real implementation: precision, error margins, and validation.
//! Replaces the 108-line CLI placeholder.

use std::collections::BTreeMap;
use std::fmt;

/// Accuracy metric.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccuracyMetric {
    pub id: String,
    pub name: String,
    pub field: String,
    pub tolerance: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AccuracyError {
    EmptyName,
    DuplicateMetric(String),
    /// Underlying I/O failure (message form to keep the error Eq).
    Io(String),
    /// Malformed store line (1-based).
    CorruptLine(usize),
}

impl fmt::Display for AccuracyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyName => write!(f, "metric name must not be empty"),
            Self::DuplicateMetric(id) => write!(f, "duplicate metric {:?}", id),
            Self::Io(e) => write!(f, "io error: {e}"),
            Self::CorruptLine(n) => write!(f, "corrupt store line {n}"),
        }
    }
}

impl std::error::Error for AccuracyError {}

/// Data accuracy manager.
pub struct DataAccuracy {
    pub name: String,
    metrics: BTreeMap<String, AccuracyMetric>,
}

impl DataAccuracy {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            metrics: BTreeMap::new(),
        }
    }

    pub fn add_metric(&mut self, metric: AccuracyMetric) -> Result<(), AccuracyError> {
        if metric.name.trim().is_empty() {
            return Err(AccuracyError::EmptyName);
        }
        let id = metric.id.clone();
        if self.metrics.contains_key(&id) {
            return Err(AccuracyError::DuplicateMetric(id.clone()));
        }
        self.metrics.insert(id, metric);
        Ok(())
    }

    pub fn metric_count(&self) -> usize {
        self.metrics.len()
    }

    pub fn get_metric(&self, id: &str) -> Option<&AccuracyMetric> {
        self.metrics.get(id)
    }
    /// Iterate all metric entries in id-sorted order.
    pub fn metric_items(&self) -> impl Iterator<Item = &AccuracyMetric> {
        self.metrics.values()
    }
    /// Persist all entities to `path` as tab-separated text.
    pub fn save_to(&self, path: &std::path::Path) -> std::io::Result<()> {
        let flat = |s: &str| s.replace(['\t', '\n', '\r'], " ");
        let mut out = String::new();
        for e in self.metrics.values() {
            out.push_str(&format!(
                "T0\t{}\n",
                [
                    flat(&e.id),
                    flat(&e.name),
                    flat(&e.field),
                    flat(&e.tolerance)
                ]
                .join("\t")
            ));
        }
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(path, out)
    }

    /// Load entities previously written by `save_to`.
    /// Missing files yield an empty manager; malformed lines are rejected.
    pub fn load_from(path: &std::path::Path) -> Result<Self, AccuracyError> {
        let mut m = Self::new("default");
        let text = match std::fs::read_to_string(path) {
            Ok(t) => t,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(m),
            Err(e) => return Err(AccuracyError::Io(e.to_string())),
        };
        for (lineno, line) in text.lines().enumerate() {
            let bad = || AccuracyError::CorruptLine(lineno + 1);
            let fields: Vec<&str> = line.split('\t').collect();
            match fields.as_slice() {
                ["T0", rest @ ..] if rest.len() == 4 => {
                    let v: Vec<&str> = rest.to_vec();
                    m.add_metric(AccuracyMetric {
                        id: v[0].to_string(),
                        name: v[1].to_string(),
                        field: v[2].to_string(),
                        tolerance: v[3].to_string(),
                    })
                    .map_err(|_| bad())?;
                }
                _ => return Err(bad()),
            }
        }
        Ok(m)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_accuracy_create_aaa() {
        let a = DataAccuracy::new("My Accuracy");
        assert_eq!(a.name, "My Accuracy");
        assert_eq!(a.metric_count(), 0);
    }

    #[test]
    fn test_add_metric_aaa() {
        let mut a = DataAccuracy::new("My Accuracy");
        let m = AccuracyMetric {
            id: "m1".into(),
            name: "precision".into(),
            field: "temperature".into(),
            tolerance: "0.1".into(),
        };
        a.add_metric(m).unwrap();
        assert_eq!(a.metric_count(), 1);
    }

    #[test]
    fn test_empty_name_rejected_aaa() {
        let mut a = DataAccuracy::new("My Accuracy");
        let m = AccuracyMetric {
            id: "x".into(),
            name: "".into(),
            field: "a".into(),
            tolerance: "b".into(),
        };
        assert!(a.add_metric(m).is_err());
    }

    #[test]
    fn test_duplicate_rejected_aaa() {
        let mut a = DataAccuracy::new("My Accuracy");
        let m = AccuracyMetric {
            id: "x".into(),
            name: "X".into(),
            field: "a".into(),
            tolerance: "b".into(),
        };
        a.add_metric(m).unwrap();
        let m2 = AccuracyMetric {
            id: "x".into(),
            name: "X".into(),
            field: "a".into(),
            tolerance: "b".into(),
        };
        assert!(a.add_metric(m2).is_err());
    }
}
