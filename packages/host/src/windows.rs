//! The platform windows: opens, updates and closes them to match the tree's window specs, and applies the app-wide theme.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::rc::Rc;

use gpui_kit::component::theme::{Theme, ThemeConfig, ThemeMode, ThemeRegistry};
use gpui_kit::*;

use crate::Session;
use crate::protocol::{CustomThemes, HostMessage, WindowId as ClientWindowId, WindowTheme};
use crate::render::RootView;
use crate::transport;
use crate::tree::{ThemeSpec, WindowRequest, WindowSpec};

const DEFAULT_SIZE: (f32, f32) = (800., 600.);

/// A window the host opened, with the spec last applied to it.
struct OpenWindow {
    handle: AnyWindowHandle,
    applied: WindowSpec,
}

/// Open windows and the theme last applied, shared by `sync_windows` and `window_closed`.
#[derive(Default)]
pub struct Windows {
    open: BTreeMap<ClientWindowId, OpenWindow>,
    /// Windows `sync_windows` is waiting for: closing the last open one meanwhile does not quit.
    opening: usize,
    theme: ThemeSpec,
}

impl Windows {
    /// The platform window of an open client window.
    pub fn handle(&self, id: ClientWindowId) -> Option<AnyWindowHandle> {
        self.open.get(&id).map(|window| window.handle)
    }
}

/// Applies a commit to the platform windows: the theme, then opens, updates and closes windows.
/// Opening is asynchronous in GPUI; the caller's message loop awaits it here, so no later
/// commit, request or `notify` reaches a window the client opened before its handle exists.
pub async fn sync_windows(
    session: &Entity<Session>,
    windows: &RefCell<Windows>,
    cx: &mut AsyncApp,
) {
    let (opening, requests) = cx.update(|cx| start_sync(session, windows, cx));
    for (id, spec, task) in opening {
        let result = task.await;
        let mut windows = windows.borrow_mut();
        windows.opening -= 1;
        match result {
            Ok((handle, _)) => {
                windows.open.insert(
                    id,
                    OpenWindow {
                        handle,
                        applied: spec,
                    },
                );
            }
            Err(err) => log::error!("failed to open window {id}: {err:#}"),
        }
    }
    cx.update(|cx| apply_requests(windows, requests, cx));
}

type Opening = (
    ClientWindowId,
    WindowSpec,
    Task<Result<(AnyWindowHandle, Entity<RootView>)>>,
);

/// The synchronous part of `sync_windows`: everything but waiting for new windows and the requests.
fn start_sync(
    session: &Entity<Session>,
    windows: &RefCell<Windows>,
    cx: &mut App,
) -> (Vec<Opening>, Vec<(ClientWindowId, WindowRequest)>) {
    let (specs, theme) = {
        let tree = &session.read(cx).tree;
        (tree.windows().clone(), tree.theme().clone())
    };
    // Applied before opening windows too, so none flashes the wrong theme.
    let applied_theme = std::mem::replace(&mut windows.borrow_mut().theme, theme.clone());
    apply_theme(&theme, &applied_theme, cx);

    // Closed by the client: dropped from `open` first, so `window_closed` does not report them.
    let closed: Vec<OpenWindow> = {
        let mut windows = windows.borrow_mut();
        let gone: Vec<ClientWindowId> = windows
            .open
            .keys()
            .filter(|id| !specs.contains_key(id))
            .copied()
            .collect();
        gone.iter()
            .filter_map(|id| windows.open.remove(id))
            .collect()
    };
    for window in closed {
        let _ = window
            .handle
            .update(cx, |_, window, _| window.remove_window());
    }

    // `minimized` and `visible` are actions (PROTOCOL.md section 3): applied after opening or
    // updating the window, so `{"minimized":true}` works in the same commit that opens it.
    let requests = session.update(cx, |session, _| session.tree.take_window_requests());

    let mut opening = Vec::new();
    for (id, spec) in specs {
        let opened = windows
            .borrow()
            .open
            .get(&id)
            .map(|window| (window.handle, window.applied.clone()));
        match opened {
            None if spec.root.is_some() => {
                let task = open_window(session, id, &spec, cx);
                windows.borrow_mut().opening += 1;
                opening.push((id, spec, task));
            }
            None => {}
            Some((handle, applied)) if applied != spec => {
                update_window(handle, &applied, &spec, cx);
                if let Some(window) = windows.borrow_mut().open.get_mut(&id) {
                    window.applied = spec;
                }
            }
            Some(_) => {}
        }
    }
    (opening, requests)
}

