#![forbid(unsafe_code)]

mod ai;
mod handoff;
mod art;
mod atlas;
mod memes;
mod model;
mod paper;
mod persistence;
mod state;
mod theme;
mod ui;
#[cfg(not(target_arch = "wasm32"))]
mod updater;

use rune::{App, AppSpec, Titlebar};
use state::{AppState, Screen, VisualTab};

#[cfg_attr(target_arch = "wasm32", wasm_bindgen::prelude::wasm_bindgen(start))]
pub fn start() {
    let spec = AppSpec::<AppState> {
        scenes: &[
            ("learn", |s| {
                s.dark_mode = false;
                s.screen = Screen::Learn;
            }),
            ("learn-night", |s| {
                s.dark_mode = true;
                s.screen = Screen::Learn;
            }),
            ("comics", |s| {
                s.dark_mode = false;
                s.screen = Screen::Comics;
            }),
            ("study", |s| {
                s.dark_mode = false;
                s.setup_demo_study(false, VisualTab::Diagram);
            }),
            ("study-win", |s| {
                s.dark_mode = false;
                s.setup_demo_study(true, VisualTab::DeepDive);
            }),
            ("study-panic", |s| {
                s.dark_mode = false;
                s.setup_demo_study(false, VisualTab::Diagram);
                if let Some(q) = s.current_question().cloned() {
                    let wrong =
                        (q.correct_answers.first().copied().unwrap_or(0) + 1) % q.options.len();
                    s.answers.insert(q.id, vec![wrong]);
                    s.revealed.insert(q.id);
                }
            }),
            ("atlas", |s| {
                s.dark_mode = false;
                s.open_atlas_chapter("api-pipeline");
            }),
            ("results", |s| {
                s.dark_mode = false;
                s.setup_demo_results();
            }),
        ],
        on_key: Some(ui::handle_window_key),
        ..AppSpec::new(
            "Kube-Kats Field Manual",
            (1360.0, 860.0),
            || AppState::new(None),
            ui::root_view,
        )
    };

    let app = App::new(spec).titlebar(Titlebar::new(62.0).traffic_lights(18.0, 23.0));
    let handle = app.handle();
    let timer_handle = handle.clone();

    #[cfg(not(target_arch = "wasm32"))]
    {
        updater::cleanup_old_update_artifacts();
        std::thread::spawn(move || {
            loop {
                std::thread::sleep(std::time::Duration::from_secs(1));
                timer_handle.update(|s: &mut AppState, _tx| {
                    if s.timer_running && s.screen == Screen::Study {
                        if s.time_left_secs > 0 {
                            s.time_left_secs -= 1;
                        } else {
                            s.finalize_exam();
                        }
                    }
                });
            }
        });

        if !updater::startup_check_disabled() {
            let update_handle = handle.clone();
            std::thread::spawn(move || {
                // Wait briefly so the window renders first and app.init has completed.
                std::thread::sleep(std::time::Duration::from_millis(1500));
                if let Ok(Some(release)) = updater::check_for_update() {
                    update_handle.update(move |s: &mut AppState, _tx| {
                        // Don't clobber a manual check or install already in progress.
                        if matches!(
                            s.update_status,
                            updater::UpdateStatus::Idle | updater::UpdateStatus::UpToDate
                        ) {
                            let dismissed = s.dismissed_update_version.as_deref()
                                == Some(release.version.as_str());
                            s.update_status = updater::UpdateStatus::Available {
                                release,
                                dismissed,
                            };
                        }
                    });
                }
            });
        }
    }

    #[cfg(target_arch = "wasm32")]
    {
        use wasm_bindgen::JsCast;
        use wasm_bindgen::closure::Closure;

        if let Some(window) = web_sys::window() {
            let cb = Closure::<dyn FnMut()>::new(move || {
                timer_handle.update(|s: &mut AppState, _tx| {
                    if s.timer_running && s.screen == Screen::Study {
                        if s.time_left_secs > 0 {
                            s.time_left_secs -= 1;
                        } else {
                            s.finalize_exam();
                        }
                    }
                });
            });
            let _ = window.set_interval_with_callback_and_timeout_and_arguments_0(
                cb.as_ref().unchecked_ref(),
                1000,
            );
            cb.forget();
        }
    }

    app.init(move || AppState::new(Some(handle))).run();
}

#[cfg(test)]
mod tests {
    use crate::art::art;
    use crate::atlas::ATLAS_CHAPTERS;
    use crate::memes::{comic_for_atlas, comic_for_question};
    use crate::model::{KCSA_DOMAINS, load_question_bank};
    use crate::theme::WorkbenchTheme;
    use rune_kit::markdown::MarkdownStyle;
    use std::collections::HashSet;

    #[test]
    fn every_question_has_named_references_in_its_deep_dive() {
        for q in load_question_bank() {
            assert!(!q.sources.is_empty(), "question {} has no references", q.id);
            let markdown = q.rich_deep_dive_markdown();
            for source in &q.sources {
                assert!(
                    !source.name.trim().is_empty() && source.url.starts_with("https://"),
                    "question {} has an invalid reference",
                    q.id
                );
                assert!(
                    markdown.contains(&format!("[{}]({})", source.name, source.url)),
                    "question {} reference is missing from its deep dive",
                    q.id
                );
            }
        }
    }

    #[test]
    fn all_questions_comics_and_atlas_diagrams_render_cleanly() {
        let bank = load_question_bank();
        assert_eq!(bank.len(), 367, "expected all 367 KCSA questions");
        let catalog = art();

        let valid_domains: HashSet<&str> = KCSA_DOMAINS.iter().map(|d| d.name).collect();
        let valid_atlas_ids: HashSet<&str> = ATLAS_CHAPTERS.iter().map(|c| c.id).collect();
        let mut seen_ids = HashSet::new();

        for q in &bank {
            assert!(seen_ids.insert(q.id), "duplicate question id {}", q.id);
            assert!(
                valid_domains.contains(q.domain.as_str()),
                "question {} has non-blueprint domain '{}'",
                q.id,
                q.domain
            );
            assert!(
                valid_atlas_ids.contains(q.atlas_topic_id.as_str()),
                "question {} has invalid atlas_topic_id '{}'",
                q.id,
                q.atlas_topic_id
            );
            assert!(
                !q.correct_answers.is_empty()
                    && q.correct_answers.iter().all(|&i| i < q.options.len()),
                "question {} has invalid correct_answers",
                q.id
            );

            let c = comic_for_question(q);
            assert!(
                c.art_key.is_wide_comic(),
                "question {} comic should be a 2-panel strip",
                q.id
            );
            let _ = catalog.get(c.art_key);
        }

        for dark in [false, true] {
            let kit = WorkbenchTheme::new(dark).kit();
            let md_style = MarkdownStyle::from_kit(&kit);

            for q in &bank {
                assert!(
                    !q.diagram_mermaid.trim().is_empty(),
                    "question {} missing diagram",
                    q.id
                );
                assert!(
                    rune_kit::mermaid::try_render(&q.diagram_mermaid, &md_style).is_ok(),
                    "question {} ({}) diagram failed to render",
                    q.id,
                    q.subdomain
                );
            }

            for ch in ATLAS_CHAPTERS {
                let c = comic_for_atlas(ch.id);
                let _ = catalog.get(c.art_key);
                assert!(
                    rune_kit::mermaid::try_render(ch.diagram_mermaid, &md_style).is_ok(),
                    "atlas chapter {} diagram failed to render",
                    ch.id
                );
            }
        }
    }
}
