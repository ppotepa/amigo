use super::*;

#[test]
fn script_can_write_trace_entries() {
    let trace = Arc::new(ScriptTraceService::default());
    let runtime = RhaiScriptRuntime::new_with_services_and_ui_theme_and_particle_presets(
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        Some(trace.clone()),
    );

    runtime
        .execute(
            "trace-test",
            r#"
                    if !world.trace.begin("drive_actor") { throw("trace begin failed"); }
                    world.trace.value("thrust", 1.0);
                    world.trace.value("turn", -1);
                    world.trace.value("armed", true);
                    if !world.trace.end() { throw("trace end failed"); }
                "#,
        )
        .expect("script execution should succeed");

    let entries = trace.entries();
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].label, "drive_actor");
    assert_eq!(
        entries[0].values,
        vec![
            ("thrust".to_owned(), "1".to_owned()),
            ("turn".to_owned(), "-1".to_owned()),
            ("armed".to_owned(), "true".to_owned()),
        ]
    );
}

#[test]
fn exposes_scene_state_and_timers_to_scripts() {
    let state = Arc::new(SceneStateService::default());
    let session = Arc::new(SessionStateService::default());
    let timers = Arc::new(SceneTimerService::default());
    let runtime = RhaiScriptRuntime::new_with_services(
        None,
        None,
        None,
        None,
        Some(state.clone()),
        Some(session.clone()),
        Some(timers.clone()),
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
    );

    runtime
            .execute(
                "state-and-timers-test",
                r#"
                    if !world.state.set_int("score", 10) { throw("set_int failed"); }
                    if world.state.add_int("score", 5) != 15 { throw("add_int failed"); }
                    if world.state.get_int("score") != 15 { throw("get_int failed"); }

                    if !world.state.set_float("speed", 1.5) { throw("set_float failed"); }
                    if world.state.add_float("speed", 0.25) != 1.75 { throw("add_float failed"); }
                    if world.state.get_float("speed") != 1.75 { throw("get_float failed"); }

                    if !world.state.set_bool("armed", false) { throw("set_bool failed"); }
                    if !world.state.add_bool("armed", true) { throw("add_bool failed"); }
                    if !world.state.get_bool("armed") { throw("get_bool failed"); }

                    if !world.state.set_string("label", "wave") { throw("set_string failed"); }
                    if world.state.add_string("label", " 1") != "wave 1" { throw("add_string failed"); }
                    if world.state.get_string("label") != "wave 1" { throw("get_string failed"); }

                    if !world.session.set_bool("demo.low_mode", true) { throw("session set_bool failed"); }
                    if !world.session.get_bool("demo.low_mode") { throw("session get_bool failed"); }
                    if !world.session.set_int("demo.highscore.1", 10000) { throw("session set_int failed"); }
                    if world.session.add_int("demo.highscore.1", 250) != 10250 { throw("session add_int failed"); }

                    if !world.timers.start("cooldown", 0.5) { throw("timer start failed"); }
                    if !world.timers.active("cooldown") { throw("timer should be active"); }
                    if world.timers.ready("cooldown") { throw("timer should not be ready"); }

                    fn update(dt) {
                        if world.time.frame() == 1 && !world.timers.ready("cooldown") {
                            throw("timer should be ready after runtime tick");
                        }
                    }
                "#,
        )
        .expect("script execution should succeed");

    let frame_clock = RhaiFrameClock::new(runtime.time_state.clone(), timers.clone());
    frame_clock.tick(0.5);
    runtime
        .call_update("state-and-timers-test", 0.5)
        .expect("update should tick timers before script update");

    assert_eq!(state.get_int("score"), Some(15));
    assert_eq!(session.get_bool("demo.low_mode"), Some(true));
    assert_eq!(session.get_int("demo.highscore.1"), Some(10_250));
    assert!(timers.ready("cooldown"));
}

#[test]
fn script_can_switch_ui_theme() {
    let themes = Arc::new(UiThemeService::default());
    themes.register_theme(UiTheme::from_palette(
        "contrast_dark",
        UiThemePalette {
            background: ColorRgba::new(0.0, 0.0, 0.0, 1.0),
            surface: ColorRgba::new(0.1, 0.1, 0.15, 1.0),
            surface_alt: ColorRgba::new(0.15, 0.15, 0.2, 1.0),
            text: ColorRgba::WHITE,
            text_muted: ColorRgba::new(0.6, 0.7, 0.8, 1.0),
            border: ColorRgba::new(0.2, 0.4, 0.6, 1.0),
            accent: ColorRgba::new(0.0, 0.8, 1.0, 1.0),
            accent_text: ColorRgba::new(0.0, 0.05, 0.08, 1.0),
            danger: ColorRgba::new(1.0, 0.1, 0.2, 1.0),
            warning: ColorRgba::new(1.0, 0.7, 0.0, 1.0),
            success: ColorRgba::new(0.2, 1.0, 0.5, 1.0),
        },
    ));
    let runtime = RhaiScriptRuntime::new_with_services_and_ui_theme(
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        Some(themes.clone()),
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
    );

    runtime
        .execute(
            "ui-theme-test",
            r#"
                    if !world.ui.set_theme("contrast_dark") {
                        throw("theme should switch");
                    }
                    if world.ui.theme() != "contrast_dark" {
                        throw("theme should be readable");
                    }
                "#,
        )
        .expect("script execution should succeed");

    assert_eq!(themes.active_theme_id().as_deref(), Some("contrast_dark"));
}

#[test]
fn timers_after_can_be_driven_by_script_tick_and_reset() {
    let timers = Arc::new(SceneTimerService::default());
    let runtime = RhaiScriptRuntime::new_with_services(
        None,
        None,
        None,
        None,
        None,
        None,
        Some(timers.clone()),
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
    );

    runtime
        .execute(
            "timer-after-test",
            r#"
                    if world.timers.after("spawn", 0.25) { throw("after should start pending"); }
                    world.timers.tick(0.25);
                    if !world.timers.after("spawn", 0.25) { throw("after should fire once"); }
                    if world.timers.active("spawn") { throw("after should consume timer"); }
                    if !world.timers.start("reset-me", 1.0) { throw("start reset timer failed"); }
                    world.timers.reset_scene();
                    if world.timers.active("reset-me") { throw("reset should clear scene timers"); }
                "#,
        )
        .expect("script execution should succeed");

    assert!(!timers.active("spawn"));
    assert!(!timers.active("reset-me"));
}
