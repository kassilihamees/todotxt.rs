use eframe::egui::{Context, ViewportCommand};
use global_hotkey::{
    GlobalHotKeyEvent, GlobalHotKeyManager, HotKeyState,
    hotkey::{Code, HotKey, Modifiers},
};
use ksni::blocking::{Handle, TrayMethods};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use std::sync::mpsc::{self, Receiver, Sender};

#[derive(Clone, Copy)]
enum Event {
    Toggle,
    Exit,
    WatcherOnline,
    WatcherOffline,
}

struct Tray {
    events: Sender<Event>,
    ctx: Context,
}

impl Tray {
    fn send(&self, event: Event) {
        let _ = self.events.send(event);
        self.ctx.request_repaint();
    }
}

impl ksni::Tray for Tray {
    fn id(&self) -> String {
        "todotxt-rs".into()
    }

    fn title(&self) -> String {
        "todotxt.rs".into()
    }

    fn icon_pixmap(&self) -> Vec<ksni::Icon> {
        let Ok(icon) = eframe::icon_data::from_png_bytes(include_bytes!("../assets/todotxt.png"))
        else {
            return Vec::new();
        };
        let mut data = icon.rgba;
        for pixel in data.as_chunks_mut::<4>().0 {
            pixel.rotate_right(1);
        }
        vec![ksni::Icon {
            width: icon.width as i32,
            height: icon.height as i32,
            data,
        }]
    }

    fn activate(&mut self, _: i32, _: i32) {
        self.send(Event::Toggle);
    }

    fn menu(&self) -> Vec<ksni::MenuItem<Self>> {
        [("Hide / Restore", Event::Toggle), ("Exit", Event::Exit)]
            .into_iter()
            .map(|(label, event)| {
                ksni::menu::StandardItem {
                    label: label.into(),
                    activate: Box::new(move |tray: &mut Self| tray.send(event)),
                    ..Default::default()
                }
                .into()
            })
            .collect()
    }

    fn watcher_online(&self) {
        self.send(Event::WatcherOnline);
    }

    fn watcher_offline(&self, _: ksni::OfflineReason) -> bool {
        self.send(Event::WatcherOffline);
        true
    }
}

#[derive(Default)]
pub struct Integration {
    tray: Option<Handle<Tray>>,
    events: Option<Receiver<Event>>,
    hotkey: Option<(GlobalHotKeyManager, HotKey)>,
    online: bool,
    hidden: bool,
    exiting: bool,
    pub x11: bool,
}

impl Integration {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let x11 = cc.window_handle().is_ok_and(|handle| {
            matches!(
                handle.as_raw(),
                RawWindowHandle::Xlib(_) | RawWindowHandle::Xcb(_)
            )
        });
        Self {
            tray: None,
            events: None,
            hotkey: None,
            online: false,
            hidden: false,
            exiting: false,
            x11,
        }
    }

    pub fn configure(&mut self, ctx: &Context, enabled: bool) -> Result<(), String> {
        if !enabled {
            if self.hidden {
                self.restore(ctx);
            }
            let x11 = self.x11;
            *self = Self::default();
            self.x11 = x11;
            return Ok(());
        }
        if !self.x11 {
            return Ok(());
        }
        if self.tray.as_ref().is_some_and(|tray| !tray.is_closed()) {
            return Ok(());
        }
        let (sender, receiver) = mpsc::channel();
        let tray = Tray {
            events: sender,
            ctx: ctx.clone(),
        };
        self.tray = Some(tray.spawn().map_err(|error| {
            format!("The desktop tray is unavailable. The window will stay accessible. {error}")
        })?);
        self.events = Some(receiver);
        self.online = true;
        // A forced XWayland window can hide, but cannot grab a session-wide shortcut.
        let wayland_session = std::env::var("XDG_SESSION_TYPE")
            .is_ok_and(|session| session == "wayland")
            || std::env::var_os("WAYLAND_DISPLAY").is_some_and(|display| !display.is_empty());
        if !wayland_session && self.hotkey.is_none() {
            let hotkey = HotKey::new(Some(Modifiers::CONTROL | Modifiers::ALT), Code::KeyM);
            let manager = GlobalHotKeyManager::new().map_err(shortcut_error)?;
            manager.register(hotkey).map_err(shortcut_error)?;
            self.hotkey = Some((manager, hotkey));
        }
        Ok(())
    }

    pub fn tick(&mut self, ctx: &Context, minimize_on_close: bool) {
        if self.tray.as_ref().is_some_and(Handle::is_closed) {
            self.online = false;
            self.tray = None;
            self.hotkey = None;
            self.restore(ctx);
        }
        while let Some(event) = self
            .events
            .as_ref()
            .and_then(|events| events.try_recv().ok())
        {
            match event {
                Event::Toggle => self.toggle(ctx),
                Event::Exit => {
                    self.exit(ctx);
                    return;
                }
                Event::WatcherOnline => self.online = true,
                Event::WatcherOffline => {
                    self.online = false;
                    self.restore(ctx);
                }
            }
        }
        if let Some((_, hotkey)) = &self.hotkey {
            let id = hotkey.id();
            while let Ok(event) = GlobalHotKeyEvent::receiver().try_recv() {
                if event.id == id && event.state == HotKeyState::Pressed {
                    self.toggle(ctx);
                }
            }
            ctx.request_repaint_after(std::time::Duration::from_millis(100));
        }
        if self.online
            && minimize_on_close
            && !self.exiting
            && ctx.input(|i| i.viewport().close_requested())
        {
            ctx.send_viewport_cmd(ViewportCommand::CancelClose);
            self.hide(ctx);
        }
    }

    pub fn exit(&mut self, ctx: &Context) {
        self.exiting = true;
        ctx.send_viewport_cmd(ViewportCommand::Close);
    }

    fn toggle(&mut self, ctx: &Context) {
        if self.hidden || ctx.input(|i| i.viewport().minimized == Some(true)) {
            self.restore(ctx);
        } else if self.online {
            self.hide(ctx);
        }
    }

    fn hide(&mut self, ctx: &Context) {
        self.hidden = true;
        ctx.send_viewport_cmd(ViewportCommand::Visible(false));
    }

    fn restore(&mut self, ctx: &Context) {
        self.hidden = false;
        ctx.send_viewport_cmd(ViewportCommand::Visible(true));
        ctx.send_viewport_cmd(ViewportCommand::Minimized(false));
        ctx.send_viewport_cmd(ViewportCommand::Focus);
    }
}

impl Drop for Integration {
    fn drop(&mut self) {
        if let Some((manager, hotkey)) = &self.hotkey {
            let _ = manager.unregister(*hotkey);
        }
        if let Some(tray) = &self.tray {
            tray.shutdown();
        }
    }
}

fn shortcut_error(error: global_hotkey::Error) -> String {
    format!("Could not register Ctrl+Alt+M. The tray icon is still available. {error}")
}
