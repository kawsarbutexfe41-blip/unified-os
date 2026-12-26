//! horizon-greeter — the UNIFIED OS login screen.
//!
//! greetd launches `cage -s -- /usr/bin/horizon-greeter` as the unprivileged
//! `greeter` user. This process never reads /etc/shadow and never performs
//! authentication itself: it speaks the greetd IPC protocol over the Unix socket
//! named by `$GREETD_SOCK` (4-byte native-endian length prefix + JSON), and PAM
//! inside greetd does the actual authentication.
//!
//! Flow per sign-in attempt:
//!   create_session { username }
//!     -> auth_message (secret/visible): answer with the password typed in the
//!        form; if PAM asks again (e.g. OTP, expired password) an inline prompt
//!        is shown.
//!     -> auth_message (info/error): shown in the form, acknowledged with null.
//!     -> error { error_type: "auth_error" }: show "authentication failed" and
//!        let the user retry (greetd returns to the create_session state).
//!     -> success: send start_session { cmd: ["/usr/bin/horizon-session"], ... }
//!        and wait for the final success. The greeter process must then exit:
//!        greetd starts the session only after the greeter terminates.

use gtk4::glib;
use gtk4::prelude::*;
use gtk4::{Align, Application, Box, Button, Entry, Label, Spinner};
use horizon_desktop::branding;
use horizon_desktop::theme;
use horizon_desktop::ui;
use std::cell::RefCell;
use std::io::{Read, Write};
use std::os::unix::net::UnixStream;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::mpsc::{Receiver, Sender};
use std::time::Duration;

// ---------------------------------------------------------------------------
// greetd IPC protocol (greetd-ipc)
// ---------------------------------------------------------------------------

/// Upper bound for one IPC frame. greetd messages are tiny (a few hundred
/// bytes); this only protects the greeter against a corrupt stream.
const MAX_FRAME: usize = 1 << 20;

#[derive(Debug, serde::Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
enum Request<'a> {
    CreateSession {
        username: &'a str,
    },
    PostAuthMessageResponse {
        response: Option<&'a str>,
    },
    StartSession {
        cmd: Vec<&'a str>,
        env: Vec<&'a str>,
    },
}

#[derive(Debug, serde::Deserialize, PartialEq, Eq)]
#[serde(tag = "type", rename_all = "snake_case")]
enum Response {
    Success,
    Error {
        error_type: String,
        description: String,
    },
    AuthMessage {
        auth_message_type: String,
        auth_message: String,
    },
}

fn encode_frame(payload: &str) -> Vec<u8> {
    let bytes = payload.as_bytes();
    let mut out = Vec::with_capacity(4 + bytes.len());
    out.extend_from_slice(&(bytes.len() as u32).to_ne_bytes());
    out.extend_from_slice(bytes);
    out
}

fn write_frame<W: Write>(w: &mut W, payload: &str) -> Result<(), String> {
    w.write_all(&encode_frame(payload)).map_err(|e| e.to_string())?;
    w.flush().map_err(|e| e.to_string())
}

fn read_frame<R: Read>(r: &mut R) -> Result<String, String> {
    let mut len_buf = [0u8; 4];
    r.read_exact(&mut len_buf)
        .map_err(|e| format!("connection closed while reading response length: {e}"))?;
    let len = u32::from_ne_bytes(len_buf) as usize;
    if len == 0 {
        return Err("login service sent an empty message".to_string());
    }
    if len > MAX_FRAME {
        return Err(format!("login service sent an oversized message ({len} bytes)"));
    }
    let mut buf = vec![0u8; len];
    r.read_exact(&mut buf)
        .map_err(|e| format!("connection closed while reading response body: {e}"))?;
    String::from_utf8(buf).map_err(|_| "login service sent invalid UTF-8".to_string())
}

fn decode_response(json: &str) -> Result<Response, String> {
    serde_json::from_str::<Response>(json)
        .map_err(|e| format!("unexpected response from the login service: {e}"))
}

fn greetd_socket_path() -> Result<PathBuf, String> {
    match std::env::var("GREETD_SOCK") {
        Ok(p) if !p.trim().is_empty() => Ok(PathBuf::from(p)),
        _ => Err("GREETD_SOCK is not set: this login screen was not started by greetd, so it cannot authenticate users. Start the desktop directly from a text console with `horizon-session` after logging in, or boot normally and use the login screen greetd launches.".to_string()),
    }
}

struct Conn {
    stream: UnixStream,
}

