use eframe::egui;
use serde::{Deserialize, Serialize};
use std::{path::PathBuf, process::Command, sync::mpsc::{self, Receiver, Sender}, thread};

const OLLAMA: &str = "http://localhost:11434";
const RELEASE: &str = "https://api.github.com/repos/baltity/breachyai/releases/latest";
const VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Clone)] struct Message { role: String, content: String }
#[derive(Deserialize)] struct Tags { models: Vec<Model> }
#[derive(Deserialize)] struct Model { name: String }
#[derive(Serialize, Deserialize, Clone)] struct ApiMessage { role: String, content: String }
#[derive(Serialize)] struct ChatRequest<'a> { model: &'a str, messages: &'a [ApiMessage], stream: bool }
#[derive(Deserialize)] struct ChatResponse { message: Option<ApiMessage>, error: Option<String> }

enum Event {
    Models(Result<Vec<String>, String>),
    Reply(Result<String, String>),
    Pull(Result<(), String>),
    UpdateCheck(Result<Option<(String, String)>, String>),
    UpdateDownloaded(Result<PathBuf, String>),
}

struct App {
    messages: Vec<Message>, input: String, tier: usize,
    model_names: [String; 3], installed: Vec<String>, status: String,
    update_status: String, update_asset: Option<(String, String)>,
    busy: bool, tx: Sender<Event>, rx: Receiver<Event>,
}

impl Default for App {
    fn default() -> Self {
        let (tx, rx) = mpsc::channel();
        let mut app = Self {
            messages: vec![Message { role: "assistant".into(), content: "Welcome to BreachyAI Desktop. Inference runs locally through Ollama.".into() }],
            input: String::new(), tier: 1,
            model_names: ["qwen2.5:1.5b".into(), "llama3.2:3b".into(), "qwen2.5:7b".into()],
            installed: vec![], status: "Connecting to Ollama…".into(),
            update_status: format!("Version {VERSION}"), update_asset: None,
            busy: false, tx, rx,
        };
        app.refresh_models();
        app.check_updates();
        app
    }
}

impl App {
    fn refresh_models(&self) {
        let tx = self.tx.clone();
        thread::spawn(move || {
            let result = tokio::runtime::Runtime::new().map_err(|e| e.to_string()).and_then(|rt| rt.block_on(async {
                let r = reqwest::get(format!("{OLLAMA}/api/tags")).await.map_err(|e| e.to_string())?;
                if !r.status().is_success() { return Err(format!("Ollama returned {}", r.status())); }
                let tags: Tags = r.json().await.map_err(|e| e.to_string())?;
                Ok(tags.models.into_iter().map(|m| m.name).collect())
            }));
            let _ = tx.send(Event::Models(result));
        });
    }

    fn check_updates(&mut self) {
        self.update_status = "Checking GitHub Releases…".into();
        let tx = self.tx.clone();
        thread::spawn(move || {
            let result = tokio::runtime::Runtime::new().map_err(|e| e.to_string()).and_then(|rt| rt.block_on(async {
                #[derive(Deserialize)] struct Release { tag_name: String, assets: Vec<Asset> }
                #[derive(Deserialize)] struct Asset { name: String, browser_download_url: String }
                let client = reqwest::Client::builder().user_agent("BreachyAI-Desktop-Updater").build().map_err(|e| e.to_string())?;
                let r = client.get(RELEASE).send().await.map_err(|e| format!("Update check failed: {e}"))?;
                if !r.status().is_success() { return Err(format!("GitHub returned {}. Publish a release first.", r.status())); }
                let release: Release = r.json().await.map_err(|e| e.to_string())?;
                if release.tag_name.trim_start_matches('v') == VERSION { return Ok(None); }
                let asset = release.assets.into_iter().find(|a| a.name.eq_ignore_ascii_case("breachyai-desktop.exe"));
                match asset { Some(a) => Ok(Some((release.tag_name, a.browser_download_url))), None => Err("Release is missing breachyai-desktop.exe".into()) }
            }));
            let _ = tx.send(Event::UpdateCheck(result));
        });
    }

