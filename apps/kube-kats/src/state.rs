#[cfg(not(target_arch = "wasm32"))]
use crate::ai::ChatRole;
#[cfg(not(target_arch = "wasm32"))]
use crate::ai::AiProvider;
use crate::ai::{AiConfig, ChatMessage, HandoffApp};
use crate::atlas::ATLAS_CHAPTERS;
use crate::model::{
    KCSA_DOMAINS, Question, SessionMode, StudyProgress, domain_weight, load_question_bank,
};
use crate::persistence::{SavedAppData, load_saved_data, save_app_data};
#[cfg(not(target_arch = "wasm32"))]
use crate::updater::{InstallKind, UpdateStatus};
use rune::{AppHandle, TextEdit};
use std::collections::{HashMap, HashSet};

fn shuffle_slice<T>(slice: &mut [T]) {
    #[cfg(not(target_arch = "wasm32"))]
    {
        use rand::seq::SliceRandom;
        let mut rng = rand::rng();
        slice.shuffle(&mut rng);
    }
    #[cfg(target_arch = "wasm32")]
    {
        for i in (1..slice.len()).rev() {
            let j = (js_sys::Math::random() * (i + 1) as f64) as usize;
            slice.swap(i, j.min(i));
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Screen {
    Learn,
    Practice,
    Study,
    ReviewFlagged,
    Results,
    Atlas,
    Comics,
    AiSettings,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VisualTab {
    Diagram,
    DeepDive,
    AiTutor,
}

pub struct AppState {
    pub bank: Vec<Question>,
    pub screen: Screen,
    pub dark_mode: bool,

    // Practice config
    pub selected_domains: HashSet<String>,
    pub study_count: usize,

    // Active session
    pub mode: SessionMode,
    pub session_title: String,
    pub session_questions: Vec<Question>,
    pub current_idx: usize,
    pub answers: HashMap<u32, Vec<usize>>,
    pub revealed: HashSet<u32>,
    pub flagged: HashSet<u32>,
    pub time_left_secs: u32,
    pub timer_running: bool,

    // Visual right pane & modals
    pub visual_tab: VisualTab,
    pub zoomed_mermaid: Option<(String, String)>,
    pub zoomed_comic: Option<(String, String, crate::memes::ArtKey)>, // (title, punchline, art)

    // Architecture Atlas
    pub atlas_chapter_id: String,

    // Persistence & progress
    pub progress: StudyProgress,

    // AI Tutor
    pub ai_config: AiConfig,
    #[cfg_attr(target_arch = "wasm32", allow(dead_code))]
    pub ai_model_edit: TextEdit,
    #[cfg_attr(target_arch = "wasm32", allow(dead_code))]
    pub ai_key_edit: TextEdit,
    #[cfg_attr(target_arch = "wasm32", allow(dead_code))]
    pub ai_endpoint_edit: TextEdit,
    pub ai_prompt_edit: TextEdit,
    #[cfg_attr(target_arch = "wasm32", allow(dead_code))]
    pub ai_chat: HashMap<u32, Vec<ChatMessage>>,
    #[cfg_attr(target_arch = "wasm32", allow(dead_code))]
    pub ai_loading: bool,
    pub ai_error: Option<String>,
    #[cfg_attr(target_arch = "wasm32", allow(dead_code))]
    pub ai_saved_banner: Option<String>,
    /// Web build: what happened on the last handoff to an outside AI app.
    #[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
    pub ai_handoff_note: Option<String>,

    // Desktop updates
    #[cfg(not(target_arch = "wasm32"))]
    pub update_status: UpdateStatus,
    pub dismissed_update_version: Option<String>,
    #[cfg(not(target_arch = "wasm32"))]
    pub install_kind: InstallKind,

    // Runtime handle for background AI calls, updates & exam timer
    #[cfg_attr(target_arch = "wasm32", allow(dead_code))]
    pub handle: Option<AppHandle<AppState>>,
}

impl AppState {
    pub fn new(handle: Option<AppHandle<AppState>>) -> Self {
        let bank = load_question_bank();
        let mut saved = load_saved_data();
        saved.ai.migrate_legacy_model();
        // The web build no longer calls provider APIs, so drop any API key
        // an earlier version stored in this browser.
        #[cfg(target_arch = "wasm32")]
        saved.ai.api_key.clear();
        let selected_domains: HashSet<String> =
            KCSA_DOMAINS.iter().map(|d| d.name.to_string()).collect();

        let ai_model_edit = TextEdit::new(&saved.ai.model);
        let ai_key_edit = TextEdit::new(&saved.ai.api_key);
        let ai_endpoint_edit = TextEdit::new(&saved.ai.custom_endpoint);

        Self {
            bank,
            screen: Screen::Learn,
            // Crisp warm paper Light mode default (Duolingo / Brilliant learning feel)
            dark_mode: saved.dark_mode.unwrap_or(false),
            selected_domains,
            study_count: 10,
            mode: SessionMode::VisualStudy,
            session_title: String::new(),
            session_questions: Vec::new(),
            current_idx: 0,
            answers: HashMap::new(),
            revealed: HashSet::new(),
            flagged: HashSet::new(),
            time_left_secs: 90 * 60,
            timer_running: false,
            visual_tab: VisualTab::Diagram,
            zoomed_mermaid: None,
            zoomed_comic: None,
            atlas_chapter_id: ATLAS_CHAPTERS[1].id.to_string(),
            progress: saved.progress,
            ai_config: saved.ai,
            ai_model_edit,
            ai_key_edit,
            ai_endpoint_edit,
            ai_prompt_edit: TextEdit::new(""),
            ai_chat: HashMap::new(),
            ai_loading: false,
            ai_error: None,
            ai_handoff_note: None,
            ai_saved_banner: None,
            #[cfg(not(target_arch = "wasm32"))]
            update_status: UpdateStatus::Idle,
            dismissed_update_version: saved.dismissed_update_version,
            #[cfg(not(target_arch = "wasm32"))]
            install_kind: crate::updater::detect_install_kind(),
            handle,
        }
    }

    pub fn persist(&self) {
        save_app_data(&SavedAppData {
            progress: self.progress.clone(),
            ai: self.ai_config.clone(),
            dark_mode: Some(self.dark_mode),
            dismissed_update_version: self.dismissed_update_version.clone(),
        });
    }

    pub fn current_question(&self) -> Option<&Question> {
        self.session_questions.get(self.current_idx)
    }

    pub fn toggle_domain(&mut self, domain: &str) {
        if self.selected_domains.contains(domain) {
            if self.selected_domains.len() > 1 {
                self.selected_domains.remove(domain);
            }
        } else {
            self.selected_domains.insert(domain.to_string());
        }
    }

    /// Launch a focused bite-sized lesson on a specific domain + subdomain.
    pub fn start_subdomain_lesson(&mut self, domain: &str, subdomain: &str) {
        let mut pool: Vec<Question> = self
            .bank
            .iter()
            .filter(|q| q.domain == domain && q.subdomain == subdomain)
            .cloned()
            .collect();
        // Prioritize unmastered questions first
        pool.sort_by_key(|q| {
            self.progress
                .stats
                .get(&q.id)
                .map(|s| if s.last_correct { 2 } else { 0 })
                .unwrap_or(1)
        });
        let split = pool.len().min(10);
        shuffle_slice(&mut pool[..split]);
        pool.truncate(10);
        self.begin_session(
            SessionMode::VisualStudy,
            subdomain.to_string(),
            pool,
            0,
        );
    }

    pub fn start_visual_study(&mut self, domain_override: Option<&str>) {
        let mut pool: Vec<Question> = self
            .bank
            .iter()
            .filter(|q| match domain_override {
                Some(d) => q.domain == d,
                None => self.selected_domains.contains(&q.domain),
            })
            .cloned()
            .collect();
        if pool.is_empty() {
            pool = self.bank.clone();
        }
        shuffle_slice(&mut pool);
        let count = self.study_count.min(pool.len()).max(1);
        pool.truncate(count);
        let title = domain_override
            .unwrap_or("Custom Practice")
            .to_string();
        self.begin_session(SessionMode::VisualStudy, title, pool, 0);
    }

    pub fn start_realistic_exam(&mut self) {
        let target_total = 60usize;
        let mut selected = Vec::with_capacity(target_total);

        for dom in KCSA_DOMAINS {
            let quota = ((target_total as f32) * (domain_weight(dom.name) as f32 / 100.0)).round()
                as usize;
            let mut pool: Vec<Question> = self
                .bank
                .iter()
                .filter(|q| q.domain == dom.name)
                .cloned()
                .collect();
            shuffle_slice(&mut pool);
            selected.extend(pool.into_iter().take(quota));
        }

        if selected.len() < target_total {
            let chosen_ids: HashSet<u32> = selected.iter().map(|q| q.id).collect();
            let mut rest: Vec<Question> = self
                .bank
                .iter()
                .filter(|q| !chosen_ids.contains(&q.id))
                .cloned()
                .collect();
            shuffle_slice(&mut rest);
            selected.extend(rest.into_iter().take(target_total - selected.len()));
        }
        shuffle_slice(&mut selected);
        selected.truncate(target_total);

        self.begin_session(
            SessionMode::TimedExam,
            "KCSA Timed Mock Exam".to_string(),
            selected,
            90 * 60,
        );
    }

    pub fn start_weak_spot_drill(&mut self) {
        let mut missed: Vec<Question> = self
            .bank
            .iter()
            .filter(|q| {
                self.progress
                    .stats
                    .get(&q.id)
                    .is_some_and(|s| s.attempts > 0 && !s.last_correct)
            })
            .cloned()
            .collect();

        if missed.is_empty() {
            missed = self
                .bank
                .iter()
                .filter(|q| !self.progress.stats.contains_key(&q.id))
                .cloned()
                .collect();
        }
        if missed.is_empty() {
            missed = self.bank.clone();
        }
        shuffle_slice(&mut missed);
        missed.truncate(12);
        self.begin_session(
            SessionMode::WeakSpotDrill,
            "Mistake & Weak-Spot Drill".to_string(),
            missed,
            0,
        );
    }

    pub fn drill_missed_from_results(&mut self) {
        let missed: Vec<Question> = self
            .session_questions
            .iter()
            .filter(|q| {
                let ans = self.answers.get(&q.id).map(|v| v.as_slice()).unwrap_or(&[]);
                !q.is_correct(ans)
            })
            .cloned()
            .collect();
        if !missed.is_empty() {
            self.begin_session(
                SessionMode::WeakSpotDrill,
                "Review Missed Questions".to_string(),
                missed,
                0,
            );
        }
    }

    fn begin_session(
        &mut self,
        mode: SessionMode,
        title: String,
        questions: Vec<Question>,
        timer_secs: u32,
    ) {
        self.mode = mode;
        self.session_title = title;
        self.session_questions = questions;
        self.current_idx = 0;
        self.answers.clear();
        self.revealed.clear();
        self.flagged.clear();
        self.time_left_secs = timer_secs;
        self.timer_running = mode == SessionMode::TimedExam && timer_secs > 0;
        self.visual_tab = VisualTab::Diagram;
        self.ai_error = None;
        self.screen = Screen::Study;
    }

    /// Select an option (Duolingo flow: selecting highlights the card; pressing Check confirms it!).
    pub fn select_option(&mut self, opt_idx: usize) {
        let Some(q) = self.current_question().cloned() else {
            return;
        };
        if opt_idx >= q.options.len() {
            return;
        }
        if self.mode != SessionMode::TimedExam && self.revealed.contains(&q.id) {
            return;
        }
        let entry = self.answers.entry(q.id).or_default();
        if q.is_multi_select() {
            if let Some(pos) = entry.iter().position(|&x| x == opt_idx) {
                entry.remove(pos);
            } else {
                entry.push(opt_idx);
                entry.sort_unstable();
            }
        } else {
            entry.clear();
            entry.push(opt_idx);
        }
    }

    pub fn reveal_current(&mut self) {
        let Some(q) = self.current_question().cloned() else {
            return;
        };
        if self.revealed.contains(&q.id) {
            return;
        }
        let selected = self.answers.get(&q.id).cloned().unwrap_or_default();
        if selected.is_empty() {
            return;
        }
        let ok = q.is_correct(&selected);
        self.revealed.insert(q.id);
        self.progress.record_answer(q.id, ok);
        self.persist();
    }

    pub fn toggle_flag_current(&mut self) {
        if let Some(q) = self.current_question() {
            let id = q.id;
            if self.flagged.contains(&id) {
                self.flagged.remove(&id);
            } else {
                self.flagged.insert(id);
            }
        }
    }

    pub fn next_question(&mut self) {
        if self.current_idx + 1 < self.session_questions.len() {
            self.current_idx += 1;
            self.ai_error = None;
        } else {
            self.finish_or_review();
        }
    }

    pub fn prev_question(&mut self) {
        if self.current_idx > 0 {
            self.current_idx -= 1;
            self.ai_error = None;
        }
    }

    pub fn finish_or_review(&mut self) {
        if self.mode == SessionMode::TimedExam
            && !self.flagged.is_empty()
            && self.screen == Screen::Study
        {
            self.screen = Screen::ReviewFlagged;
        } else {
            self.finalize_exam();
        }
    }

    pub fn finalize_exam(&mut self) {
        self.timer_running = false;
        if self.mode == SessionMode::TimedExam {
            for q in &self.session_questions {
                if !self.revealed.contains(&q.id) {
                    let sel = self.answers.get(&q.id).map(|v| v.as_slice()).unwrap_or(&[]);
                    self.progress.record_answer(q.id, q.is_correct(sel));
                    self.revealed.insert(q.id);
                }
            }
            self.progress.exams_completed += 1;
            self.persist();
        }
        self.screen = Screen::Results;
    }

    pub fn session_score(&self) -> (usize, usize, f32) {
        let total = self.session_questions.len();
        let correct = self
            .session_questions
            .iter()
            .filter(|q| {
                let ans = self.answers.get(&q.id).map(|v| v.as_slice()).unwrap_or(&[]);
                q.is_correct(ans)
            })
            .count();
        let pct = if total == 0 {
            0.0
        } else {
            (correct as f32 / total as f32) * 100.0
        };
        (correct, total, pct)
    }

    pub fn open_atlas_chapter(&mut self, id: &str) {
        self.atlas_chapter_id = id.to_string();
        self.screen = Screen::Atlas;
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub fn set_ai_provider(&mut self, provider: AiProvider) {
        self.ai_config.provider = provider;
        self.ai_config.model = provider.default_model().to_string();
        self.ai_model_edit = TextEdit::new(&self.ai_config.model);
        self.ai_saved_banner = None;
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub fn set_ai_model(&mut self, model: &str) {
        self.ai_model_edit = TextEdit::new(model);
        self.ai_saved_banner = None;
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub fn save_ai_settings(&mut self) {
        self.ai_config.model = self.ai_model_edit.text.trim().to_string();
        self.ai_config.api_key = self.ai_key_edit.text.trim().to_string();
        self.ai_config.custom_endpoint = self.ai_endpoint_edit.text.trim().to_string();
        self.persist();
        self.ai_saved_banner = Some(format!(
            "Saved {} ({}) locally.",
            self.ai_config.provider.label(),
            if self.ai_config.model.is_empty() {
                self.ai_config.provider.default_model()
            } else {
                &self.ai_config.model
            }
        ));
    }

    #[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
    pub fn set_handoff_app(&mut self, app: HandoffApp) {
        self.ai_config.handoff_app = app;
        self.ai_handoff_note = None;
        self.persist();
    }

    /// Ask about the current question: the desktop build answers with the
    /// built-in tutor, the web build opens the learner's AI app.
    pub fn ask_ai_tutor(&mut self, prompt: String) {
        #[cfg(target_arch = "wasm32")]
        self.hand_off_to_ai_app(prompt);
        #[cfg(not(target_arch = "wasm32"))]
        self.ask_builtin_tutor(prompt);
    }

    #[cfg(target_arch = "wasm32")]
    fn hand_off_to_ai_app(&mut self, prompt: String) {
        let ask = prompt.trim();
        if ask.is_empty() {
            return;
        }
        let Some(q) = self.current_question() else {
            return;
        };
        let selected = self.answers.get(&q.id).cloned().unwrap_or_default();
        let revealed = self.revealed.contains(&q.id);
        let full = crate::handoff::build_handoff_prompt(q, &selected, revealed, ask);

        let app = self.ai_config.handoff_app;
        if !app.prefills() {
            crate::handoff::copy_to_clipboard(&full);
        }
        crate::ai::open_external_url(&app.url(&full));

        self.ai_prompt_edit = TextEdit::new("");
        self.visual_tab = VisualTab::AiTutor;
        self.ai_handoff_note = Some(if app.prefills() {
            format!("Opened {} with your question filled in. Press send there.", app.label())
        } else {
            format!(
                "Copied your question. Paste it into {} to send it.",
                app.label()
            )
        });
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn ask_builtin_tutor(&mut self, prompt: String) {
        let prompt = prompt.trim().to_string();
        if prompt.is_empty() || self.ai_loading {
            return;
        }
        let Some(q) = self.current_question().cloned() else {
            return;
        };
        let q_id = q.id;
        let selected = self.answers.get(&q_id).cloned().unwrap_or_default();

        let entry = self.ai_chat.entry(q_id).or_default();
        entry.push(ChatMessage {
            role: ChatRole::User,
            content: prompt,
        });
        let history = entry.clone();
        self.ai_prompt_edit = TextEdit::new("");
        self.ai_loading = true;
        self.ai_error = None;
        self.visual_tab = VisualTab::AiTutor;

        let cfg = self.ai_config.clone();
        let sys = crate::ai::build_tutor_system_prompt(&q, &selected);
        let Some(handle) = self.handle.clone() else {
            self.ai_loading = false;
            self.ai_error = Some("Background AI worker is unavailable in headless mode.".into());
            return;
        };

        std::thread::spawn(move || {
            let result = crate::ai::send_tutor_request(&cfg, &sys, &history);
            handle.update(move |s: &mut AppState, _tx| {
                s.ai_loading = false;
                match result {
                    Ok(reply) => {
                        s.ai_chat.entry(q_id).or_default().push(ChatMessage {
                            role: ChatRole::Assistant,
                            content: reply,
                        });
                    }
                    Err(err) => {
                        s.ai_error = Some(err);
                    }
                }
            });
        });
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub fn check_for_updates(&mut self, silent: bool) {
        if self.update_status.is_busy() {
            return;
        }
        let Some(handle) = self.handle.clone() else {
            return;
        };
        self.update_status = UpdateStatus::Checking { silent };

        std::thread::spawn(move || {
            let result = crate::updater::check_for_update();
            handle.update(move |s: &mut AppState, _tx| match result {
                Ok(Some(release)) => {
                    let dismissed = silent
                        && s.dismissed_update_version.as_deref() == Some(release.version.as_str());
                    s.update_status = UpdateStatus::Available { release, dismissed };
                }
                Ok(None) => {
                    s.update_status = if silent {
                        UpdateStatus::Idle
                    } else {
                        UpdateStatus::UpToDate
                    };
                }
                Err(message) => {
                    s.update_status = if silent {
                        UpdateStatus::Idle
                    } else {
                        UpdateStatus::Error {
                            message,
                            release: None,
                            dismissed: false,
                        }
                    };
                }
            });
        });
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub fn install_available_update(&mut self) {
        if self.update_status.is_busy() {
            return;
        }
        let release = match &self.update_status {
            UpdateStatus::Available { release, .. } => release.clone(),
            UpdateStatus::Error {
                release: Some(release),
                ..
            } => release.clone(),
            _ => return,
        };
        let Some(handle) = self.handle.clone() else {
            return;
        };

        self.update_status = UpdateStatus::Installing {
            release: release.clone(),
            stage: "Preparing download".to_string(),
        };

        std::thread::spawn(move || {
            let progress_handle = handle.clone();
            let progress_release = release.clone();
            let result = crate::updater::install_update(&release, |stage| {
                let stage_owned = stage.to_string();
                let rel_clone = progress_release.clone();
                progress_handle.update(move |s: &mut AppState, _tx| {
                    s.update_status = UpdateStatus::Installing {
                        release: rel_clone,
                        stage: stage_owned,
                    };
                });
            });

            handle.update(move |s: &mut AppState, _tx| match result {
                Ok(target_path) => {
                    s.update_status = UpdateStatus::Installed {
                        version: release.version.clone(),
                        relaunch_target: Some(target_path.to_string_lossy().into_owned()),
                        dismissed: false,
                    };
                }
                Err(message) => {
                    s.update_status = UpdateStatus::Error {
                        message,
                        release: Some(release),
                        dismissed: false,
                    };
                }
            });
        });
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub fn dismiss_update_banner(&mut self) {
        match &mut self.update_status {
            UpdateStatus::Available { release, dismissed } => {
                *dismissed = true;
                self.dismissed_update_version = Some(release.version.clone());
                self.persist();
            }
            UpdateStatus::Installed { dismissed, .. } => {
                *dismissed = true;
            }
            UpdateStatus::Error { dismissed, .. } => {
                *dismissed = true;
            }
            _ => {}
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub fn open_update_release_page(&mut self) {
        let url = match &self.update_status {
            UpdateStatus::Available { release, .. }
            | UpdateStatus::Installing { release, .. } => release.release_url.clone(),
            UpdateStatus::Error {
                release: Some(release),
                ..
            } => release.release_url.clone(),
            _ => crate::updater::RELEASES_PAGE_URL.to_string(),
        };
        if let Err(err) = crate::updater::open_url_in_browser(&url) {
            let existing_rel = match &self.update_status {
                UpdateStatus::Available { release, .. } => Some(release.clone()),
                UpdateStatus::Error { release, .. } => release.clone(),
                _ => None,
            };
            self.update_status = UpdateStatus::Error {
                message: err,
                release: existing_rel,
                dismissed: false,
            };
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub fn open_update_download_url(&mut self) {
        let url = match &self.update_status {
            UpdateStatus::Available { release, .. }
            | UpdateStatus::Installing { release, .. } => release.manual_download_url.clone(),
            UpdateStatus::Error {
                release: Some(release),
                ..
            } => release.manual_download_url.clone(),
            _ => crate::updater::RELEASES_PAGE_URL.to_string(),
        };
        if let Err(err) = crate::updater::open_url_in_browser(&url) {
            let existing_rel = match &self.update_status {
                UpdateStatus::Available { release, .. } => Some(release.clone()),
                UpdateStatus::Error { release, .. } => release.clone(),
                _ => None,
            };
            self.update_status = UpdateStatus::Error {
                message: err,
                release: existing_rel,
                dismissed: false,
            };
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub fn restart_to_apply_update(&mut self) {
        let target = match &self.update_status {
            UpdateStatus::Installed {
                relaunch_target: Some(path),
                ..
            } => std::path::PathBuf::from(path),
            _ => return,
        };
        self.persist();
        if let Err(err) = crate::updater::relaunch_and_exit(&target) {
            self.update_status = UpdateStatus::Error {
                message: format!("{err} Close and reopen Kube-Kats manually to use the new version."),
                release: None,
                dismissed: false,
            };
        }
    }

    /// Demo helpers for headless visual verification
    pub fn setup_demo_study(&mut self, reveal: bool, tab: VisualTab) {
        let pool: Vec<Question> = self
            .bank
            .iter()
            .filter(|q| q.subdomain == "Pod Security Admissions" || q.subdomain == "API Server")
            .take(10)
            .cloned()
            .collect();
        self.begin_session(
            SessionMode::VisualStudy,
            "Pod Security Admissions".to_string(),
            pool,
            0,
        );
        if let Some(q) = self.current_question().cloned() {
            let ans = q.correct_answers.first().copied().unwrap_or(0);
            self.answers.insert(q.id, vec![ans]);
            if reveal {
                self.revealed.insert(q.id);
            }
        }
        self.visual_tab = tab;
    }

    pub fn setup_demo_results(&mut self) {
        let demo: Vec<Question> = self.bank.iter().step_by(20).take(15).cloned().collect();
        self.begin_session(
            SessionMode::TimedExam,
            "KCSA Timed Mock Exam".to_string(),
            demo,
            0,
        );
        for (i, q) in self.session_questions.clone().iter().enumerate() {
            if i % 4 == 0 {
                let wrong =
                    (q.correct_answers.first().copied().unwrap_or(0) + 1) % q.options.len();
                self.answers.insert(q.id, vec![wrong]);
            } else {
                self.answers.insert(q.id, q.correct_answers.clone());
            }
            self.revealed.insert(q.id);
        }
        self.screen = Screen::Results;
    }
}