fn apply_requests(
    windows: &RefCell<Windows>,
    requests: Vec<(ClientWindowId, WindowRequest)>,
    cx: &mut App,
) {
    for (id, request) in requests {
        let name = match request {
            WindowRequest::Minimized(_) => "minimized",
            WindowRequest::Visible(_) => "visible",
        };
        let Some(handle) = windows.borrow().open.get(&id).map(|window| window.handle) else {
            log::warn!("'{name}' for window {id}, which is not open; ignored");
            continue;
        };
        let result = handle.update(cx, |_, window, _| match request {
            WindowRequest::Minimized(true) => window.minimize_window(),
            WindowRequest::Visible(false) => show_window(window, false),
            // Restores a minimized window and brings it to the front.
            WindowRequest::Minimized(false) => window.activate_window(),
            WindowRequest::Visible(true) => {
                show_window(window, true);
                window.activate_window();
            }
        });
        if let Err(err) = result {
            log::warn!("failed to apply '{name}' to window {id}: {err:#}");
        }
    }
}

/// Hides the window, taskbar button and Alt+Tab entry included, or shows it again. GPUI has no
/// per-window hide (and `App::hide` does nothing on Windows), so this goes to the HWND.
#[cfg(windows)]
fn show_window(window: &Window, visible: bool) {
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    #[link(name = "user32")]
    unsafe extern "system" {
        fn ShowWindowAsync(hwnd: isize, command: i32) -> i32;
    }
    const SW_HIDE: i32 = 0;
    const SW_SHOW: i32 = 5;
    if let Ok(handle) = HasWindowHandle::window_handle(window)
        && let RawWindowHandle::Win32(handle) = handle.as_raw()
    {
        // Async: a synchronous ShowWindow runs GPUI's window procedure while the App is borrowed
        // here ("RefCell already borrowed", #12); this posts it to the message loop instead.
        // SAFETY: the HWND belongs to this open GPUI window.
        unsafe { ShowWindowAsync(handle.hwnd.get(), if visible { SW_SHOW } else { SW_HIDE }) };
    }
}

#[cfg(not(windows))]
fn show_window(_: &Window, _: bool) {
    log::warn!("'visible' only works on Windows; ignored");
}

/// Whether the window is minimized, which GPUI does not tell: Windows parks it at -32000 then,
/// and the restore rect it reports meanwhile is not where the window is (#14).
#[cfg(windows)]
pub fn is_minimized(window: &Window) -> bool {
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    #[link(name = "user32")]
    unsafe extern "system" {
        fn IsIconic(hwnd: isize) -> i32;
    }
    match HasWindowHandle::window_handle(window).map(|handle| handle.as_raw()) {
        // SAFETY: the HWND belongs to this open GPUI window.
        Ok(RawWindowHandle::Win32(handle)) => unsafe { IsIconic(handle.hwnd.get()) != 0 },
        _ => false,
    }
}

#[cfg(not(windows))]
pub fn is_minimized(_: &Window) -> bool {
    false
}

/// The user closed a platform window: report it, forget it, and quit after the last one unless there is a tray.
pub fn window_closed(
    session: &Entity<Session>,
    windows: &RefCell<Windows>,
    closed: WindowId,
    cx: &mut App,
) {
    let (id, last) = {
        let mut windows = windows.borrow_mut();
        // Not found: the client closed it with `closeWindow`.
        let Some(id) = windows
            .open
            .iter()
            .find(|(_, window)| window.handle.window_id() == closed)
            .map(|(&id, _)| id)
        else {
            return;
        };
        windows.open.remove(&id);
        (id, windows.open.is_empty() && windows.opening == 0)
    };
    let tray = session.update(cx, |session, _| {
        session.tree.close_window(id);
        session.tree.tray().is_some()
    });
    transport::send(&HostMessage::WindowClosed { id });
    if last && !tray {
        cx.quit();
    }
}

fn size_of(spec: &WindowSpec) -> Size<Pixels> {
    size(
        px(spec.width.unwrap_or(DEFAULT_SIZE.0)),
        px(spec.height.unwrap_or(DEFAULT_SIZE.1)),
    )
}

/// Where the window opens: at `x`/`y` when either was given, centered otherwise.
fn bounds_of(spec: &WindowSpec, cx: &mut App) -> WindowBounds {
    let size = size_of(spec);
    match (spec.x, spec.y) {
        (None, None) => WindowBounds::centered(None, size, cx),
        (x, y) => WindowBounds::Windowed(Bounds {
            origin: point(px(x.unwrap_or(0.0)), px(y.unwrap_or(0.0))),
            size,
        }),
    }
}

