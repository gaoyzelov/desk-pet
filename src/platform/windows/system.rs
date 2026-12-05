use std::mem::size_of;
use std::time::Duration;

use windows::Win32::Foundation::{POINT, SYSTEMTIME};
use windows::Win32::Graphics::Gdi::{
    GetMonitorInfoW, MONITOR_DEFAULTTONEAREST, MONITOR_DEFAULTTOPRIMARY, MONITORINFO,
    MonitorFromPoint,
};
use windows::Win32::System::SystemInformation::{GetLocalTime, GetTickCount};
use windows::Win32::UI::HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI};
use windows::Win32::UI::Input::KeyboardAndMouse::{GetLastInputInfo, LASTINPUTINFO};
use windows::Win32::UI::WindowsAndMessaging::{
    GetCursorPos, GetSystemMetrics, SM_CXSCREEN, SM_CYSCREEN,
};

#[derive(Copy, Clone, Debug)]
pub struct WorkArea {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

impl WorkArea {
    pub fn center_x(self) -> f32 {
        (self.left + self.right) as f32 * 0.5
    }
}

pub fn primary_work_area() -> WorkArea {
    monitor_work_area(POINT { x: 0, y: 0 }, MONITOR_DEFAULTTOPRIMARY)
}

pub fn work_area_at(x: i32, y: i32) -> WorkArea {
    monitor_work_area(POINT { x, y }, MONITOR_DEFAULTTONEAREST)
}

fn monitor_work_area(
    point: POINT,
    flags: windows::Win32::Graphics::Gdi::MONITOR_FROM_FLAGS,
) -> WorkArea {
    unsafe {
        let monitor = MonitorFromPoint(point, flags);
        let mut info = MONITORINFO {
            cbSize: size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        if GetMonitorInfoW(monitor, &mut info).as_bool() {
            return WorkArea {
                left: info.rcWork.left,
                top: info.rcWork.top,
                right: info.rcWork.right,
                bottom: info.rcWork.bottom,
            };
        }

        WorkArea {
            left: 0,
            top: 0,
            right: GetSystemMetrics(SM_CXSCREEN),
            bottom: GetSystemMetrics(SM_CYSCREEN),
        }
    }
}

pub fn cursor_pos() -> Option<(i32, i32)> {
    let mut point = POINT::default();
    unsafe {
        GetCursorPos(&mut point).ok()?;
    }
    Some((point.x, point.y))
}

pub fn dpi_at(x: i32, y: i32) -> u32 {
    unsafe {
        let monitor = MonitorFromPoint(POINT { x, y }, MONITOR_DEFAULTTONEAREST);
        let mut dpi_x = 96u32;
        let mut dpi_y = 96u32;
        if GetDpiForMonitor(monitor, MDT_EFFECTIVE_DPI, &mut dpi_x, &mut dpi_y).is_ok() {
            dpi_x
        } else {
            96
        }
    }
}

pub fn local_hour() -> u16 {
    let time: SYSTEMTIME = unsafe { GetLocalTime() };
    time.wHour
}

pub fn system_idle() -> Duration {
    unsafe {
        let mut info = LASTINPUTINFO {
            cbSize: size_of::<LASTINPUTINFO>() as u32,
            dwTime: 0,
        };
        if !GetLastInputInfo(&mut info).as_bool() {
            return Duration::ZERO;
        }
        let idle_ms = GetTickCount().wrapping_sub(info.dwTime);
        Duration::from_millis(idle_ms as u64)
    }
}