    fn download_update(&mut self) {
        let Some((version, url)) = self.update_asset.clone() else { return; };
        self.update_status = format!("Downloading {version}…");
        let tx = self.tx.clone();
        thread::spawn(move || {
            let result = tokio::runtime::Runtime::new().map_err(|e| e.to_string()).and_then(|rt| rt.block_on(async {
                let client = reqwest::Client::builder().user_agent("BreachyAI-Desktop-Updater").build().map_err(|e| e.to_string())?;
                let r = client.get(url).send().await.map_err(|e| e.to_string())?;
                if !r.status().is_success() { return Err(format!("Download returned {}", r.status())); }
                let bytes = r.bytes().await.map_err(|e| e.to_string())?;
                if bytes.len() < 100_000 { return Err("Downloaded file is unexpectedly small; refusing update.".into()); }
                let path = std::env::temp_dir().join("breachyai-desktop-update.exe");
                std::fs::write(&path, &bytes).map_err(|e| e.to_string())?;
                Ok(path)
            }));
            let _ = tx.send(Event::UpdateDownloaded(result));
        });
    }

    fn launch_update(&mut self, downloaded: PathBuf, ctx: &egui::Context) {
        #[cfg(target_os = "windows")] {
            let current = match std::env::current_exe() { Ok(p) => p, Err(e) => { self.update_status = e.to_string(); return; } };
            let script = std::env::temp_dir().join("breachyai-update-install.bat");
            let backup = current.with_extension("exe.old");
            let body = format!("@echo off\r\ntimeout /t 2 /nobreak >nul\r\nmove /y \"{}\" \"{}\" >nul\r\nmove /y \"{}\" \"{}\" >nul\r\nstart \"\" \"{}\"\r\ndel \"%~f0\"\r\n", current.display(), backup.display(), downloaded.display(), current.display(), current.display());
            if let Err(e) = std::fs::write(&script, body) { self.update_status = e.to_string(); return; }
            match Command::new("cmd").args(["/C", "start", "", "/min", script.to_string_lossy().as_ref()]).spawn() {
                Ok(_) => { self.update_status = "Updating and restarting…".into(); ctx.send_viewport_cmd(egui::ViewportCommand::Close); }
                Err(e) => self.update_status = e.to_string(),
            }
        }
        #[cfg(not(target_os = "windows"))] { let _ = (downloaded, ctx); self.update_status = "Automatic install is supported on Windows only.".into(); }
    }

    fn install_model(&mut self) {
        let model = self.model_names[self.tier].clone(); self.status = format!("Downloading {model}…");
        let tx = self.tx.clone();
        thread::spawn(move || {
            let result = tokio::runtime::Runtime::new().map_err(|e| e.to_string()).and_then(|rt| rt.block_on(async {
                let r = reqwest::Client::new().post(format!("{OLLAMA}/api/pull")).json(&serde_json::json!({"name":model,"stream":false})).send().await.map_err(|e| e.to_string())?;
                if !r.status().is_success() { return Err(format!("Model download failed: {}", r.status())); } Ok(())
            }));
            let _ = tx.send(Event::Pull(result));
        });
    }

    fn send(&mut self) {
        let prompt = self.input.trim().to_owned();
        if prompt.is_empty() || self.busy { return; }
        let model = self.model_names[self.tier].clone();
        self.messages.push(Message { role: "user".into(), content: prompt });
        self.input.clear(); self.busy = true; self.status = format!("Thinking with {model}…");
        let history: Vec<ApiMessage> = self.messages.iter().map(|m| ApiMessage { role:m.role.clone(), content:m.content.clone() }).collect();
        let tx = self.tx.clone();
        thread::spawn(move || {
            let result = tokio::runtime::Runtime::new().map_err(|e| e.to_string()).and_then(|rt| rt.block_on(async {
                let r = reqwest::Client::new().post(format!("{OLLAMA}/api/chat")).json(&ChatRequest { model:&model, messages:&history, stream:false }).send().await.map_err(|e| e.to_string())?;
                let status = r.status(); let body: ChatResponse = r.json().await.map_err(|e| e.to_string())?;
                if !status.is_success() { return Err(body.error.unwrap_or_else(|| status.to_string())); }
                body.message.map(|m|m.content).ok_or_else(|| "Empty response from Ollama".into())
            }));
            let _ = tx.send(Event::Reply(result));
        });
    }

    fn poll(&mut self, ctx: &egui::Context) {
        while let Ok(event) = self.rx.try_recv() {
            match event {
                Event::Models(Ok(v)) => { self.installed=v; self.status="Connected to Ollama.".into(); }
                Event::Models(Err(e)) => self.status=e,
                Event::Reply(Ok(v)) => { self.messages.push(Message{role:"assistant".into(),content:v}); self.busy=false; self.status="Reply generated locally.".into(); }
                Event::Reply(Err(e)) => { self.messages.push(Message{role:"assistant".into(),content:format!("Error: {e}")}); self.busy=false; self.status=e; }
                Event::Pull(Ok(())) => { self.status="Model installed.".into(); self.refresh_models(); }
                Event::Pull(Err(e)) => self.status=e,
                Event::UpdateCheck(Ok(Some(v))) => { self.update_status=format!("Update {} available",v.0); self.update_asset=Some(v); }
                Event::UpdateCheck(Ok(None)) => { self.update_status="You're up to date.".into(); self.update_asset=None; }
                Event::UpdateCheck(Err(e)) => self.update_status=e,
                Event::UpdateDownloaded(Ok(p)) => self.launch_update(p,ctx),
                Event::UpdateDownloaded(Err(e)) => self.update_status=e,
            }
        }
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx:&egui::Context, _frame:&mut eframe::Frame) {
        self.poll(ctx); ctx.request_repaint_after(std::time::Duration::from_millis(150));
        egui::TopBottomPanel::top("top").show(ctx,|ui|ui.horizontal(|ui|{
            ui.heading("BreachyAI"); ui.label(format!("v{VERSION}"));
            if ui.button("Check updates").clicked(){self.check_updates();}
            if self.update_asset.is_some() && ui.button("Download & install").clicked(){self.download_update();}
            ui.separator(); ui.label("Desktop · Local AI");
            if ui.button("Refresh models").clicked(){self.refresh_models();}
        }));
        egui::SidePanel::left("models").resizable(false).default_width(205.0).show(ctx,|ui|{
            ui.heading("Model");
            for (i,n) in ["Lite","Bite","Hearchy"].iter().enumerate(){ui.selectable_value(&mut self.tier,i,*n);}
            ui.label("Ollama model name"); ui.text_edit_singleline(&mut self.model_names[self.tier]);
            let selected=self.model_names[self.tier].clone();
            let available=self.installed.iter().any(|m|m==&selected);
            ui.label(if available{"Installed"}else{"Not installed"});
            if !available && ui.button("Install selected model").clicked(){self.install_model();}
            ui.separator(); ui.label("Installed locally:");
            for m in &self.installed{ui.small(m);}
            ui.with_layout(egui::Layout::bottom_up(egui::Align::Min),|ui|ui.label("Inference stays on this computer."));
        });
        egui::CentralPanel::default().show(ctx,|ui|{
            ui.heading("Chat"); ui.separator();
            egui::ScrollArea::vertical().stick_to_bottom(true).show(ui,|ui|for m in &self.messages{
                ui.group(|ui|{ui.strong(if m.role=="user"{"You"}else{"BreachyAI"});ui.label(&m.content);}); ui.add_space(6.0);
            });
            ui.separator();
            ui.horizontal(|ui|{
                let input=ui.add_sized([ui.available_width()-88.0,64.0],egui::TextEdit::multiline(&mut self.input).hint_text("Message BreachyAI…"));
                let enter=input.has_focus() && ui.input(|i|i.key_pressed(egui::Key::Enter)&&!i.modifiers.shift);
                if ui.add_enabled(!self.busy,egui::Button::new("Send")).clicked()||enter{self.send();}
            });
            ui.small(&self.status); ui.small(&self.update_status);
        });
    }
}

fn main()->eframe::Result<()> {
    let options=eframe::NativeOptions{viewport:egui::ViewportBuilder::default().with_inner_size([1000.0,700.0]).with_min_inner_size([760.0,520.0]),..Default::default()};
    eframe::run_native("BreachyAI Desktop",options,Box::new(|_|Ok(Box::<App>::default())))
}
