use egui::{Event, Key, Modifiers, vec2};
use egui_kittest::{Harness, kittest::Queryable};
use serde_json::json;
use soundcraft_ui_egui::{Services, SoundApp, menus};

#[test]
fn typing_in_the_rename_clip_dialog_replaces_the_old_name() {
    let mut app = SoundApp::new(soundcraft_engine::demo::demo_engine(), None, Services::default());
    let clip = app.engine.session().track_by_name("Kick").unwrap().clips()[0].clone();
    app.run("edit.select", json!({"clips": [clip.id.0]})).unwrap();
    menus::invoke_menu(&mut app, "clip.rename", "Clip > Rename...");
    let mut h =
        Harness::builder().with_context_setup(soundcraft_ui_egui::framework::install_headless).with_size(vec2(1600.0, 1000.0)).build_ui_state(
            |ui, app: &mut SoundApp| {
                let ctx = ui.ctx().clone();
                app.logic(&ctx);
                app.ui(ui);
            },
            app,
        );
    for _ in 0..3 {
        h.step();
    }
    h.input_mut().events.push(Event::Text("Intro".into()));
    h.step();
    h.input_mut().events.push(Event::Key { key: Key::Enter, physical_key: None, pressed: true, repeat: false, modifiers: Modifiers::NONE });
    h.step();
    let session = h.state().engine.session();
    let renamed = session.tracks.iter().flat_map(|t| t.clips()).find(|c| c.id == clip.id).map(|c| c.name.clone());
    assert_eq!(renamed.as_deref(), Some("Intro"));
}

#[test]
fn rename_clips_renames_the_whole_selection_by_one_rule() {
    let mut app = SoundApp::new(soundcraft_engine::demo::demo_engine(), None, Services::default());
    let clips: Vec<_> = app.engine.session().track_by_name("Kick").unwrap().clips()[..2].iter().map(|c| c.id).collect();
    app.run("edit.select", json!({"clips": clips.iter().map(|c| c.0).collect::<Vec<_>>()})).unwrap();
    menus::invoke_menu(&mut app, "clip.rename_many", "Clip > Rename Clips...");
    assert_eq!(app.dialogs.open_name(), Some("rename_many"));
    let mut h =
        Harness::builder().with_context_setup(soundcraft_ui_egui::framework::install_headless).with_size(vec2(1600.0, 1000.0)).build_ui_state(
            |ui, app: &mut SoundApp| {
                app.logic(&ui.ctx().clone());
                app.ui(ui);
            },
            app,
        );
    h.run_steps(3);
    assert!(h.query_by_label("Renames the 2 selected clips.").is_some());
    // Nothing is filled in yet, so there is nothing to do.
    h.get_by_role_and_label(egui::accesskit::Role::Button, "Rename").click();
    h.run_steps(2);
    assert_eq!(h.state().dialogs.open_name(), Some("rename_many"));
    let field = h.get_by_role_and_label(egui::accesskit::Role::TextInput, "New name");
    field.focus();
    h.run_steps(1);
    h.input_mut().events.push(Event::Text("Boom".into()));
    h.run_steps(2);
    h.get_by_role_and_label(egui::accesskit::Role::Button, "Rename").click();
    h.run_steps(3);
    assert!(h.state().dialogs.open_name().is_none());
    let session = h.state().engine.session();
    let names: Vec<_> = clips.iter().map(|id| session.find_clip(*id).unwrap().1.name.clone()).collect();
    assert_eq!(names, ["Boom 1", "Boom 2"]);
}