impl Conn {
    fn connect() -> Result<Conn, String> {
        let path = greetd_socket_path()?;
        let stream = UnixStream::connect(&path).map_err(|e| {
            format!(
                "Could not connect to the greetd login service at {}: {e}",
                path.display()
            )
        })?;
        Ok(Conn { stream })
    }

    fn send(&mut self, request: &Request<'_>) -> Result<(), String> {
        let json = serde_json::to_string(request).map_err(|e| e.to_string())?;
        write_frame(&mut self.stream, &json)
    }

    fn read(&mut self) -> Result<Response, String> {
        let payload = read_frame(&mut self.stream)?;
        decode_response(&payload)
    }

    fn request(&mut self, request: &Request<'_>) -> Result<Response, String> {
        self.send(request)?;
        self.read()
    }
}

// ---------------------------------------------------------------------------
// Background worker: owns the greetd connection, never blocks the GTK loop
// ---------------------------------------------------------------------------

enum WorkerCmd {
    Begin { username: String, password: String },
    Respond(Option<String>),
}

enum UiEvent {
    Busy,
    Info(String),
    NeedInput { prompt: String, secret: bool },
    Failed(String),
    Done,
}

enum AttemptEnd {
    SessionStarted,
    /// PAM rejected the credentials (or the request). The greetd connection is
    /// still usable: the next attempt sends create_session again.
    AuthFailed(String),
    /// Connection or protocol problem: drop the connection and reconnect on
    /// the next attempt.
    Transport(String),
}

const SESSION_CMD: [&str; 1] = ["/usr/bin/horizon-session"];
const SESSION_ENV: [&str; 2] = ["XDG_SESSION_TYPE=wayland", "XDG_CURRENT_DESKTOP=UNIFIED-OS"];

fn drive_session(
    conn: &mut Conn,
    first: Response,
    password: Option<String>,
    cmd_rx: &Receiver<WorkerCmd>,
    ui_tx: &Sender<UiEvent>,
) -> AttemptEnd {
    let mut next = first;
    let mut pending_password = password;
    let mut authenticated = false;

    loop {
        match next {
            Response::AuthMessage {
                auth_message_type,
                auth_message,
            } => {
                match auth_message_type.as_str() {
                    "secret" | "visible" => {
                        let secret = auth_message_type == "secret";
                        let answer: Option<String> = if let Some(pw) = pending_password.take() {
                            Some(pw)
                        } else {
                            let prompt = if auth_message.trim().is_empty() {
                                if secret { "Password".to_string() } else { "Response".to_string() }
                            } else {
                                auth_message.clone()
                            };
                            let _ = ui_tx.send(UiEvent::NeedInput {
                                prompt,
                                secret,
                            });
                            match cmd_rx.recv() {
                                Ok(WorkerCmd::Respond(v)) => v,
                                Ok(WorkerCmd::Begin { .. }) => None,
                                Err(_) => {
                                    return AttemptEnd::Transport(
                                        "the login window was closed before sign-in finished".to_string(),
                                    );
                                }
                            }
                        };
                        next = match conn.request(&Request::PostAuthMessageResponse {
                            response: answer.as_deref(),
                        }) {
                            Ok(r) => r,
                            Err(e) => return AttemptEnd::Transport(e),
                        };
                    }
                    other => {
                        // "info" or "error": informational PAM conversation
                        // message. Show it and acknowledge without a response.
                        let _ = other;
                        let _ = ui_tx.send(UiEvent::Info(auth_message));
                        next = match conn.request(&Request::PostAuthMessageResponse { response: None }) {
                            Ok(r) => r,
                            Err(e) => return AttemptEnd::Transport(e),
                        };
                    }
                }
            }
            Response::Success => {
                if authenticated {
                    return AttemptEnd::SessionStarted;
                }
                authenticated = true;
                next = match conn.request(&Request::StartSession {
                    cmd: SESSION_CMD.to_vec(),
                    env: SESSION_ENV.to_vec(),
                }) {
                    Ok(r) => r,
                    Err(e) => return AttemptEnd::Transport(e),
                };
            }
            Response::Error {
                error_type,
                description,
            } => {
                if error_type == "auth_error" {
                    let msg = if description.trim().is_empty() {
                        "Authentication failed. Check the username and password and try again.".to_string()
                    } else {
                        format!("Authentication failed: {description}")
                    };
                    return AttemptEnd::AuthFailed(msg);
                }
                let msg = if description.trim().is_empty() {
                    "The login service reported an error.".to_string()
                } else {
                    format!("The login service reported an error: {description}")
                };
                return AttemptEnd::Transport(msg);
            }
        }
    }
}

