//! Bounce Mix starts in the session's folder and has a Browse button for the file (#186).
use craft_audio::EncodeFormat;
use egui::vec2;
use egui_kittest::{Harness, kittest::Queryable};
use soundcraft_ui_egui::{Services, SoundApp, dialogs::Dialog};
use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::rc::Rc;

#[test]
fn bounce_starts_in_the_session_folder_and_browse_picks_the_file_and_format() {
    let asked = Rc::new(RefCell::new(Vec::new()));
    let log = Rc::clone(&asked);
    let pick_save: Box<dyn Fn(&str, &Path) -> Option<PathBuf>> = Box::new(move |purpose, default| {
        log.borrow_mut().push((purpose.to_string(), default.to_path_buf()));
        Some("/Mixes/Final Mix.FLAC".into())
    });
    let mut engine = soundcraft_engine::demo::demo_engine();
    engine.path = Some("/Songs/Midnight Groove/Midnight Groove.scraft".into());
    let mut app = SoundApp::new(engine, None, Services { pick_save: Some(pick_save), ..Default::default() });
    assert!(app.dialogs.open_for_command(&app.engine, "file.bounce_mix"));
    let mut h =
        Harness::builder().with_context_setup(soundcraft_ui_egui::framework::install_headless).with_size(vec2(1600.0, 1000.0)).build_ui_state(
            |ui, app: &mut SoundApp| {
                app.logic(&ui.ctx().clone());
                app.ui(ui);
            },
            app,
        );
    h.run_steps(3);
    h.get_by_label("Browse…").click();
    h.run_steps(3);
    let default = PathBuf::from("/Songs/Midnight Groove/Midnight Groove Bounce.wav");
    assert_eq!(*asked.borrow(), vec![("file.bounce_mix".to_string(), default)]);
    match &h.state().dialogs.open {
        Some(Dialog::Bounce { path, format, .. }) => assert_eq!((path.as_str(), *format), ("/Mixes/Final Mix.FLAC", EncodeFormat::Flac)),
        other => panic!("{other:?}"),
    }
}

#[test]
fn bounce_of_a_session_with_a_relative_path_starts_in_the_default_folder() {
    let mut engine = soundcraft_engine::demo::demo_engine();
    engine.path = Some("Midnight Groove.scraft".into());
    let name = engine.session().name.clone();
    let mut app = SoundApp::new(engine, None, Services::default());
    assert!(app.dialogs.open_for_command(&app.engine, "file.bounce_mix"));
    let mut fresh = SoundApp::new(soundcraft_engine::demo::demo_engine(), None, Services::default());
    assert!(fresh.dialogs.open_for_command(&fresh.engine, "file.bounce_mix"));
    match (&app.dialogs.open, &fresh.dialogs.open) {
        (Some(Dialog::Bounce { path, .. }), Some(Dialog::Bounce { path: unsaved, .. })) => {
            assert_ne!(path.as_str(), format!("/{name} Bounce.wav"));
            assert_eq!(path, unsaved, "the same folder as a session never saved");
        }
        other => panic!("{other:?}"),
    }
}

/// A picked name that already says the format is written as picked: `Mix.aifc` is not turned
/// into `Mix.aif`, a file the save dialog never asked about.
#[test]
fn bounce_keeps_an_extension_that_names_the_format() {
    use soundcraft_ui_egui::dialogs::bounce_path;
    for (path, format, written) in [
        ("/Mixes/Mix.aifc", EncodeFormat::Aiff, "/Mixes/Mix.aifc"),
        ("/Mixes/Mix.AIFF", EncodeFormat::Aiff, "/Mixes/Mix.AIFF"),
        ("/Mixes/Mix.bwf", EncodeFormat::Wav, "/Mixes/Mix.bwf"),
        ("/Mixes/Mix.aifc", EncodeFormat::Flac, "/Mixes/Mix.flac"),
        ("/Mixes/Mix.wav", EncodeFormat::Aiff, "/Mixes/Mix.aif"),
        ("/Mixes/Mix", EncodeFormat::Wav, "/Mixes/Mix.wav"),
    ] {
        assert_eq!(bounce_path(path, format), PathBuf::from(written), "{path} as {format:?}");
    }
}

/// Only formats this build can write are offered, and MP3 asks for a bit rate where WAV asks for a depth.
#[test]
fn mp3_asks_for_a_bit_rate_and_writes_an_mp3() {
    let dir = std::env::temp_dir().join(format!("sc-bounce-mp3-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let mut app = SoundApp::new(soundcraft_engine::demo::demo_engine(), None, Services::default());
    app.run("edit.select", serde_json::json!({"start": 0, "end": 48_000})).unwrap();
    assert!(app.dialogs.open_for_command(&app.engine, "file.bounce_mix"));
    let mut h =
        Harness::builder().with_context_setup(soundcraft_ui_egui::framework::install_headless).with_size(vec2(1600.0, 1000.0)).build_ui_state(
            |ui, app: &mut SoundApp| {
                app.logic(&ui.ctx().clone());
                app.ui(ui);
            },
            app,
        );
    h.run_steps(3);
    assert!(h.query_by_label("Bit Depth").is_some() && h.query_by_label("Bit Rate").is_none());
    h.get_by_label("Format").click();
    h.run_steps(2);
    assert!(h.query_by_label("M4A (AAC)").is_some() && h.query_by_label("M4A (Apple Lossless)").is_some());
    assert!(h.query_by_label("Ogg Vorbis").is_none() && h.query_by_label("Opus").is_none(), "not built, so not offered");
    h.get_by_label("MP3").click();
    h.run_steps(3);
    assert!(h.query_by_label("Bit Depth").is_none() && h.query_by_label("Bit Rate").is_some());
    if let Some(Dialog::Bounce { path, .. }) = &mut h.state_mut().dialogs.open {
        *path = dir.join("Mix.wav").to_string_lossy().into_owned();
    }
    h.run_steps(2);
    h.get_by_label("Bounce").click();
    let written = dir.join("Mix.mp3");
    for _ in 0..400 {
        h.run_steps(1);
        if written.exists() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(25));
    }
    let (info, _) = craft_audio::decode(&std::fs::read(&written).unwrap(), None).unwrap();
    assert_eq!(info.codec, craft_audio::CodecId::Mp3);
    std::fs::remove_dir_all(&dir).unwrap();
}
