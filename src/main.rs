#![cfg_attr(all(target_os = "windows", not(debug_assertions)), windows_subsystem = "windows")]

mod certificates;
use axum::{extract::{State, ws::{WebSocketUpgrade, Message}}, response::{Html, IntoResponse}, routing::{get,post}, Router};
use enigo::{Enigo, Keyboard, Settings, Key, Direction};
use std::{sync::{Arc, Mutex, atomic::{AtomicBool, Ordering}}, collections::HashSet, time::{Instant,Duration}};
use rand::{Rng, distributions::Alphanumeric};
use serde::Deserialize;
#[derive(Clone)]
struct App { ips: Vec<String>, auth: Arc<Mutex<Auth>>, armed: Arc<AtomicBool>, enter: Arc<AtomicBool>, history: Arc<Mutex<Vec<String>>>, keyboard: Arc<Mutex<()>> }
#[derive(Deserialize, serde::Serialize)]
struct Config { pin: String }
struct Auth { pin: String, sessions: HashSet<String>, attempts: Vec<Instant> }
fn new_pin() -> String { format!("{:06}", rand::rngs::OsRng.gen_range(0..1_000_000)) }
fn valid_pin(p: &str) -> bool { p.len()==6 && p.bytes().all(|b| b.is_ascii_digit()) }
fn save_pin(pin: &str) -> std::io::Result<()> {
    std::fs::write("config.json", serde_json::to_vec_pretty(&Config{pin:pin.into()}).map_err(std::io::Error::other)?)
}
async fn login(State(s): State<App>, axum::Json(c): axum::Json<Config>) -> impl IntoResponse {
    let mut a=s.auth.lock().unwrap();
    a.attempts.retain(|t| t.elapsed()<Duration::from_secs(60));
    if a.attempts.len()>=10 { tracing::warn!("PIN rate limit reached"); return (axum::http::StatusCode::TOO_MANY_REQUESTS, axum::Json(serde_json::json!({"error":"Aguarda um minuto"}))); }
    if c.pin!=a.pin { a.attempts.push(Instant::now()); tracing::warn!("PIN rejected"); return (axum::http::StatusCode::UNAUTHORIZED, axum::Json(serde_json::json!({"error":"PIN incorrecto"}))); }
    if a.sessions.len()>=256 { return (axum::http::StatusCode::SERVICE_UNAVAILABLE, axum::Json(serde_json::json!({"error":"Limite de sessões; altera o PIN no PC"}))); }
    let token:String=rand::rngs::OsRng.sample_iter(&Alphanumeric).take(48).map(char::from).collect();
    a.sessions.insert(token.clone()); tracing::info!("Device authenticated");
    (axum::http::StatusCode::OK, axum::Json(serde_json::json!({"token":token})))
}
async fn change_pin(State(s): State<App>, axum::Json(c): axum::Json<Config>) -> impl IntoResponse {
    let pin=if c.pin.is_empty(){new_pin()}else{c.pin};
    if !valid_pin(&pin){return axum::http::StatusCode::BAD_REQUEST;}
    let _keyboard=s.keyboard.lock().unwrap();
    let mut a=s.auth.lock().unwrap();
    if let Err(e)=save_pin(&pin){tracing::error!(error=%e,"Config save failed");return axum::http::StatusCode::INTERNAL_SERVER_ERROR;}
    a.pin=pin; a.sessions.clear(); a.attempts.clear(); tracing::info!("PIN changed; sessions revoked"); axum::http::StatusCode::OK
}
#[derive(Deserialize)]
struct Scan { token: String, code: String }
async fn ws(State(s): State<App>, upgrade: WebSocketUpgrade) -> impl IntoResponse {
    upgrade.on_upgrade(move |mut socket| async move {
        tracing::info!("WebSocket connected");
        while let Some(msg) = socket.recv().await {
            let Ok(Message::Text(raw)) = msg else { break };
            let Ok(scan) = serde_json::from_str::<Scan>(&raw) else { tracing::warn!("Invalid message"); let _ = socket.send(Message::Text("invalid".into())).await; continue };
            if !s.auth.lock().unwrap().sessions.contains(&scan.token) { tracing::warn!("Authentication failed"); let _ = socket.send(Message::Text("unauthorized".into())).await; break; }
            if scan.code.is_empty() || scan.code.len() > 512 || scan.code.chars().any(char::is_control) { let _ = socket.send(Message::Text("invalid code".into())).await; continue; }
            let a = s.clone();
            let result = tokio::task::spawn_blocking(move || -> Result<(), String> {
                let _guard = a.keyboard.lock().map_err(|e| e.to_string())?;
                if !a.auth.lock().unwrap().sessions.contains(&scan.token) { return Err("unauthorized".into()); }
                if !a.armed.load(Ordering::SeqCst) { return Err("keyboard disabled".into()); }
                let mut e = Enigo::new(&Settings::default()).map_err(|e| format!("{e:?}"))?;
                e.text(&scan.code).map_err(|e| format!("{e:?}"))?;
                if a.enter.load(Ordering::SeqCst) { e.key(Key::Return, Direction::Click).map_err(|e| format!("{e:?}"))?; }
                let mut h = a.history.lock().map_err(|e| e.to_string())?;
                h.push(scan.code); if h.len()>100 { h.remove(0); }
                Ok(())
            }).await;
            let reply = match result { Ok(Ok(())) => { tracing::info!("Scan injected successfully"); "ok".into() }, Ok(Err(e)) => { tracing::error!(error=%e,"Scan rejected or injection failed"); e }, Err(e) => { tracing::error!(error=%e,"Worker failed"); "worker failed".into() } };
            if socket.send(Message::Text(reply)).await.is_err() { break; }
        }
        tracing::info!("WebSocket disconnected");
    })
}
async fn status(State(s): State<App>) -> impl IntoResponse { axum::Json(serde_json::json!({"ips": s.ips,"pin": s.auth.lock().unwrap().pin.clone(),"armed":s.armed.load(Ordering::SeqCst),"enter":s.enter.load(Ordering::SeqCst),"history": &*s.history.lock().unwrap()})) }
async fn arm(State(s): State<App>) { s.armed.fetch_xor(true,Ordering::SeqCst); tracing::info!(armed=s.armed.load(Ordering::SeqCst),"Keyboard setting changed"); }
async fn enter(State(s): State<App>) { s.enter.fetch_xor(true,Ordering::SeqCst); }
async fn local_guard(req: axum::extract::Request, next: axum::middleware::Next) -> axum::response::Response {
    let host=req.headers().get("host").and_then(|v|v.to_str().ok());
    let origin=req.headers().get("origin").and_then(|v|v.to_str().ok());
    if !matches!(host,Some("127.0.0.1:8765" | "localhost:8765")) || (req.method()!=axum::http::Method::GET && !matches!(origin,Some("http://127.0.0.1:8765" | "http://localhost:8765"))) { return axum::http::StatusCode::FORBIDDEN.into_response(); }
    next.run(req).await
}
async fn server(ready: std::sync::mpsc::Sender<()>, mut stop: tokio::sync::oneshot::Receiver<()>) -> Result<(), Box<dyn std::error::Error>> {
    let pin=match std::fs::read_to_string("config.json") { Ok(raw)=> { let c:Config=serde_json::from_str(&raw)?; if !valid_pin(&c.pin){return Err("Invalid PIN in config.json".into());} c.pin }, Err(e) if e.kind()==std::io::ErrorKind::NotFound => {let p=new_pin(); save_pin(&p)?; p}, Err(e)=>return Err(e.into()) };
    let ips=certificates::prepare()?;
    let s=App{ips,auth:Arc::new(Mutex::new(Auth{pin,sessions:HashSet::new(),attempts:Vec::new()})),armed:Arc::new(AtomicBool::new(false)),enter:Arc::new(AtomicBool::new(true)),history:Default::default(),keyboard:Default::default()};
    let local=Router::new().route("/favicon.svg",get(favicon)).route("/",get(||async{Html(include_str!("../web/desktop.html"))})).route("/qr",get(qr)).route("/status",get(status)).route("/pin",post(change_pin)).route("/arm",axum::routing::post(arm)).route("/enter",axum::routing::post(enter)).with_state(s.clone()).layer(axum::middleware::from_fn(local_guard));
    let setup=Router::new().route("/favicon.svg",get(favicon)).route("/",get(||async{Html(include_str!("../web/setup.html"))})).route("/ca.crt",get(ca_download));
    let remote=Router::new().route("/favicon.svg",get(favicon)).route("/",get(||async{Html(include_str!("../web/mobile.html"))})).route("/ca.crt",get(ca_download)).route("/setup",get(||async{Html(include_str!("../web/setup.html"))})).route("/ws",get(ws)).route("/login",post(login)).with_state(s);
    let tls=match axum_server::tls_rustls::RustlsConfig::from_pem_file("certificates/cert.pem","certificates/key.pem").await { Ok(v)=>v,Err(e)=>{tracing::error!(error=%e,"TLS initialization failed");return Err(e.into())} };
    let listener=tokio::net::TcpListener::bind("127.0.0.1:8765").await.map_err(|e|{tracing::error!(error=%e,"Local bind failed");e})?;
    let https_listener=std::net::TcpListener::bind("0.0.0.0:8443")?;
    https_listener.set_nonblocking(true)?;
    let setup_listener=tokio::net::TcpListener::bind("0.0.0.0:8080").await?;
    let _=ready.send(());
    println!("Painel: http://127.0.0.1:8765 | Scanner: HTTPS porta 8443");
    tracing::info!("Starting ScanLink");
    tokio::select! { r=axum::serve(setup_listener,setup)=>{r?;}, r=axum::serve(listener,local)=>{if let Err(e)=r {tracing::error!(error=%e,"Local server failed");return Err(e.into())}}, r=axum_server::from_tcp_rustls(https_listener,tls).serve(remote.into_make_service())=>{if let Err(e)=r {tracing::error!(error=%e,"HTTPS server failed");return Err(e.into())}}, _=&mut stop=>{tracing::info!("Shutdown requested");} }
    Ok(())
}

