use tao::{
    dpi::LogicalSize,
    event::{Event, WindowEvent},
    event_loop::{ControlFlow, EventLoop},
    window::WindowBuilder,
};
use wry::WebViewBuilder;

const APP_URL: &str = "https://ai.craby.site/chat";

fn main() -> wry::Result<()> {
    let event_loop = EventLoop::new();

    let window = WindowBuilder::new()
        .with_title("BreachyAI")
        .with_inner_size(LogicalSize::new(1180.0, 780.0))
        .with_min_inner_size(LogicalSize::new(720.0, 520.0))
        .build(&event_loop)
        .expect("Could not create BreachyAI window");

    // Load the real BreachyAI web app instead of maintaining a second,
    // visually different desktop implementation. Login, chats, folders,
    // themes, model selection and uploads are handled by the same app.
    let _webview = WebViewBuilder::new()
        .with_url(APP_URL)?
        .with_devtools(false)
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
