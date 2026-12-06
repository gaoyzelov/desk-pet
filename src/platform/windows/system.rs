use std::mem::size_of;
use std::time::Duration;

use windows::Win32::Foundation::{FILETIME, POINT, RECT, SYSTEMTIME};
use windows::Win32::Graphics::Gdi::{
    GetMonitorInfoW, MONITOR_DEFAULTTONEAREST, MONITOR_DEFAULTTOPRIMARY, MONITORINFO,
    MonitorFromPoint, MonitorFromWindow,
};
use windows::Win32::System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS};
use windows::Win32::System::SystemInformation::{GetLocalTime, GetTickCount};
use windows::Win32::System::Threading::GetSystemTimes;
use windows::Win32::UI::HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI};
use windows::Win32::UI::Input::KeyboardAndMouse::{GetLastInputInfo, LASTINPUTINFO};
use windows::Win32::UI::WindowsAndMessaging::{
    GWL_STYLE, GetClassNameW, GetCursorPos, GetForegroundWindow, GetSystemMetrics, GetWindowLongW,
    GetWindowRect, GetWindowThreadProcessId, IsIconic, IsWindowVisible, SM_CXSCREEN, SM_CYSCREEN,
    SetCursorPos, WS_CAPTION, WS_MAXIMIZE,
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

pub fn set_cursor_pos(x: i32, y: i32) -> bool {
    unsafe { SetCursorPos(x, y).is_ok() }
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

pub fn cpu_times() -> Option<(u64, u64)> {
    let mut idle = FILETIME::default();
    let mut kernel = FILETIME::default();
    let mut user = FILETIME::default();
    unsafe {
        GetSystemTimes(Some(&mut idle), Some(&mut kernel), Some(&mut user)).ok()?;
    }
    let idle = filetime(idle);
    let total = filetime(kernel) + filetime(user);
    Some((idle, total))
}

fn filetime(value: FILETIME) -> u64 {
    ((value.dwHighDateTime as u64) << 32) | value.dwLowDateTime as u64
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct PowerStatus {
    pub ac_online: bool,
    pub percent: u8,
    pub no_battery: bool,
}

impl PowerStatus {
    pub fn is_low(self) -> bool {
        !self.ac_online && !self.no_battery && self.percent != 255 && self.percent <= 20
    }
}

pub fn power_status() -> Option<PowerStatus> {
    let mut status = SYSTEM_POWER_STATUS::default();
    unsafe {
        GetSystemPowerStatus(&mut status).ok()?;
    }
    Some(PowerStatus {
        ac_online: status.ACLineStatus == 1,
        percent: status.BatteryLifePercent,
        no_battery: status.BatteryFlag & 128 != 0,
    })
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

#[derive(Copy, Clone, Debug)]
pub struct WindowRect {
    pub hwnd: isize,
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
    pub monitor_left: i32,
    pub monitor_top: i32,
    pub monitor_right: i32,
    pub monitor_bottom: i32,
}

pub fn foreground_window_for_perch(
    own_hwnd: isize,
    own_process_id: u32,
    required_width: u32,
    required_height: u32,
) -> Option<WindowRect> {
    unsafe {
        let hwnd = GetForegroundWindow();
        if hwnd.0.is_null() || hwnd.0 as isize == own_hwnd {
            return None;
        }
        if !IsWindowVisible(hwnd).as_bool() || IsIconic(hwnd).as_bool() {
            return None;
        }

        let mut process_id = 0u32;
        let _ = GetWindowThreadProcessId(hwnd, Some(&mut process_id));
        if process_id == own_process_id {
            return None;
        }

        let style = GetWindowLongW(hwnd, GWL_STYLE) as u32;
        if style & WS_MAXIMIZE.0 != 0 {
            return None;
        }

        let mut class = [0u16; 128];
        let len = GetClassNameW(hwnd, &mut class);
        if len > 0 {
            let name = String::from_utf16_lossy(&class[..len as usize]);
            if matches!(
                name.as_str(),
                "Progman" | "WorkerW" | "Shell_TrayWnd" | "Shell_SecondaryTrayWnd"
            ) {
                return None;
            }
        }

        let mut rect = RECT::default();
        if GetWindowRect(hwnd, &mut rect).is_err() {
            return None;
        }
        let monitor = MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST);
        let mut info = MONITORINFO {
            cbSize: size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        if !GetMonitorInfoW(monitor, &mut info).as_bool() {
            return None;
        }
        let mon = info.rcMonitor;
        if rect_covers_monitor(rect, mon) {
            return None;
        }
        if rect.left < mon.left
            || rect.right > mon.right
            || rect.top < mon.top
            || rect.bottom > mon.bottom
        {
            return None;
        }
        if rect.right - rect.left < required_width as i32
            || rect.top - (required_height as i32) < mon.top
        {
            return None;
        }

        Some(WindowRect {
            hwnd: hwnd.0 as isize,
            left: rect.left,
            top: rect.top,
            right: rect.right,
            bottom: rect.bottom,
            monitor_left: mon.left,
            monitor_top: mon.top,
            monitor_right: mon.right,
            monitor_bottom: mon.bottom,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn low_battery_requires_discharge_and_a_battery() {
        let low = PowerStatus {
            ac_online: false,
            percent: 10,
            no_battery: false,
        };
        assert!(low.is_low());
        assert!(
            !PowerStatus {
                ac_online: true,
                ..low
            }
            .is_low()
        );
        assert!(!PowerStatus { percent: 50, ..low }.is_low());
        assert!(
            !PowerStatus {
                no_battery: true,
                ..low
            }
            .is_low()
        );
        assert!(
            !PowerStatus {
                percent: 255,
                ..low
            }
            .is_low()
        );
    }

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
