//! Web build: send a question to the learner's own AI app (Claude, ChatGPT,
//! Grok or Gemini) instead of calling provider APIs from the browser. The
//! desktop build uses the built-in tutor in `ai.rs` and only stores the choice.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]

use crate::ai::lettered;
use crate::model::Question;
use serde::{Deserialize, Serialize};

/// AI chat apps the web build sends questions to. Each one opens with the
/// question's context and the learner's ask already in the message box.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum HandoffApp {
    #[default]
    Claude,
    ChatGpt,
    Grok,
    Gemini,
}

impl HandoffApp {
    pub const ALL: &'static [HandoffApp] = &[
        HandoffApp::Claude,
        HandoffApp::ChatGpt,
        HandoffApp::Grok,
        HandoffApp::Gemini,
    ];

    pub fn label(self) -> &'static str {
        match self {
            HandoffApp::Claude => "Claude",
            HandoffApp::ChatGpt => "ChatGPT",
            HandoffApp::Grok => "Grok",
            HandoffApp::Gemini => "Gemini",
        }
    }

    /// Whether the app's link carries the prompt. Gemini ignores prompts in
    /// the URL, so the prompt is copied to the clipboard for pasting instead.
    pub fn prefills(self) -> bool {
        !matches!(self, HandoffApp::Gemini)
    }

    /// Link that opens a new chat. On phones these are universal links, so
    /// they open the installed app when there is one, or the website if not.
    pub fn url(self, prompt: &str) -> String {
        let q = percent_encode(prompt);
        match self {
            HandoffApp::Claude => format!("https://claude.ai/new?q={q}"),
            HandoffApp::ChatGpt => format!("https://chatgpt.com/?q={q}"),
            HandoffApp::Grok => format!("https://grok.com/?q={q}"),
            HandoffApp::Gemini => "https://gemini.google.com/app".to_string(),
        }
    }
}

/// Percent-encode everything except RFC 3986 unreserved characters.
fn percent_encode(s: &str) -> String {
    let mut out = String::with_capacity(s.len() * 3);
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char)
            }
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

/// Longest prompt that still carries the diagram. Links get unwieldy (and
/// Claude truncates `q` near 14k characters), so a long diagram is dropped.
const HANDOFF_DIAGRAM_BUDGET: usize = 6000;

/// The message sent to an outside AI app: the question's context followed by
/// what the learner asked. The correct answer is included only once the
/// learner has revealed it, so a handoff never gives away an open question.
pub fn build_handoff_prompt(
    q: &Question,
    user_selected: &[usize],
    answer_revealed: bool,
    ask: &str,
) -> String {
    let options = (0..q.options.len())
        .filter_map(|i| lettered(q, i))
        .collect::<Vec<_>>()
        .join("\n");
    let selected = if user_selected.is_empty() {
        "none yet".to_string()
    } else {
        user_selected
            .iter()
            .filter_map(|&i| lettered(q, i))
            .collect::<Vec<_>>()
            .join(", ")
    };

    let mut p = format!(
        "I'm studying Kubernetes security (KCSA) and want you to tutor me on this practice question. \
         Be crisp and practical; use short sections, and YAML or kubectl examples when they help.\n\n\
         Topic: {} > {}\n\
         Question: {}\n\
         Options:\n{options}\n\
         My selection: {selected}\n",
        q.domain, q.subdomain, q.question,
    );
    if answer_revealed {
        let correct = q
            .correct_answers
            .iter()
            .filter_map(|&i| lettered(q, i))
            .collect::<Vec<_>>()
            .join(", ");
        p.push_str(&format!(
            "Correct answer(s): {correct}\nReference explanation: {}\n",
            q.explanation
        ));
    } else {
        p.push_str(
            "I haven't checked my answer yet, so don't tell me which option is correct unless I ask.\n",
        );
    }
    let ask_part = format!("\nMy question: {}", ask.trim());
    let diagram = format!("\nArchitecture diagram (Mermaid):\n{}\n", q.diagram_mermaid);
    if p.len() + diagram.len() + ask_part.len() <= HANDOFF_DIAGRAM_BUDGET {
        p.push_str(&diagram);
    }
    p.push_str(&ask_part);
    p
}

/// Copy text to the clipboard (used for apps whose links can't carry a prompt).
#[cfg(target_arch = "wasm32")]
pub fn copy_to_clipboard(text: &str) {
    if let Some(w) = web_sys::window() {
        let _ = w.navigator().clipboard().write_text(text);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::load_question_bank;

    #[test]
    fn percent_encoding_keeps_only_unreserved_characters() {
        assert_eq!(percent_encode("a b&c=d/é?"), "a%20b%26c%3Dd%2F%C3%A9%3F");
        assert_eq!(percent_encode("AZaz09-_.~"), "AZaz09-_.~");
    }

    #[test]
    fn links_carry_the_prompt_except_gemini() {
        assert_eq!(
            HandoffApp::Claude.url("hi there"),
            "https://claude.ai/new?q=hi%20there"
        );
        assert_eq!(HandoffApp::ChatGpt.url("hi"), "https://chatgpt.com/?q=hi");
        assert_eq!(HandoffApp::Grok.url("hi"), "https://grok.com/?q=hi");
        assert!(!HandoffApp::Gemini.url("hi").contains("hi"));
        assert!(!HandoffApp::Gemini.prefills());
    }

    #[test]
    fn prompt_withholds_the_answer_until_revealed() {
        let bank = load_question_bank();
        let q = &bank[0];
        let hidden = build_handoff_prompt(q, &[], false, "why?");
        let shown = build_handoff_prompt(q, &[], true, "why?");
        assert!(!hidden.contains("Correct answer"));
        assert!(!hidden.contains(&q.explanation));
        assert!(shown.contains("Correct answer"));
        assert!(hidden.ends_with("My question: why?"));
    }

    #[test]
    fn every_prompt_fits_in_a_link() {
        for q in load_question_bank() {
            let p = build_handoff_prompt(&q, &[0], true, "Explain this simply.");
            assert!(
                p.len() < 8000,
                "question {} prompt is {} bytes",
                q.id,
                p.len()
            );
        }
    }
}
