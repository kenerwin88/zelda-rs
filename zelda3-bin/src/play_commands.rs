use std::env;
use std::panic::{self, AssertUnwindSafe};
use std::path::Path;
use std::process;

use platform::{
    HostMenuAction, HostMenuInput, HostMenuMode, HostMenuState, NativeFrontendOptions, PacingChoice,
};
use zelda3::ZeldaState;

use crate::audio_trace::replay_checksum_samples;
use crate::developer_room_commands::{
    current_developer_location_from_ram, load_developer_destination,
};
use crate::input_script::InputScript;
use crate::live_input_recording::LiveInputRecording;
use crate::{
    apply_sram_to_game_or_exit, captured_panic_from, developer_destinations,
    install_crash_panic_hook, play_renderer,
    read_file_or_exit, select_run_what, write_play_crash_report, TRACE_FILTERED_JOYPAD_H,
    TRACE_FILTERED_JOYPAD_L, TRACE_JOYPAD1H_LAST, TRACE_JOYPAD1L_LAST, TRACE_MAIN_MODULE_INDEX,
    TRACE_SELECTFILE_ARR2_1, TRACE_SELECTFILE_VAR10, TRACE_SELECTFILE_VAR11, TRACE_SELECTFILE_VAR3,
    TRACE_SELECTFILE_VAR5, TRACE_SELECTFILE_VAR7, TRACE_SELECTFILE_VAR9, TRACE_SUBMODULE_INDEX,
    TRACE_SUBSUBMODULE_INDEX,
};

#[derive(Debug)]
struct FrontendSmokeOptions {
    frames: u32,
    frame_pacing: bool,
    require_audio: bool,
    input_script: InputScript,
    load_sram: Option<String>,
}

fn parse_frontend_smoke_options(args: &[String]) -> Result<FrontendSmokeOptions, String> {
    let mut frames = 2u32;
    let mut frames_set = false;
    let mut frame_pacing = true;
    let mut require_audio = false;
    let mut input_script = InputScript::default();
    let mut load_sram = None;
    let mut i = 0usize;
    while i < args.len() {
        match args[i].as_str() {
            "--no-frame-pacing" => frame_pacing = false,
            "--require-audio" => require_audio = true,
            "--input-script" => {
                let value = args.get(i + 1).ok_or_else(|| {
                    "usage: zelda3 --frontend-smoke [frames] [--no-frame-pacing] [--input-script path] [--load-sram path]; --input-script requires a path".to_string()
                })?;
                input_script = InputScript::from_path(Path::new(value))
                    .map_err(|err| format!("failed to parse input script {value}: {err}"))?;
                i += 1;
            }
            "--load-sram" => {
                let value = args.get(i + 1).ok_or_else(|| {
                    "usage: zelda3 --frontend-smoke [frames] [--no-frame-pacing] [--input-script path] [--load-sram path]; --load-sram requires a path".to_string()
                })?;
                load_sram = Some(value.clone());
                i += 1;
            }
            value if value.starts_with("--") => {
                return Err(format!(
                    "usage: zelda3 --frontend-smoke [frames] [--no-frame-pacing] [--input-script path] [--load-sram path]; unknown option {value:?}"
                ));
            }
            value if !frames_set => {
                frames = value.parse().map_err(|_| {
                    format!(
                        "usage: zelda3 --frontend-smoke [frames] [--no-frame-pacing] [--input-script path] [--load-sram path]; invalid frames={value:?}"
                    )
                })?;
                frames_set = true;
            }
            value => {
                return Err(format!(
                    "usage: zelda3 --frontend-smoke [frames] [--no-frame-pacing] [--input-script path] [--load-sram path]; unknown option {value:?}"
                ));
            }
        }
        i += 1;
    }
    Ok(FrontendSmokeOptions {
        frames,
        frame_pacing,
        require_audio,
        input_script,
        load_sram,
    })
}

