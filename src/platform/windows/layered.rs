use std::ffi::c_void;
use std::mem::size_of;
use std::ptr::null_mut;

use anyhow::{Result, bail};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use windows::Win32::Foundation::{COLORREF, HWND, POINT, SIZE};
use windows::Win32::Graphics::Gdi::{
    AC_SRC_ALPHA, AC_SRC_OVER, BI_RGB, BITMAPINFO, BITMAPINFOHEADER, BLENDFUNCTION,
    CreateCompatibleDC, CreateDIBSection, DIB_RGB_COLORS, DeleteDC, DeleteObject, HBITMAP, HDC,
    HGDIOBJ, SelectObject,
};
use windows::Win32::UI::WindowsAndMessaging::{
    GWL_EXSTYLE, GWL_STYLE, GetWindowLongPtrW, HWND_NOTOPMOST, HWND_TOPMOST, SW_HIDE,
    SW_SHOWNOACTIVATE, SWP_FRAMECHANGED, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SetWindowLongPtrW,
    SetWindowPos, ShowWindow, ULW_ALPHA, UpdateLayeredWindow, WS_CAPTION, WS_EX_APPWINDOW,
    WS_EX_LAYERED, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_MAXIMIZEBOX, WS_MINIMIZEBOX, WS_POPUP,
    WS_SYSMENU, WS_THICKFRAME,
};

/// Extract the raw Win32 HWND from a winit window.
pub fn hwnd_from_window(window: &winit::window::Window) -> Result<HWND> {
    let handle = window.window_handle()?;
    match handle.as_raw() {
        RawWindowHandle::Win32(handle) => Ok(HWND(handle.hwnd.get() as *mut c_void)),
        other => bail!("unsupported window handle: {other:?}"),
    }
}

pub fn set_always_on_top(hwnd: HWND, on: bool) -> Result<()> {
    unsafe {
        SetWindowPos(
            hwnd,
            Some(if on { HWND_TOPMOST } else { HWND_NOTOPMOST }),
            0,
            0,
            0,
            0,
            SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
        )?;
    }
    Ok(())
}

/// Turn a normal top-level window into a layered, non-activating, taskbar-less pet window.
pub fn configure_layered_styles(hwnd: HWND) -> Result<()> {
    unsafe {
        let style = GetWindowLongPtrW(hwnd, GWL_STYLE);
        let remove =
            (WS_CAPTION | WS_THICKFRAME | WS_SYSMENU | WS_MINIMIZEBOX | WS_MAXIMIZEBOX).0 as isize;
        let style = (style & !remove) | WS_POPUP.0 as isize;
        SetWindowLongPtrW(hwnd, GWL_STYLE, style);

        let ex_style = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
        let ex_style = (ex_style
            | WS_EX_LAYERED.0 as isize
            | WS_EX_NOACTIVATE.0 as isize
            | WS_EX_TOOLWINDOW.0 as isize)
            & !(WS_EX_APPWINDOW.0 as isize);
        SetWindowLongPtrW(hwnd, GWL_EXSTYLE, ex_style);

        SetWindowPos(
            hwnd,
            Some(HWND_TOPMOST),
            0,
            0,
            0,
            0,
            SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_FRAMECHANGED,
        )?;
    }

    Ok(())
}

/// A top-down 32bpp DIB section compatible with UpdateLayeredWindow.
struct DibSection {
    width: u32,
    height: u32,
    mem_dc: HDC,
    bitmap: HBITMAP,
    old_object: HGDIOBJ,
    bits: *mut u8,
}

