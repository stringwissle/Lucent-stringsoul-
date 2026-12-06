//! EWMH window discovery and window-manager requests for X11 desktops (including Cinnamon on X11).
//! All window state changes are requested through the window manager; Lucent does not kill client processes.
use serde::Serialize;
use x11rb::connection::Connection;
use x11rb::protocol::xproto::{Atom, AtomEnum, ClientMessageEvent, ConnectionExt, EventMask, Window};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LinuxWindow {
    pub id: u32,
    pub title: String,
    pub process_id: Option<u32>,
    pub x: i16,
    pub y: i16,
    pub width: u16,
    pub height: u16,
    pub active: bool,
}

fn atom<C: Connection>(connection: &C, name: &[u8]) -> Result<Atom, String> {
    connection
        .intern_atom(false, name)
        .map_err(|e| format!("request X11 atom: {e}"))?
        .reply()
        .map(|reply| reply.atom)
        .map_err(|e| format!("read X11 atom: {e}"))
}

fn property<C: Connection>(
    connection: &C,
    window: Window,
    property: Atom,
    property_type: Atom,
) -> Option<Vec<u8>> {
    connection
        .get_property(false, window, property, property_type, 0, 4096)
        .ok()?
        .reply()
        .ok()
        .map(|reply| reply.value)
}

fn property_u32<C: Connection>(
    connection: &C,
    window: Window,
    property: Atom,
    property_type: Atom,
) -> Option<u32> {
    let reply = connection
        .get_property(false, window, property, property_type, 0, 1)
        .ok()?
        .reply()
        .ok()?;
    reply.value32()?.next()
}

fn window_title<C: Connection>(
    connection: &C,
    window: Window,
    net_wm_name: Atom,
    utf8_string: Atom,
    wm_name: Atom,
) -> String {
    let bytes = property(connection, window, net_wm_name, utf8_string)
        .filter(|value| !value.is_empty())
        .or_else(|| property(connection, window, wm_name, AtomEnum::STRING.into()))
        .unwrap_or_default();
    decode_x11_text(&bytes)
}

fn decode_x11_text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).trim_end_matches('\0').to_string()
}

fn send_ewmh_request(window: Window, message_name: &[u8], data: [u32; 5]) -> Result<(), String> {
    let (connection, screen_number) =
        x11rb::connect(None).map_err(|e| format!("connect to X11 display: {e}"))?;
    let root = connection
        .setup()
        .roots
        .get(screen_number)
        .ok_or_else(|| "X11 screen index is unavailable".to_string())?
        .root;
    let message = atom(&connection, message_name)?;
    let event = ClientMessageEvent::new(32, window, message, data);
    connection
        .send_event(
            false,
            root,
            EventMask::SUBSTRUCTURE_REDIRECT | EventMask::SUBSTRUCTURE_NOTIFY,
            event,
        )
        .map_err(|e| format!("send X11 window-manager request: {e}"))?
        .check()
        .map_err(|e| format!("window manager rejected X11 request: {e}"))?;
    connection.flush().map_err(|e| format!("flush X11 request: {e}"))
}

/// Ask the window manager to activate a window. The window manager retains policy control.
pub fn activate_window(window: u32) -> Result<(), String> {
    send_ewmh_request(
        window,
        b"_NET_ACTIVE_WINDOW",
        [2, x11rb::CURRENT_TIME, 0, 0, 0],
    )
}