fn run_attempt(
    conn: &mut Option<Conn>,
    username: &str,
    password: &str,
    cmd_rx: &Receiver<WorkerCmd>,
    ui_tx: &Sender<UiEvent>,
) -> AttemptEnd {
    if conn.is_none() {
        match Conn::connect() {
            Ok(c) => *conn = Some(c),
            Err(e) => return AttemptEnd::Transport(e),
        }
    }
    let c = match conn.as_mut() {
        Some(c) => c,
        None => return AttemptEnd::Transport("no login connection".to_string()),
    };
    let first = match c.request(&Request::CreateSession { username }) {
        Ok(r) => r,
        Err(e) => return AttemptEnd::Transport(format!("Could not talk to the login service: {e}")),
    };
    drive_session(c, first, Some(password.to_string()), cmd_rx, ui_tx)
}

fn worker(cmd_rx: Receiver<WorkerCmd>, ui_tx: Sender<UiEvent>) {
    let mut conn: Option<Conn> = None;
    while let Ok(cmd) = cmd_rx.recv() {
        let (username, password) = match cmd {
            WorkerCmd::Begin { username, password } => (username, password),
            WorkerCmd::Respond(_) => continue,
        };
        let username = username.trim().to_string();
        if username.is_empty() {
            let _ = ui_tx.send(UiEvent::Failed("Enter your username.".to_string()));
            continue;
        }
        let _ = ui_tx.send(UiEvent::Busy);
        match run_attempt(&mut conn, &username, &password, &cmd_rx, &ui_tx) {
            AttemptEnd::SessionStarted => {
                let _ = ui_tx.send(UiEvent::Done);
                // Keep the greetd connection open until the process exits.
                // greetd starts the session after the greeter terminates.
                loop {
                    std::thread::park();
                }
            }
            AttemptEnd::AuthFailed(msg) => {
                let _ = ui_tx.send(UiEvent::Failed(msg));
            }
            AttemptEnd::Transport(msg) => {
                conn = None;
                let _ = ui_tx.send(UiEvent::Failed(msg));
            }
        }
    }
}

// ---------------------------------------------------------------------------
// UI
// ---------------------------------------------------------------------------

