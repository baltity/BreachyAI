#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

use tao::{
    dpi::LogicalSize,
    event::{Event, WindowEvent},
    event_loop::{ControlFlow, EventLoop},
    window::WindowBuilder,
};
use wry::WebViewBuilder;

const APP_URL: &str = "https://ai.craby.site/chat";
const REPO_OWNER: &str = "baltity";
const REPO_NAME: &str = "BreachyAI";

fn check_for_updates() {
    // Update failures must never prevent the app from opening.
    let result = self_update::backends::github::Update::configure()
        .repo_owner(REPO_OWNER)
        .repo_name(REPO_NAME)
        .bin_name("breachyai-desktop.exe")
        .show_download_progress(false)
        .current_version(env!("CARGO_PKG_VERSION"))
        .build()
        .and_then(|updater| updater.update());

    if let Ok(status) = result {
        if status.updated() {
            if let Ok(exe) = std::env::current_exe() {
                let _ = std::process::Command::new(exe).spawn();
            }
            std::process::exit(0);
        }
    }
}

fn main() -> wry::Result<()> {
    check_for_updates();

    let event_loop = EventLoop::new();
    let window = WindowBuilder::new()
        .with_title("BreachyAI")
        .with_inner_size(LogicalSize::new(1360.0, 900.0))
        .with_min_inner_size(LogicalSize::new(900.0, 640.0))
        .build(&event_loop)
        .expect("Could not create BreachyAI window");

    // Load the live application so desktop login, chats, folders and model
    // selection remain identical to the website.
    let _webview = WebViewBuilder::new()
        .with_url(APP_URL)
        .build(&window)?;

    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;
        if let Event::WindowEvent {
            event: WindowEvent::CloseRequested,
            ..
        } = event
        {
            *control_flow = ControlFlow::Exit;
        }
    });
}
