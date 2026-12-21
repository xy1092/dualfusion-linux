//! Gamescope's external overlay contract, also usable on composited X11.
use super::{Display, Frame, Result, ScreenAnchor, Size, pixels, position, wait_fd};
use std::{os::unix::net::UnixDatagram, time::Duration};
use x11rb::{
    connection::Connection,
    protocol::{
        Event,
        shape::{self, ConnectionExt as _},
        xproto::{self, *},
    },
    rust_connection::RustConnection,
    wrapper::ConnectionExt as _,
};

const OVERLAY: &[u8] = b"GAMESCOPE_EXTERNAL_OVERLAY";

pub fn has_atom() -> bool {
    // only_if_exists: detection itself must not create the Gamescope atom.
    x11rb::connect(None).ok().is_some_and(|(c, _)| {
        c.intern_atom(true, OVERLAY)
            .ok()
            .and_then(|cookie| cookie.reply().ok())
            .is_some_and(|r| r.atom != 0)
    })
}

pub struct Window {
    conn: RustConnection,
    id: xproto::Window,
    root: xproto::Window,
    screen: Size,
    gc: Gcontext,
    staging: Pixmap,
    geometry: Option<(Size, i32, i32)>,
}
impl Window {
    pub fn connect() -> Result<Self> {
        let (conn, screen_no) = x11rb::connect(None)?;
        let screen = &conn.setup().roots[screen_no];
        let root = screen.root;
        let size = Size(
            screen.width_in_pixels.into(),
            screen.height_in_pixels.into(),
        );
        let visual = screen
            .allowed_depths
            .iter()
            .filter(|d| d.depth == 32)
            .flat_map(|d| d.visuals.iter())
            .find(|v| {
                v.class == VisualClass::TRUE_COLOR
                    && (v.red_mask, v.green_mask, v.blue_mask) == (0xff0000, 0xff00, 0xff)
            })
            .ok_or("X11: no ARGB8888 TrueColor visual")?
            .visual_id;
        let shape = conn.shape_query_version()?.reply()?;
        if (shape.major_version, shape.minor_version) < (1, 1) {
            return Err("XShape input regions unavailable".into());
        }
        let map = conn.generate_id()?;
        let id = conn.generate_id()?;
        let gc = conn.generate_id()?;
        let staging = conn.generate_id()?;
        conn.create_colormap(ColormapAlloc::NONE, map, root, visual)?
            .check()?;
        let attrs = CreateWindowAux::new()
            .background_pixel(0)
            .border_pixel(0)
            .override_redirect(1)
            .colormap(map)
            .event_mask(EventMask::EXPOSURE);
        conn.create_window(
            32,
            id,
            root,
            0,
            0,
            1,
            1,
            0,
            WindowClass::INPUT_OUTPUT,
            visual,
            &attrs,
        )?
        .check()?;
        conn.change_window_attributes(
            root,
            &ChangeWindowAttributesAux::new().event_mask(EventMask::STRUCTURE_NOTIFY),
        )?
        .check()?;
        // Assemble split uploads off-window. One copy presents a complete
        // frame, avoiding partial strips when the compositor samples it.
        conn.create_pixmap(32, staging, id, Size::FULL.0 as u16, Size::FULL.1 as u16)?
            .check()?;
        conn.create_gc(gc, id, &CreateGCAux::new().graphics_exposures(0))?
            .check()?;
        conn.change_property8(
            PropMode::REPLACE,
            id,
            AtomEnum::WM_NAME,
            AtomEnum::STRING,
            b"DualFusion Overlay",
        )?;
        // ICCCM InputHint set, input=false. No WM_TAKE_FOCUS protocol.
        conn.change_property32(
            PropMode::REPLACE,
            id,
            AtomEnum::WM_HINTS,
            AtomEnum::WM_HINTS,
            &[1, 0, 0, 0, 0, 0, 0, 0, 0],
        )?;
        for (key, value) in [(OVERLAY, 1), (b"GAMESCOPE_FPS_LIMIT".as_slice(), 0)] {
            let atom = conn.intern_atom(false, key)?.reply()?.atom;
            conn.change_property32(PropMode::REPLACE, id, atom, AtomEnum::CARDINAL, &[value])?
                .check()?;
        }
        conn.shape_rectangles(
            shape::SO::SET,
            shape::SK::INPUT,
            ClipOrdering::UNSORTED,
            id,
            0,
            0,
            &[],
        )?
        .check()?;
        conn.flush()?;
        Ok(Self {
            conn,
            id,
            root,
            screen: size,
            gc,
            staging,
            geometry: None,
        })
    }

    fn events(&mut self) -> Result<bool> {
        let mut repaint = false;
        while let Some(event) = self.conn.poll_for_event()? {
            match event {
                Event::Expose(e) if e.window == self.id && e.count == 0 => repaint = true,
                Event::ConfigureNotify(e) if e.window == self.root => {
                    self.screen = Size(e.width.into(), e.height.into());
                    repaint = true;
                }
                Event::Error(e) => return Err(format!("X11 protocol error: {e:?}").into()),
                _ => {}
            }
        }
        Ok(repaint)
    }
}

impl Display for Window {
    fn wait(&mut self, wake: &UnixDatagram, timeout: Option<Duration>) -> Result<bool> {
        if self.events()? {
            return Ok(true);
        }
        if wait_fd(self.conn.stream(), wake, timeout)? {
            self.events()
        } else {
            Ok(false)
        }
    }
    fn show(&mut self, f: &Frame, anchor: ScreenAnchor) -> Result<()> {
        let size = f.size().fit(self.screen);
        let (x, y) = position(self.screen, size, anchor);
        let frame = pixels(
            f,
            size,
            self.conn.setup().image_byte_order == ImageOrder::LSB_FIRST,
        )?;
        if self.geometry != Some((size, x, y)) {
            let attrs = ConfigureWindowAux::new()
                .x(x)
                .y(y)
                .width(size.0)
                .height(size.1)
                .stack_mode(StackMode::ABOVE);
            self.conn.configure_window(self.id, &attrs)?;
            if self.geometry.is_none() {
                self.conn.map_window(self.id)?;
            }
            self.geometry = Some((size, x, y));
        }
        // Split by rows even when BIG-REQUESTS is disabled on Xwayland.
        let stride = size.0 as usize * 4;
        let limit = usize::from(self.conn.setup().maximum_request_length) * 4;
        let rows = limit.saturating_sub(32) / stride;
        if rows == 0 {
            return Err("X11 maximum request smaller than one scanline".into());
        }
        for (i, data) in frame.chunks(rows * stride).enumerate() {
            self.conn.put_image(
                ImageFormat::Z_PIXMAP,
                self.staging,
                self.gc,
                size.0 as u16,
                (data.len() / stride) as u16,
                0,
                (i * rows) as i16,
                0,
                32,
                data,
            )?;
        }
        self.conn.copy_area(
            self.staging,
            self.id,
            self.gc,
            0,
            0,
            0,
            0,
            size.0 as u16,
            size.1 as u16,
        )?;
        self.conn.flush()?;
        Ok(())
    }
    fn hide(&mut self) -> Result<()> {
        self.conn.unmap_window(self.id)?;
        self.conn.flush()?;
        self.geometry = None;
        Ok(())
    }
}
