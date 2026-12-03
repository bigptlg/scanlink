use std::{sync::mpsc, time::{Duration, Instant}};
use tao::event_loop::{ControlFlow, EventLoop};
use tray_icon::{TrayIconBuilder, Icon, menu::{Menu, MenuItem, MenuEvent}};

#[link(name="user32")]
extern "system" { fn MessageBoxW(hwnd: isize, text: *const u16, caption: *const u16, kind: u32) -> i32; }
fn popup(message: &str, error: bool) {
    let text: Vec<u16> = message.encode_utf16().chain(Some(0)).collect();
    let title: Vec<u16> = "ScanLink".encode_utf16().chain(Some(0)).collect();
    unsafe { MessageBoxW(0,text.as_ptr(),title.as_ptr(),if error {0x10} else {0x40}); }
}
fn icon() -> Icon {
    Icon::from_rgba(include_bytes!("../assets/tray.rgba").to_vec(), 32, 32).expect("valid ScanLink icon")
}
fn open_path(path: &str) { if let Err(e)=open::that(path) { tracing::error!(error=%e,"Open failed"); popup(&format!("Não foi possível abrir: {e}"),true); } }
pub fn run() {
    let guard=match super::prepare() { Ok(g)=>g,Err(e)=>{popup(&format!("Falha ao preparar ScanLink: {e}"),true);return;} };
    let event_loop=EventLoop::new();
    let menu=Menu::new();
    let settings=MenuItem::new("Definições",true,None);
    let logs=MenuItem::new("Consultar logs",true,None);
    let exit=MenuItem::new("Sair do ScanLink",true,None);
    if let Err(e)=menu.append_items(&[&settings,&logs,&exit]) { tracing::error!(error=%e,"Tray menu failed");popup(&e.to_string(),true);return; }
    let tray=match TrayIconBuilder::new().with_menu(Box::new(menu)).with_tooltip("ScanLink — a iniciar").with_icon(icon()).build() { Ok(t)=>t,Err(e)=>{tracing::error!(error=%e,"Tray failed");popup(&e.to_string(),true);return;} };
    let (ready,ready_rx)=mpsc::channel();
    let (done,done_rx)=mpsc::channel();
    let (stop,stop_rx)=tokio::sync::oneshot::channel();
    let mut stop=Some(stop);
    let mut worker=Some(std::thread::spawn(move || {
        let result=match tokio::runtime::Runtime::new() { Ok(rt)=>rt.block_on(super::server(ready,stop_rx)).map_err(|e|e.to_string()),Err(e)=>Err(e.to_string()) };
        if let Err(ref e)=result { tracing::error!(error=%e,"Server failed"); }
        let _=done.send(result);
    }));
    let mut started=false;
    let mut guard=Some(guard);
    event_loop.run(move |_,_,flow| {
        *flow=ControlFlow::WaitUntil(Instant::now()+Duration::from_millis(100));
        let mut quit=false;
        if let Ok(result)=done_rx.try_recv() {
            if let Err(e)=result { popup(&format!("ScanLink não conseguiu continuar: {e}\nConsulta logs/scanlink.log."),true); }
            quit=true;
        }
        if !quit && !started && ready_rx.try_recv().is_ok() {
            started=true;
            let _=tray.set_tooltip(Some("ScanLink — servidor activo"));
            popup("ScanLink está em execução.\nAbre as Definições ou encerra a aplicação através do ícone na área de notificação.",false);
        }
        while let Ok(event)=MenuEvent::receiver().try_recv() {
            if event.id()==settings.id() { if started {open_path("http://127.0.0.1:8765");} else {popup("O servidor ainda está a iniciar.",false);} }
            else if event.id()==logs.id() { open_path("logs/scanlink.log"); }
            else if event.id()==exit.id() { quit=true; }
        }
        if quit {
            if let Some(s)=stop.take() {let _=s.send(());}
            if let Some(w)=worker.take() {let _=w.join();}
            tracing::info!("ScanLink closed");
            drop(guard.take());
            *flow=ControlFlow::Exit;
        }
    });
}
