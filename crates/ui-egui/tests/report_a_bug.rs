//! Help ▸ Report a Bug. A test binary of its own: the page is one switch for the whole process.

use craft_publik::report;
use lightcraft_engine::Session;
use lightcraft_engine::activity::Cancel;
use lightcraft_ui_egui::headless::Headless;
use lightcraft_ui_egui::menubar::{MenuNode, NativeCommand, menu_bar, run_native_command};
use lightcraft_ui_egui::panels::notices::may_close;
use lightcraft_ui_egui::{LightcraftApp, Services};
use serde_json::Value;

fn app() -> LightcraftApp {
    LightcraftApp::new(Session::with_demo(), Services { png: None, ..Default::default() })
}

/// (id, label) of every row that works now.
fn enabled(app: &LightcraftApp) -> Vec<(String, String)> {
    fn add(nodes: Vec<MenuNode>, out: &mut Vec<(String, String)>) {
        for node in nodes {
            match node {
                MenuNode::Item { id, label, enabled: true, .. } => out.push((id, label)),
                MenuNode::Submenu { children, .. } => add(children, out),
                _ => {}
            }
        }
    }
    let mut out = Vec::new();
    menu_bar(app).into_iter().for_each(|(_, items)| add(items, &mut out));
    out
}

#[test]
fn the_menu_opens_the_page_and_the_quit_prompt_closes_it() {
    let mut app = app();
    let label = enabled(&app).into_iter().find(|(id, _)| id == "app.feedback").map(|(_, label)| label);
    assert_eq!(label.as_deref(), Some("Report a Bug"));
    assert_eq!(run_native_command(&mut app, "app.feedback", Value::Null), NativeCommand::Run);
    assert!(report::is_open());

    let rows = enabled(&app);
    assert!(rows.iter().all(|(id, _)| id == "app.quit"), "{rows:?}");
    assert_eq!(run_native_command(&mut app, "app.about", Value::Null), NativeCommand::Blocked);
    assert!(app.ui.dialog.is_none(), "no command reaches the app behind the page");
    assert_eq!(run_native_command(&mut app, "app.quit", Value::Null), NativeCommand::Quit);
    assert!(report::is_open());

    let _export = app.session.activity.start("export", "Exporting", Cancel::Yes);
    assert!(!may_close(&mut app));
    assert!(!report::is_open(), "the prompt is not under the page");
}

/// The smallest window (`window_place::MIN_SIZE`), with the menus in the window and with the traffic
/// lights of a Mac: nothing lies under the button.
#[test]
fn the_button_has_its_place_in_the_smallest_window() {
    for mac in [false, true] {
        let mut app = app();
        (app.native_menu, app.integrated_titlebar) = (mac, mac);
        let mut h = Headless::new(app, [900.0, 560.0], 1.0);
        h.step();
        h.step();
        let find = |id: &str| h.app.widgets.iter().find(|(w, _)| w == id).map(|(_, r)| *r).unwrap_or_else(|| panic!("no {id}"));
        let button = find("icon:reportBug");
        assert!(button.right() <= 900.0, "{button:?}");
        for id in ["icon:help", "icon:share", "icon:import", "icon:bell", "icon:appearance", "icon:filter"] {
            assert!(find(id).right() <= button.left(), "{id} at {:?} is under {button:?}", find(id));
        }
    }
}