/// Minimize or toggle maximization using the X11 window manager.
pub fn app_window_command(window: u32, action: &str) -> Result<(), String> {
    let (connection, screen_number) =
        x11rb::connect(None).map_err(|e| format!("connect to X11 display: {e}"))?;
    match action {
        "minimize" => {
            // ICCCM WM_CHANGE_STATE with IconicState (3) is the portable
            // request understood by X11 window managers such as Muffin.
            let root = connection.setup().roots.get(screen_number)
                .ok_or_else(|| "X11 screen index is unavailable".to_string())?.root;
            let message = atom(&connection, b"WM_CHANGE_STATE")?;
            let event = ClientMessageEvent::new(32, window, message, [3, 0, 0, 0, 0]);
            connection.send_event(
                false, root,
                EventMask::SUBSTRUCTURE_REDIRECT | EventMask::SUBSTRUCTURE_NOTIFY,
                event,
            ).map_err(|e| format!("send X11 minimize request: {e}"))?
                .check().map_err(|e| format!("window manager rejected minimize request: {e}"))?;
            connection.flush().map_err(|e| format!("flush X11 request: {e}"))
        }
        "maximize" => {
            let state = atom(&connection, b"_NET_WM_STATE")?;
            let vertical = atom(&connection, b"_NET_WM_STATE_MAXIMIZED_VERT")?;
            let horizontal = atom(&connection, b"_NET_WM_STATE_MAXIMIZED_HORZ")?;
            let current = connection.get_property(false, window, state, AtomEnum::ATOM, 0, 64)
                .map_err(|e| format!("read X11 window state: {e}"))?
                .reply()
                .map_err(|e| format!("read X11 window state: {e}"))?
                .value32()
                .map(|v| v.collect::<Vec<_>>())
                .unwrap_or_default();
            let maximized = current.contains(&vertical) && current.contains(&horizontal);
            let root = connection.setup().roots.get(screen_number)
                .ok_or_else(|| "X11 screen index is unavailable".to_string())?.root;
            let message = atom(&connection, b"_NET_WM_STATE")?;
            let event = ClientMessageEvent::new(
                32, window, message,
                [if maximized { 0 } else { 1 }, vertical, horizontal, 1, 0],
            );
            connection.send_event(
                false, root,
                EventMask::SUBSTRUCTURE_REDIRECT | EventMask::SUBSTRUCTURE_NOTIFY,
                event,
            ).map_err(|e| format!("send X11 maximize request: {e}"))?
                .check().map_err(|e| format!("window manager rejected maximize request: {e}"))?;
            connection.flush().map_err(|e| format!("flush X11 request: {e}"))
        }
        _ => Err(format!("unsupported Linux window action: {action}")),
    }
}

/// Ask the window manager to close a window gracefully (not force-kill its process).
pub fn request_close_window(window: u32) -> Result<(), String> {
    send_ewmh_request(
        window,
        b"_NET_CLOSE_WINDOW",
        [x11rb::CURRENT_TIME, 2, 0, 0, 0],
    )
}

/// List EWMH-managed top-level windows in stacking order. Unsupported/non-EWMH
/// windows are skipped rather than making the entire query fail.
pub fn list_windows() -> Result<Vec<LinuxWindow>, String> {
    let (connection, screen_number) =
        x11rb::connect(None).map_err(|e| format!("connect to X11 display: {e}"))?;
    let screen = connection
        .setup()
        .roots
        .get(screen_number)
        .ok_or_else(|| "X11 screen index is unavailable".to_string())?;
    let root = screen.root;

    let client_list_stacking = atom(&connection, b"_NET_CLIENT_LIST_STACKING")?;
    let client_list = atom(&connection, b"_NET_CLIENT_LIST")?;
    let net_wm_name = atom(&connection, b"_NET_WM_NAME")?;
    let utf8_string = atom(&connection, b"UTF8_STRING")?;
    let wm_name = atom(&connection, b"WM_NAME")?;
    let net_wm_pid = atom(&connection, b"_NET_WM_PID")?;
    let net_active_window = atom(&connection, b"_NET_ACTIVE_WINDOW")?;

    // Read the full client-list property; EWMH stores an array of X11 window IDs.
    let list = connection
        .get_property(false, root, client_list_stacking, AtomEnum::WINDOW, 0, u32::MAX)
        .ok()
        .and_then(|cookie| cookie.reply().ok())
        .and_then(|reply| reply.value32().map(|values| values.collect::<Vec<_>>()))
        .filter(|values| !values.is_empty())
        .or_else(|| {
            connection
                .get_property(false, root, client_list, AtomEnum::WINDOW, 0, u32::MAX)
                .ok()?
                .reply()
                .ok()?
                .value32()
                .map(|values| values.collect::<Vec<_>>())
        })
        .unwrap_or_default();
    let active = property_u32(&connection, root, net_active_window, AtomEnum::WINDOW.into());

    let mut result = Vec::with_capacity(list.len());
    for id in list {
        let geometry = match connection.get_geometry(id).ok().and_then(|cookie| cookie.reply().ok()) {
            Some(value) => value,
            None => continue,
        };
        let title = window_title(&connection, id, net_wm_name, utf8_string, wm_name);
        let process_id = property_u32(&connection, id, net_wm_pid, AtomEnum::CARDINAL.into());
        result.push(LinuxWindow {
            id,
            title,
            process_id,
            x: geometry.x,
            y: geometry.y,
            width: geometry.width,
            height: geometry.height,
            active: active == Some(id),
        });
    }
    Ok(result)
}

#[cfg(test)]
mod tests {
    #[test]
    fn title_decoder_handles_utf8_and_nul_termination() {
        let title = super::decode_x11_text("Lucent – StringSoul\0".as_bytes());
        assert_eq!(title, "Lucent – StringSoul");
    }
}