pub(crate) fn run_frontend_smoke(args: &[String]) {
    let options = parse_frontend_smoke_options(args).unwrap_or_else(|message| {
        eprintln!("{message}");
        process::exit(2);
    });
    let mut game = crate::load_romless_play_state();
    if let Some(path) = options.load_sram.as_deref() {
        let sram = read_file_or_exit(Path::new(path), "SRAM");
        apply_sram_to_game_or_exit(&mut game, Path::new(path), &sram);
    }
    let width = 256u32;
    let height = 224u32;
    let mut renderer = match play_renderer::configured_from_env(
        width,
        height,
        NativeFrontendOptions::from_env(3, false).with_frame_pacing(options.frame_pacing),
    ) {
        Ok(frontend) => frontend,
        Err(e) => {
            eprintln!("failed to initialize native frontend: {e}");
            process::exit(1);
        }
    };
    let renderer_name = renderer.name();
    let audio_samples = renderer.audio_samples_per_frame();
    let audio_channels = renderer.audio_channels();
    let mut input_recording = LiveInputRecording::start_from_env(&game, audio_samples, audio_channels).unwrap_or_else(|error| {
        eprintln!("failed to start frontend-smoke input recording: {error}");
        process::exit(1);
    });
    let mut audio = vec![0i16; audio_samples * audio_channels];
    let mut audio_peak = 0i16;
    let mut triggered_voices = 0u64;
    let mut understood_events = 0u64;
    let mut note_events = 0u64;
    let mut sfx_commands = 0u64;
    let mut audio_hash = 0u32;

    let mut completed = 0u32;
    while completed < options.frames && !renderer.quit_requested() {
        let live_input = if options.input_script.is_empty() {
            renderer.poll_input()
        } else {
            options.input_script.input_for_frame(completed)
        };
        if let Some(recording) = input_recording.as_mut() {
            recording
                .record(completed, live_input)
                .unwrap_or_else(|error| {
                    eprintln!(
                        "failed to record frontend-smoke input at frame {completed}: {error}"
                    );
                    process::exit(1);
                });
        }
        game.zelda_run_frame(live_input as i32);
        game.zelda_render_audio(&mut audio, audio_samples as i32, audio_channels as i32);
        let stats = game.zelda_modern_audio_last_stats();
        triggered_voices += u64::from(stats.triggered_voices);
        understood_events += u64::from(stats.understood_events);
        let sequence_stats = game.zelda_modern_audio_sequence_last_stats();
        note_events += u64::from(sequence_stats.note_events);
        sfx_commands += u64::from(sequence_stats.sfx_commands);
        audio_peak = audio_peak.max(
            audio
                .iter()
                .map(|sample| sample.saturating_abs())
                .max()
                .unwrap_or(0),
        );
        audio_hash = audio_hash.rotate_left(5) ^ replay_checksum_samples(&audio);
        renderer.push_audio(&audio);
        game.zelda_discard_unused_audio_frames();
        renderer.present_frame(&mut game);
        completed += 1;
    }
    if !options.frame_pacing {
        renderer.wait_idle();
    }
    if let Some(recording) = input_recording.take() {
        recording.finish().unwrap_or_else(|error| {
            eprintln!("failed to finish frontend-smoke input recording: {error}");
            process::exit(1);
        });
    }

    println!(
        "frontend smoke completed frames={completed} renderer={renderer_name} audio_peak={audio_peak} audio_hash=0x{audio_hash:08x} triggered_voices={triggered_voices} understood_events={understood_events} note_events={note_events} sfx_commands={sfx_commands}"
    );
    if options.require_audio && audio_peak == 0 {
        eprintln!("frontend smoke failed: requested audio verification but output was silent");
        process::exit(1);
    }
}

/// The shipped game: pure modern native Rust from the embedded asset pack.
pub(crate) fn run_play() {
    let game = crate::load_romless_play_state();
    run_play_with_state(game, None);
}