const GREETER_CSS: &str = r#"
.greeter-root {
  background-color: #0a1120;
  background-image: linear-gradient(to bottom right, #0a1120, #152443 55%, #0c1a31);
}
.greeter-card {
  background-color: rgba(18, 28, 48, 0.97);
  border: 1px solid #2a3c5d;
  border-radius: 18px;
  padding: 24px 28px;
}
.greeter-title { font-size: 24px; font-weight: 800; color: #f2f6fc; }
.greeter-footer { font-size: 11px; color: #6f82a0; }
"#;

fn install_greeter_css() {
    theme::install_app_css();
    if let Some(display) = gtk4::gdk::Display::default() {
        let provider = gtk4::CssProvider::new();
        provider.load_from_data(GREETER_CSS);
        gtk4::style_context_add_provider_for_display(
            &display,
            &provider,
            gtk4::STYLE_PROVIDER_PRIORITY_APPLICATION + 1,
        );
    }
}

/// Focus an entry once the current event (and its focus change) has settled.
fn focus_entry_soon(entry: &Entry) {
    let e = entry.clone();
    glib::timeout_add_local_once(Duration::from_millis(60), move || {
        e.grab_focus();
    });
}

fn is_live_environment() -> bool {
    ["/run/live/medium", "/lib/live/mount/medium", "/run/live/rootfs"]
        .iter()
        .any(|p| std::path::Path::new(p).exists())
}

fn session_hint() -> String {
    if is_live_environment() {
        "Live evaluation image — default live account: user · password: live.".to_string()
    } else {
        "Use the account you created during installation.".to_string()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Phase {
    Idle,
    Busy,
    Prompt,
}

#[derive(Clone)]
struct Ui {
    username: Entry,
    password: Entry,
    prompt_row: Box,
    prompt_label: Label,
    prompt_entry: Entry,
    prompt_ok: Button,
    message: Label,
    sign_in: Button,
    spinner: Spinner,
    phase: Rc<RefCell<Phase>>,
    cmd_tx: Sender<WorkerCmd>,
}

impl Ui {
    fn set_message(&self, text: &str, kind: &str) {
        self.message.set_text(text);
        for c in ["ok", "warn", "danger", "accent"] {
            self.message.remove_css_class(c);
        }
        if !kind.is_empty() {
            self.message.add_css_class(kind);
        }
    }

    fn set_phase(&self, phase: Phase) {
        *self.phase.borrow_mut() = phase;
        let busy = phase == Phase::Busy;
        self.spinner.set_visible(busy);
        if busy {
            self.spinner.start();
        } else {
            self.spinner.stop();
        }
        self.sign_in.set_sensitive(phase == Phase::Idle);
        self.prompt_row.set_visible(phase == Phase::Prompt);
        self.username.set_sensitive(phase != Phase::Busy);
        self.password.set_sensitive(phase != Phase::Busy);
    }

    fn begin(&self) {
        if *self.phase.borrow() != Phase::Idle {
            return;
        }
        if std::env::var("GREETD_SOCK").map(|v| v.trim().is_empty()).unwrap_or(true) {
            self.set_message(
                "Not connected to the greetd login service (GREETD_SOCK is not set). Start the desktop from a text console with `horizon-session` after logging in.",
                "warn",
            );
            return;
        }
        let username = self.username.text().trim().to_string();
        if username.is_empty() {
            self.set_message("Enter your username.", "danger");
            focus_entry_soon(&self.username);
            return;
        }
        let password = self.password.text().to_string();
        self.set_message("Signing in…", "accent");
        self.set_phase(Phase::Busy);
        let _ = self.cmd_tx.send(WorkerCmd::Begin { username, password });
    }

    fn submit_prompt(&self) {
        if *self.phase.borrow() != Phase::Prompt {
            return;
        }
        let answer = self.prompt_entry.text().to_string();
        self.prompt_entry.set_text("");
        self.prompt_row.set_visible(false);
        self.set_message("Checking…", "accent");
        self.set_phase(Phase::Busy);
        let _ = self.cmd_tx.send(WorkerCmd::Respond(Some(answer)));
    }

    fn handle_event(&self, event: UiEvent) {
        match event {
            UiEvent::Busy => {
                self.set_message("Signing in…", "accent");
                self.set_phase(Phase::Busy);
            }
            UiEvent::Info(text) => {
                let trimmed = text.trim();
                if !trimmed.is_empty() {
                    self.set_message(trimmed, "warn");
                }
            }
            UiEvent::NeedInput { prompt, secret } => {
                self.prompt_label.set_text(&prompt);
                self.prompt_entry.set_text("");
                self.prompt_entry.set_visibility(!secret);
                self.prompt_entry.set_placeholder_text(Some(if secret {
                    "Enter password"
                } else {
                    "Enter response"
                }));
                self.message.set_text(&prompt);
                for c in ["ok", "warn", "danger", "accent"] {
                    self.message.remove_css_class(c);
                }
                self.message.add_css_class("accent");
                self.set_phase(Phase::Prompt);
                focus_entry_soon(&self.prompt_entry);
            }
            UiEvent::Failed(text) => {
                self.prompt_entry.set_text("");
                self.password.set_text("");
                self.set_message(&text, "danger");
                self.set_phase(Phase::Idle);
                if self.username.text().trim().is_empty() {
                    focus_entry_soon(&self.username);
                } else {
                    focus_entry_soon(&self.password);
                }
            }
            UiEvent::Done => {
                // Handled by the caller (process exit).
            }
        }
    }
}

fn build_card(ui_ref: &Ui) -> Box {
    let card = ui::vbox(10);
    card.add_css_class("greeter-card");
    card.set_size_request(440, -1);

    card.append(&ui::h2("Sign in to start your session"));
    card.append(&ui_ref.message);

    let user_label = ui::label("Username", &["small"]);
    card.append(&user_label);
    card.append(&ui_ref.username);

    let pass_label = ui::label("Password", &["small"]);
    card.append(&pass_label);
    card.append(&ui_ref.password);

    card.append(&ui_ref.prompt_row);

    card.append(&ui_ref.sign_in);

    let spinner_row = ui::hbox(8);
    spinner_row.set_halign(Align::Center);
    spinner_row.append(&ui_ref.spinner);
    card.append(&spinner_row);

    card
}

fn build_ui(app: &Application, cmd_tx: Sender<WorkerCmd>, ui_rx: Rc<Receiver<UiEvent>>) {
    install_greeter_css();
    let brand = branding::load_branding();

    let window = ui::app_window(app, &format!("{} — Sign in", brand.name), 960, 680);
    window.add_css_class("greeter-window");
    window.set_decorated(false);

    let username = Entry::new();
    username.add_css_class("entry-field");
    username.set_placeholder_text(Some("Username"));
    username.set_hexpand(true);
    username.set_input_purpose(gtk4::InputPurpose::Name);

    let password = Entry::new();
    password.add_css_class("entry-field");
    password.set_placeholder_text(Some("Password"));
    password.set_visibility(false);
    password.set_input_purpose(gtk4::InputPurpose::Password);
    password.set_hexpand(true);

    let prompt_label = ui::wrap_label("", &["small", "warn"]);
    let prompt_entry = Entry::new();
    prompt_entry.add_css_class("entry-field");
    prompt_entry.set_hexpand(true);
    let prompt_ok = ui::primary_button("Continue");
    let prompt_buttons = ui::hbox(8);
    prompt_buttons.append(&prompt_ok);
    let prompt_row = ui::vbox(6);
    prompt_row.set_visible(false);
    prompt_row.append(&prompt_label);
    prompt_row.append(&prompt_entry);
    prompt_row.append(&prompt_buttons);

    let message = ui::wrap_label("", &["small"]);
    let sign_in = ui::primary_button("Sign In");
    sign_in.set_hexpand(true);
    let spinner = Spinner::new();
    spinner.set_visible(false);

    let ui_ref = Ui {
        username: username.clone(),
        password: password.clone(),
        prompt_row: prompt_row.clone(),
        prompt_label,
        prompt_entry: prompt_entry.clone(),
        prompt_ok: prompt_ok.clone(),
        message: message.clone(),
        sign_in: sign_in.clone(),
        spinner,
        phase: Rc::new(RefCell::new(Phase::Idle)),
        cmd_tx,
    };

    let root = ui::vbox(0);
    root.add_css_class("greeter-root");
    root.set_hexpand(true);
    root.set_vexpand(true);

    let center = ui::vbox(18);
    center.set_halign(Align::Center);
    center.set_valign(Align::Center);
    center.set_hexpand(true);
    center.set_vexpand(true);

    let brand_title = ui::label(&brand.name, &["greeter-title"]);
    brand_title.set_halign(Align::Center);
    brand_title.set_xalign(0.5);
    center.append(&brand_title);

    let version = ui::label(&brand.version_line(), &["small"]);
    version.set_halign(Align::Center);
    version.set_xalign(0.5);
    center.append(&version);

    let tagline = ui::wrap_label(&brand.tagline, &["subtitle"]);
    tagline.set_halign(Align::Center);
    tagline.set_xalign(0.5);
    tagline.set_max_width_chars(56);
    center.append(&tagline);

    center.append(&build_card(&ui_ref));

    let hint = ui::wrap_label(&session_hint(), &["small"]);
    hint.set_halign(Align::Center);
    hint.set_xalign(0.5);
    hint.set_max_width_chars(64);
    hint.set_justify(gtk4::Justification::Center);
    center.append(&hint);

    root.append(&center);

    let footer_text = format!(
        "{} · {} · first-party source licensed {}",
        brand.name, brand.codename, brand.license
    );
    let footer = ui::label(&footer_text, &["greeter-footer"]);
    footer.set_halign(Align::Center);
    footer.set_xalign(0.5);
    footer.set_margin_bottom(14);
    root.append(&footer);

    window.set_child(Some(&root));

    // Initial message: explain clearly when the greeter was started outside greetd.
    let greetd_ready = std::env::var("GREETD_SOCK")
        .map(|v| !v.trim().is_empty())
        .unwrap_or(false);
    if greetd_ready {
        ui_ref.set_message("Enter your username and password.", "");
    } else {
        ui_ref.set_message(
            "Not connected to the greetd login service (GREETD_SOCK is not set). Start the desktop from a text console with `horizon-session` after logging in.",
            "warn",
        );
    }

    // Enter in the username field moves to the password field.
    {
        let pw = password.clone();
        username.connect_activate(move |_| {
            pw.grab_focus();
        });
    }
    // Enter in the password field submits.
    {
        let u = ui_ref.clone();
        password.connect_activate(move |_| {
            u.begin();
        });
    }
    {
        let u = ui_ref.clone();
        sign_in.connect_clicked(move |_| {
            u.begin();
        });
    }
    {
        let u = ui_ref.clone();
        prompt_ok.connect_clicked(move |_| {
            u.submit_prompt();
        });
    }
    {
        let u = ui_ref.clone();
        prompt_entry.connect_activate(move |_| {
            u.submit_prompt();
        });
    }

    // Poll worker events on the GTK main loop.
    let ui_poll = ui_ref.clone();
    glib::timeout_add_local(Duration::from_millis(60), move || loop {
        match ui_rx.try_recv() {
            Ok(UiEvent::Done) => {
                // greetd starts the session once this process exits.
                std::process::exit(0);
            }
            Ok(ev) => ui_poll.handle_event(ev),
            Err(std::sync::mpsc::TryRecvError::Empty) => break glib::ControlFlow::Continue,
            Err(std::sync::mpsc::TryRecvError::Disconnected) => break glib::ControlFlow::Continue,
        }
    });

    window.present();
    focus_entry_soon(&username);
}

fn main() {
    let (cmd_tx, cmd_rx) = std::sync::mpsc::channel::<WorkerCmd>();
    let (ui_tx, ui_rx) = std::sync::mpsc::channel::<UiEvent>();
    std::thread::spawn(move || worker(cmd_rx, ui_tx));
    let ui_rx = Rc::new(ui_rx);

    let app = Application::builder()
        .application_id("org.unifiedos.Greeter")
        .build();
    app.connect_activate(move |app| {
        build_ui(app, cmd_tx.clone(), ui_rx.clone());
    });

    horizon_desktop::run_app(&app);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    #[test]
    fn create_session_request_matches_greetd_json() {
        let json = serde_json::to_string(&Request::CreateSession { username: "alice" }).unwrap();
        assert_eq!(json, r#"{"type":"create_session","username":"alice"}"#);
    }

    #[test]
    fn auth_response_serialises_null_and_string() {
        let none = serde_json::to_string(&Request::PostAuthMessageResponse { response: None }).unwrap();
        assert_eq!(none, r#"{"type":"post_auth_message_response","response":null}"#);
        let some = serde_json::to_string(&Request::PostAuthMessageResponse {
            response: Some("hunter2"),
        })
        .unwrap();
        assert_eq!(some, r#"{"type":"post_auth_message_response","response":"hunter2"}"#);
    }

    #[test]
    fn start_session_request_lists_command_and_env() {
        let json = serde_json::to_string(&Request::StartSession {
            cmd: SESSION_CMD.to_vec(),
            env: SESSION_ENV.to_vec(),
        })
        .unwrap();
        assert_eq!(
            json,
            r#"{"type":"start_session","cmd":["/usr/bin/horizon-session"],"env":["XDG_SESSION_TYPE=wayland","XDG_CURRENT_DESKTOP=UNIFIED-OS"]}"#
        );
    }

    #[test]
    fn decodes_success_error_and_auth_message() {
        assert_eq!(decode_response(r#"{"type":"success"}"#).unwrap(), Response::Success);
        assert_eq!(
            decode_response(
                r#"{"type":"error","error_type":"auth_error","description":"denied"}"#
            )
            .unwrap(),
            Response::Error {
                error_type: "auth_error".into(),
                description: "denied".into()
            }
        );
        assert_eq!(
            decode_response(
                r#"{"type":"auth_message","auth_message_type":"secret","auth_message":"Password:"}"#
            )
            .unwrap(),
            Response::AuthMessage {
                auth_message_type: "secret".into(),
                auth_message: "Password:".into()
            }
        );
    }

    #[test]
    fn rejects_unknown_response() {
        assert!(decode_response(r#"{"type":"whatever"}"#).is_err());
        assert!(decode_response("not json").is_err());
    }

    #[test]
    fn frame_roundtrip_uses_native_endian_length_prefix() {
        let payload = r#"{"type":"success"}"#;
        let frame = encode_frame(payload);
        assert_eq!(&frame[..4], &(payload.len() as u32).to_ne_bytes());
        assert_eq!(&frame[4..], payload.as_bytes());

        let mut cursor = Cursor::new(frame);
        assert_eq!(read_frame(&mut cursor).unwrap(), payload);
    }

    #[test]
    fn oversized_or_empty_frames_are_rejected() {
        let mut big = Cursor::new(((MAX_FRAME as u32) + 1).to_ne_bytes().to_vec());
        assert!(read_frame(&mut big).is_err());

        let mut empty = Cursor::new(0u32.to_ne_bytes().to_vec());
        assert!(read_frame(&mut empty).is_err());

        let mut short = Cursor::new(vec![1, 0]);
        assert!(read_frame(&mut short).is_err());
    }
}
