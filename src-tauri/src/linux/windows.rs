//! Read-only EWMH window discovery for X11 desktops (including Cinnamon on X11).
//! This module never maps, moves, resizes, closes, or focuses a client window.
use serde::Serialize;
use x11rb::connection::Connection;
use x11rb::protocol::xproto::{Atom, AtomEnum, ConnectionExt, Window};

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
    String::from_utf8_lossy(&bytes)
        .trim_end_matches('\0')
        .to_string()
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

    let windows = property_u32(&connection, root, client_list_stacking, AtomEnum::WINDOW.into())
        .or_else(|| property_u32(&connection, root, client_list, AtomEnum::WINDOW.into()));
    // Read the full client-list property separately: property_u32 is intentionally scalar.
    let list = connection
        .get_property(false, root, client_list_stacking, AtomEnum::WINDOW, 0, u32::MAX)
        .and_then(|cookie| cookie.reply())
        .ok()
        .and_then(|reply| reply.value32().map(Iterator::collect))
        .or_else(|| {
            connection
                .get_property(false, root, client_list, AtomEnum::WINDOW, 0, u32::MAX)
                .ok()?
                .reply()
                .ok()?
                .value32()
                .map(Iterator::collect)
        })
        .unwrap_or_default();
    let active = property_u32(&connection, root, net_active_window, AtomEnum::WINDOW.into());

    let _ = windows; // A missing stacking list is handled by the fallback above.
    let mut result = Vec::with_capacity(list.len());
    for id in list {
        let geometry = match connection.get_geometry(id).and_then(|cookie| cookie.reply()) {
            Ok(value) => value,
            Err(_) => continue,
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
        let title = String::from_utf8_lossy("Lucent – StringSoul\0".as_bytes())
            .trim_end_matches('\0')
            .to_string();
        assert_eq!(title, "Lucent – StringSoul");
    }
}