async fn ca_download() -> impl IntoResponse {
    match tokio::fs::read("certificates/ca.pem").await {
        Ok(data)=>{tracing::info!("Public CA downloaded"); ([(axum::http::header::CONTENT_TYPE,"application/x-x509-ca-cert"),(axum::http::header::CONTENT_DISPOSITION,"attachment; filename=ScanLink-CA.crt")],data).into_response()},
        Err(e)=>{tracing::error!(error=%e,"CA download failed");axum::http::StatusCode::INTERNAL_SERVER_ERROR.into_response()}
    }
}
async fn qr(axum::extract::Query(q): axum::extract::Query<std::collections::HashMap<String,String>>) -> impl IntoResponse {
    let Some(ip)=q.get("ip").and_then(|v|v.parse::<std::net::Ipv4Addr>().ok()) else {return axum::http::StatusCode::BAD_REQUEST.into_response()};
    match qrcode::QrCode::new(format!("http://{ip}:8080/")) {Ok(c)=>([(axum::http::header::CONTENT_TYPE,"image/svg+xml")],c.render::<qrcode::render::svg::Color>().min_dimensions(200,200).build()).into_response(),Err(_)=>axum::http::StatusCode::BAD_REQUEST.into_response()}
}
fn prepare() -> Result<(tracing_appender::non_blocking::WorkerGuard,std::fs::File), Box<dyn std::error::Error>> {
    let base=if cfg!(windows) {std::path::PathBuf::from(std::env::var_os("LOCALAPPDATA").ok_or("LOCALAPPDATA missing")?).join("ScanLink")} else {std::path::PathBuf::from(std::env::var_os("HOME").ok_or("HOME missing")?).join(".local/share/scanlink")};
    std::fs::create_dir_all(&base)?;
    let lock=std::fs::OpenOptions::new().create(true).read(true).write(true).open(base.join("instance.lock"))?;
    fs2::FileExt::try_lock_exclusive(&lock).map_err(|_|"ScanLink já está em execução")?;
    std::env::set_current_dir(&base)?;
    std::fs::create_dir_all("logs")?;
    let (writer,guard)=tracing_appender::non_blocking(tracing_appender::rolling::never("logs","scanlink.log"));
    tracing_subscriber::fmt().with_ansi(false).with_writer(writer).init();
    tracing::info!(directory=%base.display(),"ScanLink data directory");
    std::panic::set_hook(Box::new(|p| tracing::error!("Panic: {p}")));
    Ok((guard,lock))
}
#[cfg(not(windows))]
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let _guard=prepare()?;
    let (ready,_rx)=std::sync::mpsc::channel();
    let (stop,rx)=tokio::sync::oneshot::channel();
    tokio::spawn(async move { let _=tokio::signal::ctrl_c().await; let _=stop.send(()); });
    let result=server(ready,rx).await;
    if let Err(ref e)=result { tracing::error!(error=%e,"Server failed"); }
    result
}
#[cfg(windows)]
mod windows_tray;
#[cfg(windows)]
fn main() { windows_tray::run(); }

async fn favicon() -> impl IntoResponse {
    ([("content-type", "image/svg+xml")], include_str!("../assets/icon.svg"))
}
