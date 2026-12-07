use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap, HashSet};

pub const KCSA_PASSING_SCORE: f32 = 75.0;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SourceLink {
    pub name: String,
    pub url: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct YamlDiff {
    pub title: String,
    pub insecure: String,
    pub secure: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Question {
    pub id: u32,
    pub source_id: u32,
    pub question: String,
    pub options: Vec<String>,
    pub correct_answers: Vec<usize>,
    pub explanation: String,
    pub question_type: String,
    pub domain: String,
    pub subdomain: String,
    pub sources: Vec<SourceLink>,
    pub diagram_title: String,
    pub diagram_caption: String,
    pub diagram_mermaid: String,
    pub yaml_diff: Option<YamlDiff>,
    pub key_takeaways: Vec<String>,
    pub atlas_topic_id: String,
}

impl Question {
    pub fn is_multi_select(&self) -> bool {
        self.correct_answers.len() > 1 || self.question_type.contains("multi")
    }

    pub fn is_correct(&self, selected: &[usize]) -> bool {
        if selected.len() != self.correct_answers.len() {
            return false;
        }
        let a: HashSet<usize> = selected.iter().copied().collect();
        let b: HashSet<usize> = self.correct_answers.iter().copied().collect();
        a == b
    }

    /// Formats the rich explanation markdown with YAML diff and key takeaways.
    pub fn rich_deep_dive_markdown(&self) -> String {
        let mut md = String::new();
        md.push_str("### Core Explanation\n\n");
        md.push_str(&self.explanation);
        md.push_str("\n\n");

        if !self.key_takeaways.is_empty() {
            md.push_str("### KCSA Exam Takeaways\n\n");
            for t in &self.key_takeaways {
                md.push_str("- ");
                md.push_str(t);
                md.push('\n');
            }
            md.push('\n');
        }

        if let Some(diff) = &self.yaml_diff {
            md.push_str("### Security Hardening Diff — ");
            md.push_str(&diff.title);
            md.push_str("\n\n```diff\n");
            for line in diff.insecure.lines() {
                md.push_str("- ");
                md.push_str(line);
                md.push('\n');
            }
            for line in diff.secure.lines() {
                md.push_str("+ ");
                md.push_str(line);
                md.push('\n');
            }
            md.push_str("```\n\n");
        }

        if !self.sources.is_empty() {
            md.push_str("### Official References\n\n");
            for s in &self.sources {
                if !s.url.is_empty() {
                    md.push_str(&format!("- [{}]({})\n", s.name, s.url));
                }
            }
        }
        md
    }
}

#[derive(Clone, Debug)]
pub struct DomainInfo {
    pub name: &'static str,
    pub exam_weight_pct: u8,
    pub description: &'static str,
}

pub const KCSA_DOMAINS: &[DomainInfo] = &[
    DomainInfo {
        name: "Overview of Cloud Native Security",
        exam_weight_pct: 14,
        description: "The 4C's, cloud & infra security, container isolation, artifact & image security",
    },
    DomainInfo {
        name: "Kubernetes Cluster Component Security",
        exam_weight_pct: 22,
        description: "API Server, etcd, Kubelet, Controller Manager, Scheduler, KubeProxy, CRI, CNI, Storage",
    },
    DomainInfo {
        name: "Kubernetes Security Fundamentals",
        exam_weight_pct: 22,
        description: "Pod Security Standards & Admission, AuthN/AuthZ (RBAC), Secrets, NetworkPolicy, Audit",
    },
    DomainInfo {
        name: "Kubernetes Threat Model",
        exam_weight_pct: 16,
        description: "Trust boundaries, persistence, DoS, privilege escalation, sensitive data, compromised apps",
    },
    DomainInfo {
        name: "Platform Security",
        exam_weight_pct: 16,
        description: "PKI, connectivity, Service Mesh, observability, supply chain security, cluster config",
    },
    DomainInfo {
        name: "Compliance and Security Frameworks",
        exam_weight_pct: 10,
        description: "CIS Benchmarks, NSA/CISA, NIST, STRIDE, MITRE ATT&CK, SBOM/SLSA, automation tooling",
    },
];

pub fn domain_weight(name: &str) -> u8 {
    KCSA_DOMAINS
        .iter()
        .find(|d| d.name == name)
        .map(|d| d.exam_weight_pct)
        .unwrap_or(15)
}

pub fn load_question_bank() -> Vec<Question> {
    const RAW: &str = include_str!("../../../shared/datasets/kcsa/questions.json");
    serde_json::from_str(RAW).expect("embedded KCSA questions.json must be valid JSON")
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum SessionMode {
    VisualStudy,
    TimedExam,
    WeakSpotDrill,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct QuestionStat {
    pub attempts: u32,
    pub correct: u32,
    pub last_correct: bool,
    pub bookmarked: bool,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct StudyProgress {
    pub stats: HashMap<u32, QuestionStat>,
    pub total_answered: u32,
    pub total_correct: u32,
    pub current_streak: u32,
    pub best_streak: u32,
    pub exams_completed: u32,
}

impl StudyProgress {
    pub fn record_answer(&mut self, question_id: u32, is_correct: bool) {
        let entry = self.stats.entry(question_id).or_default();
        entry.attempts += 1;
        if is_correct {
            entry.correct += 1;
            self.total_correct += 1;
            self.current_streak += 1;
            if self.current_streak > self.best_streak {
                self.best_streak = self.current_streak;
            }
        } else {
            self.current_streak = 0;
        }
        entry.last_correct = is_correct;
        self.total_answered += 1;
    }

    pub fn domain_accuracy(&self, bank: &[Question]) -> BTreeMap<String, (u32, u32)> {
        let mut map: BTreeMap<String, (u32, u32)> = BTreeMap::new();
        for d in KCSA_DOMAINS {
            map.insert(d.name.to_string(), (0, 0));
        }
        for q in bank {
            if let Some(st) = self.stats.get(&q.id) {
                let entry = map.entry(q.domain.clone()).or_insert((0, 0));
                entry.0 += st.correct;
                entry.1 += st.attempts;
            }
        }
        map
    }

    pub fn mastered_count(&self) -> usize {
        self.stats.values().filter(|s| s.last_correct && s.correct > 0).count()
    }

    pub fn overall_accuracy_pct(&self) -> f32 {
        if self.total_answered == 0 {
            0.0
        } else {
            (self.total_correct as f32 / self.total_answered as f32) * 100.0
        }
    }
}
