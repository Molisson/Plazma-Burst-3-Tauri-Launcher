/*
	Plazma Burst 3 Tauri launcher is a program written in the Rust programming language.
	Copyright (C) 2025-present  molisson@tutamail.com

	This program is free software: you can redistribute it and/or modify
	it under the terms of the GNU General Public License as published by
	the Free Software Foundation, either version 3 of the License, or
	(at your option) any later version.

	This program is distributed in the hope that it will be useful,
	but WITHOUT ANY WARRANTY; without even the implied warranty of
	MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
	GNU General Public License for more details.

	You should have received a copy of the GNU General Public License
	along with this program.  If not, see <https://www.gnu.org/licenses/>.
*/

use tauri::{Manager, Url, WebviewWindow, menu::{MenuBuilder, MenuItem}};
use tauri_plugin_clipboard_manager::{ClipboardExt};

/*
#[tauri::command]
fn greet(name: &str) -> String {
	format!("Hello, {}! You've been greeted from Rust!", name)
}
*/

fn toggle_fullscreen(window: WebviewWindow) {
	let is_fullscreen = window.is_fullscreen().unwrap();

	if !is_fullscreen {
		window.hide_menu().unwrap();
	} else {
		window.show_menu().unwrap();
	}

	window.set_fullscreen(!is_fullscreen).unwrap();
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
	tauri::Builder::default()
		.plugin(tauri_plugin_opener::init())
		.plugin(tauri_plugin_clipboard_manager::init())
		// .invoke_handler(tauri::generate_handler![greet])
		.setup(|app| {
			#[cfg(desktop)]
			{
				use tauri_plugin_global_shortcut::{Code, GlobalShortcutExt, Modifiers, Shortcut, ShortcutState};

				let f11_shortcut = Shortcut::new(Some(Modifiers::FN), Code::F11);

				app.handle().plugin(
					tauri_plugin_global_shortcut::Builder::new().with_handler(move |_app, shortcut, event| {
						if shortcut == &f11_shortcut {
							let window = _app.get_webview_window("main").unwrap();
							match event.state() {
								ShortcutState::Pressed => {
									toggle_fullscreen(window);
								}
								ShortcutState::Released => {}
							}
						}
					}).build(),
				)?;

				app.global_shortcut().register(f11_shortcut)?;
			}

			let fullscreen_item = MenuItem::new(
				app,
				"Fullscreen",
				true,
				// FIXME: this doesn't work for now
				Some("Alt+Enter")
			).unwrap();

			let menu = MenuBuilder::new(app)
				.text("menu", "Menu")
				.text("copy-url", "Copy URL")
				.text("paste-url", "Paste URL")
				.text("devtools", "DevTools")
				.item(&fullscreen_item)
				.build()?;

			app.set_menu(menu.clone())?;

			app.on_menu_event(move |app_handle: &tauri::AppHandle, event| {
				let window = app_handle.get_webview_window("main").unwrap();
				// FIXME: detect menu items as integers instead of strings.
				match event.id().0.as_str() {
					"menu" => {
						window.navigate( Url::parse("https://www.plazmaburst.net/").unwrap() ).unwrap();
					}
					"copy-url" => {
						let url = window.url().unwrap().to_string();
						app_handle.clipboard().write_text(url).unwrap();
					}
					"paste-url" => {
						let url_clipboard = app_handle.clipboard().read_text();
						window.navigate( Url::parse(url_clipboard.unwrap().as_str()).unwrap() ).unwrap();
					}
					"devtools" => {
						window.open_devtools();
					}
					_ => {
						toggle_fullscreen(window);
					}
				}
			});

			// We are good to go phase
			Ok(())
		})
		.run(tauri::generate_context!())
		.expect("error while running tauri application");
}
