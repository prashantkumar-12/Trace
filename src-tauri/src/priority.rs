use std::collections::BTreeMap;
use std::path::Path;

use serde::Deserialize;

use crate::types::PriorityResult;

pub const DEFAULT_RULES: &str = include_str!("../priority_rules.json");

#[derive(Deserialize)]
pub struct Factor {
    pub label: String,
    pub points: i64,
}

#[derive(Deserialize)]
pub struct Thresholds {
    pub p1: i64,
    pub p2: i64,
    pub p3: i64,
}

#[derive(Deserialize)]
pub struct Rules {
    pub factors: BTreeMap<String, Factor>,
    pub thresholds: Thresholds,
    pub min_evidence: usize,
}

pub fn load_rules(path: &Path) -> std::io::Result<Rules> {
    let content = std::fs::read_to_string(path)?;
    serde_json::from_str(&content)
        .or_else(|_| serde_json::from_str(DEFAULT_RULES))
        .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))
}

/// Deterministic scoring. Evidence-based only: urgency wording in a ticket
/// carries no weight, only recorded impact signals do.
pub fn assess(rules: &Rules, factors: &[String]) -> PriorityResult {
    let mut score: i64 = 0;
    let mut evidence: Vec<String> = Vec::new();

    for key in factors {
        if let Some(f) = rules.factors.get(key) {
            score += f.points;
            evidence.push(f.label.clone());
        }
    }

    if evidence.len() < rules.min_evidence {
        return PriorityResult {
            level: None,
            label: "Priority unclear".into(),
            score: 0,
            confidence: None,
            evidence: vec!["Insufficient engineering evidence recorded for this ticket".into()],
        };
    }

    let t = &rules.thresholds;
    let (level, label) = if score >= t.p1 {
        ("P1", "P1 - Urgent")
    } else if score >= t.p2 {
        ("P2", "P2 - High")
    } else if score >= t.p3 {
        ("P3", "P3 - Medium")
    } else {
        ("P4", "P4 - Low")
    };

    // Confidence: more independent evidence -> higher; scores sitting close to
    // a band boundary -> lower. Fully deterministic.
    let mut confidence: i64 = 50 + (evidence.len() as i64) * 10;
    let boundary_gap = [t.p1, t.p2, t.p3]
        .iter()
        .map(|b| (score - b).abs())
        .min()
        .unwrap_or(100);
    if boundary_gap < 5 {
        confidence -= 12;
    }
    confidence = confidence.clamp(35, 92);

    PriorityResult {
        level: Some(level.into()),
        label: label.into(),
        score,
        confidence: Some(confidence),
        evidence,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rules() -> Rules {
        serde_json::from_str(DEFAULT_RULES).expect("bundled rules should parse")
    }

    fn keys(list: &[&str]) -> Vec<String> {
        list.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn outage_with_data_loss_is_p1() {
        let r = assess(&rules(), &keys(&["production_outage", "data_loss"]));
        assert_eq!(r.level.as_deref(), Some("P1"));
        assert_eq!(r.score, 80);
    }

    #[test]
    fn failed_pipeline_with_delay_and_no_workaround_is_p2() {
        let r = assess(
            &rules(),
            &keys(&["production_pipeline_failed", "data_delayed", "no_workaround"]),
        );
        assert_eq!(r.level.as_deref(), Some("P2"));
        assert_eq!(r.score, 50);
        assert_eq!(r.evidence.len(), 3);
    }

    #[test]
    fn documentation_only_is_p4() {
        let r = assess(&rules(), &keys(&["documentation_only"]));
        assert_eq!(r.level.as_deref(), Some("P4"));
    }

    #[test]
    fn unknown_signals_are_ignored() {
        // Words like "urgent" are not factors, so they add nothing.
        let r = assess(&rules(), &keys(&["urgent", "asap"]));
        assert_eq!(r.level, None);
        assert_eq!(r.label, "Priority unclear");
    }

    #[test]
    fn confidence_stays_in_range() {
        let all: Vec<String> = rules().factors.keys().cloned().collect();
        let r = assess(&rules(), &all);
        let c = r.confidence.unwrap();
        assert!((35..=92).contains(&c));
    }
}
