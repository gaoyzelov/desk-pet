use std::mem::size_of;
use std::time::Duration;

use windows::Win32::Foundation::{POINT, RECT, SYSTEMTIME};
use windows::Win32::Graphics::Gdi::{
    GetMonitorInfoW, MONITOR_DEFAULTTONEAREST, MONITOR_DEFAULTTOPRIMARY, MONITORINFO,
    MonitorFromPoint, MonitorFromWindow,
};
use windows::Win32::System::SystemInformation::{GetLocalTime, GetTickCount};
use windows::Win32::UI::HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI};
use windows::Win32::UI::Input::KeyboardAndMouse::{GetLastInputInfo, LASTINPUTINFO};
use windows::Win32::UI::WindowsAndMessaging::{
    GWL_STYLE, GetClassNameW, GetCursorPos, GetForegroundWindow, GetSystemMetrics, GetWindowLongW,
    GetWindowRect, IsIconic, SM_CXSCREEN, SM_CYSCREEN, WS_CAPTION, WS_MAXIMIZE,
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

/// True when the foreground window is a fullscreen window on the same monitor
/// as `(x, y)` and is not one of our own windows. Shell/desktop windows are
/// ignored, so an idle desktop never counts as fullscreen.
pub fn foreground_is_fullscreen_at(x: i32, y: i32, own_hwnd: isize) -> bool {
    unsafe {
        let hwnd = GetForegroundWindow();
        if hwnd.0.is_null() || hwnd.0 as isize == own_hwnd {
            return false;
        }
        if IsIconic(hwnd).as_bool() {
            return false;
        }

        // A normal maximized window on a monitor without a taskbar can cover
        // the whole monitor; borderless fullscreen windows do not keep a
        // caption.
        let style = GetWindowLongW(hwnd, GWL_STYLE) as u32;
        if style & WS_MAXIMIZE.0 != 0 && style & WS_CAPTION.0 != 0 {
            return false;
        }

        let mut class = [0u16; 128];
        let len = GetClassNameW(hwnd, &mut class);
        if len > 0 {
            let name = String::from_utf16_lossy(&class[..len as usize]);
            if matches!(
                name.as_str(),
                "Progman" | "WorkerW" | "Shell_TrayWnd" | "Shell_SecondaryTrayWnd"
            ) {
                return false;
            }
        }

        let mut rect = RECT::default();
        if GetWindowRect(hwnd, &mut rect).is_err() {
            return false;
        }

        let window_monitor = MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST);
        let point_monitor = MonitorFromPoint(POINT { x, y }, MONITOR_DEFAULTTONEAREST);
        if window_monitor.0 != point_monitor.0 {
            return false;
        }

        let mut info = MONITORINFO {
            cbSize: size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        if !GetMonitorInfoW(window_monitor, &mut info).as_bool() {
            return false;
        }
        rect_covers_monitor(rect, info.rcMonitor)
    }
}

fn rect_covers_monitor(window: RECT, monitor: RECT) -> bool {
    const TOLERANCE: i32 = 2;
    window.left <= monitor.left + TOLERANCE
        && window.top <= monitor.top + TOLERANCE
        && window.right >= monitor.right - TOLERANCE
        && window.bottom >= monitor.bottom - TOLERANCE
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fullscreen_rect_must_cover_the_monitor() {
        let monitor = RECT {
            left: 0,
            top: 0,
            right: 1920,
            bottom: 1080,
        };
        assert!(rect_covers_monitor(monitor, monitor));
        assert!(rect_covers_monitor(
            RECT {
                left: -1,
                top: -1,
                right: 1921,
                bottom: 1081,
            },
            monitor
        ));
        // A maximized window stops at the taskbar and must not count.
        assert!(!rect_covers_monitor(
            RECT {
                left: 0,
                top: 0,
                right: 1920,
                bottom: 1040,
            },
            monitor
        ));
        assert!(!rect_covers_monitor(
            RECT {
                left: 100,
                top: 100,
                right: 1920,
                bottom: 1080,
            },
            monitor
        ));
    }
}
