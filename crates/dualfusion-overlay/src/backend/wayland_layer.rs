//! A layer role only exists while the overlay is visible. No seats or input
//! devices are bound. SHM slots are not touched again before wl_buffer.release.
use super::{Display, Frame, INSET, Result, ScreenAnchor, Size, axes, pixels, wait_fd};
use rustix::fs::{MemfdFlags, memfd_create};
use std::{
    fs::File,
    os::{
        fd::AsFd,
        unix::{fs::FileExt, net::UnixDatagram},
    },
    time::Duration,
};
use wayland_client::{
    Connection, Dispatch, EventQueue, QueueHandle, delegate_noop,
    globals::{GlobalListContents, registry_queue_init},
    protocol::{wl_buffer, wl_compositor, wl_region, wl_registry, wl_shm, wl_shm_pool, wl_surface},
};
use wayland_protocols_wlr::layer_shell::v1::client::{
    zwlr_layer_shell_v1::{self as shell, ZwlrLayerShellV1},
    zwlr_layer_surface_v1::{self as role, Anchor, KeyboardInteractivity, ZwlrLayerSurfaceV1},
};

#[derive(Default)]
struct State {
    surface: Option<(wl_surface::WlSurface, ZwlrLayerSurfaceV1)>,
    ready: bool,
    busy: [bool; 2],
    deferred: bool,
    dirty: bool,
    closed: bool,
    configured: Option<Size>,
}
impl Dispatch<wl_registry::WlRegistry, GlobalListContents> for State {
    fn event(
        _: &mut Self,
        _: &wl_registry::WlRegistry,
        _: wl_registry::Event,
        _: &GlobalListContents,
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}
delegate_noop!(State: ignore wl_compositor::WlCompositor);
delegate_noop!(State: ignore wl_surface::WlSurface);
delegate_noop!(State: ignore wl_region::WlRegion);
delegate_noop!(State: ignore wl_shm::WlShm);
delegate_noop!(State: ignore wl_shm_pool::WlShmPool);
delegate_noop!(State: ignore ZwlrLayerShellV1);

impl Dispatch<wl_buffer::WlBuffer, usize> for State {
    fn event(
        state: &mut Self,
        _: &wl_buffer::WlBuffer,
        event: wl_buffer::Event,
        index: &usize,
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        if let wl_buffer::Event::Release = event {
            state.busy[*index] = false;
            state.dirty |= state.deferred;
        }
    }
}
impl Dispatch<ZwlrLayerSurfaceV1, ()> for State {
    fn event(
        state: &mut Self,
        layer: &ZwlrLayerSurfaceV1,
        event: role::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        if !state
            .surface
            .as_ref()
            .is_some_and(|(_, current)| current == layer)
        {
            return;
        }
        match event {
            role::Event::Configure {
                serial,
                width,
                height,
            } => {
                layer.ack_configure(serial);
                state.ready = true;
                let size = Size(width, height);
                state.dirty |= state.configured != Some(size);
                state.configured = Some(size);
            }
            role::Event::Closed => state.closed = true,
            _ => {}
        }
    }
}

fn position(layer: &ZwlrLayerSurfaceV1, anchor: ScreenAnchor, size: Size) {
    let (x, y) = axes(anchor);
    let mut edges = Anchor::empty();
    if x < 0 {
        edges |= Anchor::Left;
    } else if x > 0 {
        edges |= Anchor::Right;
    }
    if y < 0 {
        edges |= Anchor::Top;
    } else if y > 0 {
        edges |= Anchor::Bottom;
    }
    layer.set_anchor(edges);
    let inset = |on: bool| if on { INSET as i32 } else { 0 };
    layer.set_margin(inset(y < 0), inset(x > 0), inset(y > 0), inset(x < 0));
    layer.set_size(size.0, size.1);
}

pub struct Layer {
    queue: EventQueue<State>,
    state: State,
    shell: ZwlrLayerShellV1,
    compositor: wl_compositor::WlCompositor,
    pool: wl_shm_pool::WlShmPool,
    file: File,
    buffers: [Option<(Size, wl_buffer::WlBuffer)>; 2],
    geometry: Option<(Size, ScreenAnchor)>,
}
const CAPACITY: u32 = Size::FULL.0 * Size::FULL.1 * 4;
impl Layer {
    pub fn connect() -> Result<Self> {
        let conn = Connection::connect_to_env()?;
        let (globals, queue) = registry_queue_init::<State>(&conn)?;
        let qh = queue.handle();
        let shell = globals.bind(&qh, 1..=4, ())?;
        let compositor = globals.bind(&qh, 1..=4, ())?;
        let shm: wl_shm::WlShm = globals.bind(&qh, 1..=1, ())?;
        let file = File::from(memfd_create("dualfusion-overlay", MemfdFlags::CLOEXEC)?);
        file.set_len(u64::from(CAPACITY) * 2)?;
        let pool = shm.create_pool(file.as_fd(), (CAPACITY * 2) as i32, &qh, ());
        queue.flush()?;
        Ok(Self {
            queue,
            state: State::default(),
            shell,
            compositor,
            pool,
            file,
            buffers: [None, None],
            geometry: None,
        })
    }
    fn dispatch(&mut self) -> Result<bool> {
        self.queue.dispatch_pending(&mut self.state)?;
        self.queue.flush()?;
        if self.state.closed {
            return Err("layer surface closed by compositor".into());
        }
        Ok(std::mem::take(&mut self.state.dirty))
    }
}

impl Display for Layer {
    fn wait(&mut self, wake: &UnixDatagram, timeout: Option<Duration>) -> Result<bool> {
        if self.dispatch()? {
            return Ok(true);
        }
        if let Some(guard) = self.queue.prepare_read() {
            if wait_fd(&self.queue, wake, timeout)? {
                guard.read()?;
            } else {
                drop(guard);
            }
        }
        self.dispatch()
    }
    fn show(&mut self, frame: &Frame, anchor: ScreenAnchor) -> Result<()> {
        let qh = self.queue.handle();
        let requested = frame.size();
        if self.state.surface.is_none() {
            let surface = self.compositor.create_surface(&qh, ());
            let layer = self.shell.get_layer_surface(
                &surface,
                None,
                shell::Layer::Overlay,
                "dualfusion".into(),
                &qh,
                (),
            );
            layer.set_keyboard_interactivity(KeyboardInteractivity::None);
            layer.set_exclusive_zone(-1);
            let empty = self.compositor.create_region(&qh, ());
            surface.set_input_region(Some(&empty));
            empty.destroy();
            position(&layer, anchor, requested);
            // The initial commit must not attach a buffer until configure.
            surface.commit();
            self.state.surface = Some((surface, layer));
            self.geometry = Some((requested, anchor));
            self.queue.flush()?;
            return Ok(());
        }
        if !self.state.ready {
            return Ok(());
        }
        let (surface, layer) = self.state.surface.as_ref().unwrap();
        if self.geometry != Some((requested, anchor)) {
            position(layer, anchor, requested);
            self.geometry = Some((requested, anchor));
            self.state.configured = None;
        }
        let Some(index) = self.state.busy.iter().position(|&busy| !busy) else {
            self.state.deferred = true;
            return Ok(());
        };
        let size = match self.state.configured {
            Some(Size(w, h)) if w > 0 && h > 0 => requested.fit(Size(w, h)),
            _ => requested,
        };
        let offset = index as u32 * CAPACITY;
        let slot = &mut self.buffers[index];
        if slot.as_ref().is_some_and(|(old, _)| *old != size) {
            slot.take().unwrap().1.destroy();
        }
        let (_, buffer) = slot.get_or_insert_with(|| {
            (
                size,
                self.pool.create_buffer(
                    offset as i32,
                    size.0 as i32,
                    size.1 as i32,
                    (size.0 * 4) as i32,
                    wl_shm::Format::Argb8888,
                    &qh,
                    index,
                ),
            )
        });
        self.file.write_all_at(
            &pixels(frame, size, cfg!(target_endian = "little"))?,
            offset.into(),
        )?;
        surface.attach(Some(buffer), 0, 0);
        surface.damage(0, 0, size.0 as i32, size.1 as i32);
        surface.commit();
        self.state.busy[index] = true;
        self.state.deferred = false;
        self.queue.flush()?;
        Ok(())
    }
    fn hide(&mut self) -> Result<()> {
        if let Some((surface, layer)) = self.state.surface.take() {
            layer.destroy();
            surface.destroy();
            self.queue.flush()?;
        }
        self.geometry = None;
        self.state.configured = None;
        self.state.ready = false;
        self.state.deferred = false;
        Ok(())
    }
}
