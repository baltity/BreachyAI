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
    println!("Checking BreachyAI updates...");
    match self_update::backends::github::Update::configure()
        .repo_owner(REPO_OWNER)
        .repo_name(REPO_NAME)
        .bin_name("breachyai-desktop.exe")
        .show_download_progress(true)
        .current_version(env!("CARGO_PKG_VERSION"))
        .build()
        .and_then(|updater| updater.update())
    {
        Ok(status) if status.updated() => {
            println!("Updated BreachyAI to {}. Restarting...", status.version());
            // self_update replaces the executable safely on Windows.
            let exe = std::env::current_exe().ok();
            if let Some(exe) = exe {
                let _ = std::process::Command::new(exe).spawn();
            }
            std::process::exit(0);
        }
        Ok(_) => println!("BreachyAI is up to date."),
        Err(error) => eprintln!("Update check failed: {error}. Continuing with installed version."),
    }
}

fn main() -> wry::Result<()> {
    // Update before creating the window. A missing release is treated as a
    // non-fatal update-check failure; the app still opens normally.
    check_for_updates();

    let event_loop = EventLoop::new();
    let window = WindowBuilder::new()
        .with_title(format!("BreachyAI {}", env!("CARGO_PKG_VERSION")))
        .with_inner_size(LogicalSize::new(1280.0, 840.0))
        .with_min_inner_size(LogicalSize::new(800.0, 600.0))
        .build(&event_loop)
        .expect("Could not create BreachyAI window");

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
