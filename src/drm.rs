use bevy::{prelude::*, window::WindowWrapper};
use drm::{
    ClientCapability, Device,
    control::{self, Device as ControlDevice, PlaneType, plane},
};
use raw_window_handle::{
    DisplayHandle, DrmDisplayHandle, DrmWindowHandle, HandleError, HasDisplayHandle,
    HasWindowHandle, RawDisplayHandle, RawWindowHandle, WindowHandle,
};
use std::{
    fs::{File, OpenOptions},
    io,
    os::{
        fd::AsRawFd,
        unix::io::{AsFd, BorrowedFd},
    },
};

#[derive(Resource, Debug)]
pub struct DrmWrapper(pub Option<WindowWrapper<Drm>>);

#[derive(Debug)]
pub struct Drm {
    card: Card,
    window: DrmWindow,
}

impl Drm {
    pub fn new() -> Result<Self, BevyError> {
        Self::with_card(Card::open_default()?)
    }

    pub fn with_card_path(card_path: &str) -> Result<Self, BevyError> {
        Self::with_card(Card::open(card_path)?)
    }

    fn with_card(card: Card) -> Result<Self, BevyError> {
        let Some(drm_window) = card.drm_window()? else {
            return Err("Could not initialize DRM".into());
        };
        Ok(Self {
            card,
            window: drm_window,
        })
    }

    pub fn mode(&self) -> &control::Mode {
        &self.window.mode
    }
}

impl HasDisplayHandle for Drm {
    fn display_handle(&self) -> Result<DisplayHandle<'_>, HandleError> {
        unsafe {
            Ok(DisplayHandle::borrow_raw(RawDisplayHandle::Drm(dbg!(
                DrmDisplayHandle::new(self.card.as_fd().as_raw_fd())
            ))))
        }
    }
}

impl HasWindowHandle for Drm {
    fn window_handle(&self) -> Result<WindowHandle<'_>, HandleError> {
        unsafe {
            Ok(WindowHandle::borrow_raw(RawWindowHandle::Drm(
                DrmWindowHandle::new(self.window.plane_handle.into()),
            )))
        }
    }
}

#[derive(Debug)]
struct Card(File);

#[derive(Debug)]
struct DrmWindow {
    mode: control::Mode,
    plane_handle: plane::Handle,
}

impl AsFd for Card {
    fn as_fd(&self) -> BorrowedFd<'_> {
        self.0.as_fd()
    }
}

impl Device for Card {}
impl ControlDevice for Card {}

#[link(name = "drm")]
unsafe extern "C" {
    fn drmIsMaster(fd: i32) -> i32;
    fn drmSetMaster(fd: i32) -> i32;
}

impl Card {
    fn open(path: &str) -> Result<Self, io::Error> {
        let this = Self(OpenOptions::new().read(true).write(true).open(path)?);
        this.set_client_capability(ClientCapability::UniversalPlanes, true)?;

        info!("pid is {}", std::process::id());
        let fd = this.as_fd().as_raw_fd();
        info!("card fd {fd}");
        let before = unsafe { drmIsMaster(fd) };
        info!("DRM master before SET_MASTER: {before}");

        let result = unsafe { drmSetMaster(fd) };

        if result != 0 {
            let error = std::io::Error::last_os_error();
            error!("drmSetMaster failed: {error}");
            info!("Enter to proceed...");
            let mut input = String::new();
            std::io::stdin().read_line(&mut input).unwrap();
        } else {
            info!("drmSetMaster succeeded");
        }

        let after = unsafe { drmIsMaster(fd) };
        info!("DRM master after SET_MASTER: {after}");
        Ok(this)
    }

    fn open_default() -> Result<Self, io::Error> {
        Self::open("/dev/dri/card0")
    }

    fn drm_window(&self) -> Result<Option<DrmWindow>, io::Error> {
        let Some((plane_handle, mode)) = self.initialize()? else {
            return Ok(None);
        };
        Ok(Some(DrmWindow { mode, plane_handle }))
    }

    fn initialize(&self) -> Result<Option<(plane::Handle, control::Mode)>, io::Error> {
        for plane_handle in self.plane_handles()? {
            if !matches!(self.plane_type(plane_handle)?, Some(PlaneType::Primary)) {
                continue;
            }

            let plane_info = self.get_plane(plane_handle)?;

            // Only select a primary plane currently attached to a CRTC.
            let Some(crtc_handle) = plane_info.crtc() else {
                continue;
            };

            let Some(mode) = self.get_crtc(crtc_handle)?.mode() else {
                continue;
            };

            info!(
                "Selected DRM primary plane {:?}, CRTC {:?}, mode {:?}",
                plane_handle, crtc_handle, mode
            );

            return Ok(Some((plane_handle, mode)));
        }

        Ok(None)
    }

    fn plane_type(&self, plane: control::plane::Handle) -> io::Result<Option<PlaneType>> {
        let props = self.get_properties(plane)?;

        for (&prop_handle, &raw_value) in props.iter() {
            let info = self.get_property(prop_handle)?;
            if info.name().to_bytes() == b"type" {
                let ty = match raw_value as u32 {
                    x if x == PlaneType::Primary as u32 => Some(PlaneType::Primary),
                    x if x == PlaneType::Overlay as u32 => Some(PlaneType::Overlay),
                    x if x == PlaneType::Cursor as u32 => Some(PlaneType::Cursor),
                    _ => None,
                };
                return Ok(ty);
            }
        }

        Ok(None)
    }
}