pub(crate) fn run_record_lagless(dir: &Path) {
    let game = crate::load_romless_play_state();
    run_play_with_state(game, Some(dir));
}

fn run_play_with_state(mut game: ZeldaState, record_dir: Option<&Path>) {
    let last_panic = install_crash_panic_hook();
    let capture_crash_snapshot =
        zelda3::debug_env::var("ZELDA3_DEBUG_CRASH_SNAPSHOT").as_deref() == Ok("1");
    let width = 256u32;
    let height = 224u32;
    let mut renderer = match play_renderer::configured_from_env(
        width,
        height,
        NativeFrontendOptions::from_env(3, true),
    ) {
        Ok(frontend) => frontend,
        Err(e) => {
            eprintln!("failed to initialize native frontend: {e}");
            process::exit(1);
        }
    };
    let audio_samples = renderer.audio_samples_per_frame();
    let audio_channels = renderer.audio_channels();
    let mut audio = vec![0i16; audio_samples * audio_channels];
    let mut host_frame = 0u32;
    let mut input_recording = record_dir.map_or_else(
        || LiveInputRecording::start_from_env(&game, audio_samples, audio_channels),
        |dir| LiveInputRecording::start(dir, &game, audio_samples, audio_channels).map(Some),
    ).unwrap_or_else(|error| {
        eprintln!("failed to start live input recording: {error}");
        process::exit(1);
    });
    if input_recording.is_some() {
        eprintln!("recording controller polls (lagless sessions also write input.z3lag)");
    }
    let mut game_started = env::var_os("ZELDA3_SKIP_HOST_MENU").is_some();
    let mut host_menu = HostMenuState::new(
        HostMenuMode::PreGame,
        developer_destinations::developer_destinations(),
    );
    if game_started {
        host_menu.close();
    }
    let trace_live_input = env::var_os("ZELDA3_TRACE_LIVE_INPUT").is_some();
    let mut last_traced_live_input = (
        u16::MAX,
        u8::MAX,
        u8::MAX,
        u8::MAX,
        u8::MAX,
        u8::MAX,
        u8::MAX,
        u8::MAX,
        u8::MAX,
        u8::MAX,
        u8::MAX,
        u8::MAX,
    );

    while !renderer.quit_requested() {
        let live_input = renderer.poll_input_with_menu(host_menu.is_open());
        let mut should_quit = false;
        for input in renderer.drain_host_menu_inputs() {
            if host_menu.is_open() {
                if let Some(action) = host_menu.handle_input(input) {
                    match action {
                        HostMenuAction::Resume => host_menu.close(),
                        HostMenuAction::StartQuest => {
                            game_started = true;
                            host_menu.close();
                        }
                        HostMenuAction::Quit | HostMenuAction::SaveAndQuit => {
                            should_quit = true;
                        }
                        HostMenuAction::SetPresentation(_)
                        | HostMenuAction::SetLighting(_)
                        | HostMenuAction::SetShadows(_)
                        | HostMenuAction::SetViewport(_)
                        | HostMenuAction::SetPacing(_)
                        | HostMenuAction::ResetRuntimeSettings(_) => {
                            let settings = host_menu.runtime_settings();
                            renderer.apply_runtime_settings(settings);
                            game.set_pacing(pacing_config_for_choice(settings.pacing));
                        }
                        HostMenuAction::ShowControls(panel) => {
                            eprintln!("host menu controls panel selected: {panel:?}");
                        }
                        HostMenuAction::WarpToVerifiedDestination(id) => {
                            if input_recording.is_some() {
                                eprintln!(
                                    "cannot use developer warp `{id}` while recording an input route; record the route from normal boot"
                                );
                                process::exit(2);
                            }
                            match load_developer_destination(id) {
                                Ok((next_game, next_frame)) => {
                                    game = next_game;
                                    game.set_pacing(pacing_config_for_choice(
                                        host_menu.runtime_settings().pacing,
                                    ));
                                    host_frame = next_frame;
                                    game_started = true;
                                    host_menu.close();
                                    eprintln!(
                                        "developer destination loaded: {id} frame={next_frame}"
                                    );
                                }
                                Err(e) => {
                                    eprintln!("developer destination failed: {id}: {e}");
                                }
                            }
                        }
                    }
                }
            } else {
                match input {
                    HostMenuInput::Cancel => host_menu.open_ingame(),
                    HostMenuInput::CyclePresentation
                    | HostMenuInput::CycleLighting
                    | HostMenuInput::CycleShadows => {
                        if let Some(
                            HostMenuAction::SetPresentation(_)
                            | HostMenuAction::SetLighting(_)
                            | HostMenuAction::SetShadows(_),
                        ) = host_menu.handle_input(input)
                        {
                            renderer.apply_runtime_settings(host_menu.runtime_settings());
                        }
                    }
                    _ => {}
                }
            }
        }
        if should_quit {
            break;
        }
        if host_menu.is_open() {
            host_menu.set_current_developer_location(current_developer_location_from_ram(
                &game.wram_image(), host_frame,
            ));
            renderer.present_menu_overlay(&host_menu);
            continue;
        }
        if !game_started {
            game_started = true;
        }
        let run_what = select_run_what(&game.wram_image());
        if let Some(recording) = input_recording.as_mut() {
            recording
                .record(host_frame, live_input)
                .unwrap_or_else(|error| {
                    eprintln!("failed to record live input at frame {host_frame}: {error}");
                    process::exit(1);
                });
        }
        let pre_frame_game = capture_crash_snapshot.then(|| game.clone());
        let mut crash_stage = "run_frame";
        let frame_result = panic::catch_unwind(AssertUnwindSafe(|| {
            game.zelda_run_frame(live_input as i32);
            crash_stage = "audio";
            game.zelda_render_audio(&mut audio, audio_samples as i32, audio_channels as i32);
            renderer.push_audio(&audio);
            game.zelda_discard_unused_audio_frames();
            crash_stage = renderer.name();
            renderer.present_frame(&mut game);
        }));
        if let Err(payload) = frame_result {
            let panic_info = captured_panic_from(last_panic.clone(), payload);
            write_play_crash_report(
                &game,
                pre_frame_game.as_ref(),
                host_frame,
                live_input,
                run_what,
                crash_stage,
                Some(&panic_info),
            );
            game.zelda_write_sram();
            process::exit(101);
        }
        let trace_state = (
            live_input,
            game.wram_image()[TRACE_JOYPAD1H_LAST],
            game.wram_image()[TRACE_JOYPAD1L_LAST],
            game.wram_image()[TRACE_FILTERED_JOYPAD_H],
            game.wram_image()[TRACE_FILTERED_JOYPAD_L],
            game.wram_image()[TRACE_SELECTFILE_VAR3],
            game.wram_image()[TRACE_SELECTFILE_VAR5],
            game.wram_image()[TRACE_SELECTFILE_VAR7],
            game.wram_image()[TRACE_SELECTFILE_VAR9],
            game.wram_image()[TRACE_SELECTFILE_VAR10],
            game.wram_image()[TRACE_SELECTFILE_VAR11],
            game.wram_image()[TRACE_SELECTFILE_ARR2_1],
        );
        if trace_live_input && trace_state != last_traced_live_input {
            eprintln!(
                "live-input host_frame={host_frame} input=0x{live_input:04x} joyh=0x{:02x} joyl=0x{:02x} fh=0x{:02x} fl=0x{:02x} main={} sub={} subsub={} sel3={} sel5={} sel7={} sel9={} sel10={} sel11={} arr2_1={}",
                game.wram_image()[TRACE_JOYPAD1H_LAST],
                game.wram_image()[TRACE_JOYPAD1L_LAST],
                game.wram_image()[TRACE_FILTERED_JOYPAD_H],
                game.wram_image()[TRACE_FILTERED_JOYPAD_L],
                game.wram_image()[TRACE_MAIN_MODULE_INDEX],
                game.wram_image()[TRACE_SUBMODULE_INDEX],
                game.wram_image()[TRACE_SUBSUBMODULE_INDEX],
                game.wram_image()[TRACE_SELECTFILE_VAR3],
                game.wram_image()[TRACE_SELECTFILE_VAR5],
                game.wram_image()[TRACE_SELECTFILE_VAR7],
                game.wram_image()[TRACE_SELECTFILE_VAR9],
                game.wram_image()[TRACE_SELECTFILE_VAR10],
                game.wram_image()[TRACE_SELECTFILE_VAR11],
                game.wram_image()[TRACE_SELECTFILE_ARR2_1],
            );
            last_traced_live_input = trace_state;
        }
        host_frame = host_frame.wrapping_add(1);
    }
    let audio_underflow_samples = renderer.audio_underflow_samples();
    if audio_underflow_samples != 0 {
        eprintln!(
            "live audio timeline underflowed by {audio_underflow_samples} interleaved samples"
        );
    }
    let audio_dropped_samples = renderer.audio_dropped_samples();
    if audio_dropped_samples != 0 {
        eprintln!("live audio timeline dropped {audio_dropped_samples} interleaved samples");
    }
    if let Some(recording) = input_recording.take() {
        match recording.finish() {
            Ok(dir) => eprintln!("captured deterministic input session: {}", dir.display()),
            Err(error) => {
                eprintln!("failed to finish live input recording: {error}");
                process::exit(1);
            }
        }
    }
    game.zelda_write_sram();
}