impl DibSection {
    fn new(width: u32, height: u32) -> Result<Self> {
        let mem_dc = unsafe { CreateCompatibleDC(None) };
        if mem_dc.0.is_null() {
            bail!("CreateCompatibleDC failed");
        }

        let len = width as usize * height as usize * 4;
        let info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: width as i32,
                biHeight: -(height as i32),
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                biSizeImage: len as u32,
                ..Default::default()
            },
            ..Default::default()
        };

        let mut bits: *mut c_void = null_mut();
        let bitmap =
            match unsafe { CreateDIBSection(None, &info, DIB_RGB_COLORS, &mut bits, None, 0) } {
                Ok(bitmap) => bitmap,
                Err(err) => {
                    let _ = unsafe { DeleteDC(mem_dc) };
                    return Err(err.into());
                }
            };

        if bits.is_null() {
            unsafe {
                let _ = DeleteObject(HGDIOBJ(bitmap.0));
                let _ = DeleteDC(mem_dc);
            }
            bail!("CreateDIBSection returned a null pixel buffer");
        }

        let old_object = unsafe { SelectObject(mem_dc, HGDIOBJ(bitmap.0)) };
        if old_object.is_invalid() {
            unsafe {
                let _ = DeleteObject(HGDIOBJ(bitmap.0));
                let _ = DeleteDC(mem_dc);
            }
            bail!("SelectObject failed for DIB section");
        }
        Ok(Self {
            width,
            height,
            mem_dc,
            bitmap,
            old_object,
            bits: bits as *mut u8,
        })
    }

    fn pixels_mut(&mut self) -> &mut [u8] {
        let len = self.width as usize * self.height as usize * 4;
        unsafe { std::slice::from_raw_parts_mut(self.bits, len) }
    }
}

impl Drop for DibSection {
    fn drop(&mut self) {
        unsafe {
            if !self.old_object.0.is_null() {
                SelectObject(self.mem_dc, self.old_object);
            }
            let _ = DeleteObject(HGDIOBJ(self.bitmap.0));
            let _ = DeleteDC(self.mem_dc);
        }
    }
}

pub struct LayeredWindow {
    hwnd: HWND,
    dib: DibSection,
}

impl LayeredWindow {
    pub fn new(hwnd: HWND, width: u32, height: u32) -> Result<Self> {
        configure_layered_styles(hwnd)?;
        Ok(Self {
            hwnd,
            dib: DibSection::new(width, height)?,
        })
    }

    pub fn hwnd(&self) -> HWND {
        self.hwnd
    }

    pub fn resize(&mut self, width: u32, height: u32) -> Result<()> {
        self.dib = DibSection::new(width, height)?;
        Ok(())
    }

    /// Copy a premultiplied BGRA frame (top-down) into the layered window bitmap.
    pub fn write_bgra(&mut self, bgra: &[u8]) -> Result<()> {
        let expected = self.dib.width as usize * self.dib.height as usize * 4;
        if bgra.len() != expected {
            bail!(
                "frame size mismatch: got {} bytes, expected {expected}",
                bgra.len()
            );
        }
        self.dib.pixels_mut().copy_from_slice(bgra);
        Ok(())
    }

    /// Present the current bitmap and atomically move the window to `(x, y)`.
    pub fn present(&mut self, x: i32, y: i32) -> Result<()> {
        let dst = POINT { x, y };
        let size = SIZE {
            cx: self.dib.width as i32,
            cy: self.dib.height as i32,
        };
        let src = POINT { x: 0, y: 0 };
        let blend = BLENDFUNCTION {
            BlendOp: AC_SRC_OVER as u8,
            BlendFlags: 0,
            SourceConstantAlpha: 255,
            AlphaFormat: AC_SRC_ALPHA as u8,
        };

        unsafe {
            UpdateLayeredWindow(
                self.hwnd,
                None,
                Some(&dst),
                Some(&size),
                Some(self.dib.mem_dc),
                Some(&src),
                COLORREF(0),
                Some(&blend),
                ULW_ALPHA,
            )?;
        }
        Ok(())
    }

    pub fn show(&mut self) {
        unsafe {
            let _ = ShowWindow(self.hwnd, SW_SHOWNOACTIVATE);
        }
    }

    pub fn hide(&mut self) {
        unsafe {
            let _ = ShowWindow(self.hwnd, SW_HIDE);
        }
    }
}