/// `minWidth`/`minHeight`; a missing one leaves that axis unconstrained.
fn min_size_of(spec: &WindowSpec) -> Option<Size<Pixels>> {
    match (spec.min_width, spec.min_height) {
        (None, None) => None,
        (width, height) => Some(size(px(width.unwrap_or(0.0)), px(height.unwrap_or(0.0)))),
    }
}

fn open_window(
    session: &Entity<Session>,
    id: ClientWindowId,
    spec: &WindowSpec,
    cx: &mut App,
) -> Task<Result<(AnyWindowHandle, Entity<RootView>)>> {
    let options = WindowOptions {
        window_bounds: Some(bounds_of(spec, cx)),
        window_min_size: min_size_of(spec),
        titlebar: Some(TitlebarOptions {
            title: Some(spec.title.clone().unwrap_or_default().into()),
            // Hides the system title bar; the window keeps its resize borders, shadow and taskbar title.
            appears_transparent: spec.frameless.unwrap_or(false),
            ..Default::default()
        }),
        // macOS: the host's `drag` areas move the window, so AppKit must not handle their double click too.
        app_owns_titlebar_drag: spec.frameless.unwrap_or(false),
        // Linux: no system frame either; `Root` draws the resize borders.
        window_decorations: spec
            .frameless
            .unwrap_or(false)
            .then_some(WindowDecorations::Client),
        ..Default::default()
    };
    let session = session.clone();
    gpui_kit::open_window(options, cx, move |window, cx| {
        cx.new(|cx| RootView::new(session, id, window, cx))
    })
}

/// Only touches what changed, so a user resize is not undone by a title update.
fn update_window(handle: AnyWindowHandle, applied: &WindowSpec, spec: &WindowSpec, cx: &mut App) {
    if spec.frameless.unwrap_or(false) != applied.frameless.unwrap_or(false) {
        log::warn!("'frameless' only applies when the window opens; ignored");
    }
    if (spec.x, spec.y) != (applied.x, applied.y) {
        log::warn!("'x'/'y' only apply when the window opens; ignored");
    }
    if (spec.min_width, spec.min_height) != (applied.min_width, applied.min_height) {
        log::warn!("'minWidth'/'minHeight' only apply when the window opens; ignored");
    }
    let result = handle.update(cx, |_, window, _| {
        if spec.title != applied.title {
            window.set_window_title(spec.title.as_deref().unwrap_or(""));
        }
        if (spec.width, spec.height) != (applied.width, applied.height) {
            window.resize(size_of(spec));
        }
    });
    if let Err(err) = result {
        log::warn!("failed to update window: {err:#}");
    }
}

fn apply_theme(spec: &ThemeSpec, applied: &ThemeSpec, cx: &mut App) {
    let mode_changed = spec.theme.is_some() && spec.theme != applied.theme;
    let set_changed = spec.theme_set.is_some() && spec.theme_set != applied.theme_set;
    if let Some(CustomThemes(set)) = spec.theme_set.as_ref().filter(|_| set_changed) {
        // A mode the set does not define keeps the default theme.
        let pick = |mode: ThemeMode, default: &Rc<ThemeConfig>| {
            set.themes
                .iter()
                .find(|config| config.mode == mode)
                .map_or_else(|| default.clone(), |config| Rc::new(config.clone()))
        };
        let registry = ThemeRegistry::global(cx);
        let light = pick(ThemeMode::Light, registry.default_light_theme());
        let dark = pick(ThemeMode::Dark, registry.default_dark_theme());
        let theme = Theme::global_mut(cx);
        theme.light_theme = light;
        theme.dark_theme = dark;
    }
    if mode_changed || set_changed {
        let mode = match spec.theme.unwrap_or(WindowTheme::Light) {
            WindowTheme::Light => ThemeMode::Light,
            WindowTheme::Dark => ThemeMode::Dark,
        };
        // A theme file only sets these when it defines them; reset them so none leaks from the previous theme.
        let defaults = Theme::default();
        let theme = Theme::global_mut(cx);
        theme.font_size = defaults.font_size;
        theme.font_family = defaults.font_family;
        theme.mono_font_size = defaults.mono_font_size;
        theme.mono_font_family = defaults.mono_font_family;
        theme.radius = defaults.radius;
        theme.radius_lg = defaults.radius_lg;
        theme.shadow = defaults.shadow;
        // Also reloads the mode's theme, so a new set applies even when the mode is unchanged; every window repaints.
        Theme::change(mode, None, cx);
    }
}