fn pacing_config_for_choice(choice: PacingChoice) -> zelda3::PacingConfig {
    match choice {
        PacingChoice::Authentic => zelda3::PacingConfig::authentic(),
        PacingChoice::Snappy => zelda3::PacingConfig::snappy(),
        PacingChoice::Instant => zelda3::PacingConfig::instant(),
    }
}

#[cfg(test)]
mod host_menu_play_tests {
    use super::*;

    #[test]
    fn frontend_smoke_defaults_to_two_paced_frames() {
        let options = parse_frontend_smoke_options(&[]).unwrap();
        assert_eq!(options.frames, 2);
        assert!(options.frame_pacing);
        assert!(!options.require_audio);
        assert!(options.input_script.is_empty());
        assert!(options.load_sram.is_none());
    }

    #[test]
    fn frontend_smoke_accepts_no_frame_pacing() {
        let args = vec![
            "600".to_string(),
            "--no-frame-pacing".to_string(),
            "--require-audio".to_string(),
        ];
        let options = parse_frontend_smoke_options(&args).unwrap();
        assert_eq!(options.frames, 600);
        assert!(!options.frame_pacing);
        assert!(options.require_audio);
        assert!(options.input_script.is_empty());
        assert!(options.load_sram.is_none());
    }

    #[test]
    fn frontend_smoke_accepts_live_scripted_paths() {
        let args = vec![
            "120".to_string(),
            "--load-sram".to_string(),
            "scripts/inputs/tas-us-full-completion-smv.sram".to_string(),
        ];
        let options = parse_frontend_smoke_options(&args).unwrap();
        assert_eq!(options.frames, 120);
        assert!(options.input_script.is_empty());
        assert_eq!(
            options.load_sram.as_deref(),
            Some("scripts/inputs/tas-us-full-completion-smv.sram")
        );
    }

    #[test]
    fn frontend_smoke_rejects_unknown_options() {
        let args = vec!["--fast".to_string()];
        let error = parse_frontend_smoke_options(&args).unwrap_err();
        assert_eq!(
            error,
            "usage: zelda3 --frontend-smoke [frames] [--no-frame-pacing] [--input-script path] [--load-sram path]; unknown option \"--fast\""
        );
    }
}
