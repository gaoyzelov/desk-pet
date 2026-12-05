use std::thread::{self, JoinHandle};
use std::time::Duration;

use anyhow::{Context, Result};
use windows::Win32::Foundation::{CloseHandle, ERROR_ALREADY_EXISTS, GetLastError, HANDLE};
use windows::Win32::System::Threading::{
    CreateEventW, CreateMutexW, EVENT_MODIFY_STATE, INFINITE, OpenEventW, SetEvent,
    WaitForMultipleObjects,
};
use windows::core::w;

const RECALL_EVENT: &str = r"Local\desk-pet-recall";

pub struct SingleInstance {
    mutex: HANDLE,
    recall_event: Option<HANDLE>,
    stop_event: Option<HANDLE>,
    listener: Option<JoinHandle<()>>,
}

pub fn acquire() -> Result<Option<SingleInstance>> {
    unsafe {
        let mutex = CreateMutexW(None, true, w!(r"Local\desk-pet-singleton"))
            .context("create single-instance mutex")?;
        if GetLastError() == ERROR_ALREADY_EXISTS {
            let _ = CloseHandle(mutex);
            return Ok(None);
        }

        let recall_event = CreateEventW(None, false, false, w!(r"Local\desk-pet-recall")).ok();
        Ok(Some(SingleInstance {
            mutex,
            recall_event,
            stop_event: None,
            listener: None,
        }))
    }
}

/// Called by a second instance to ask the running pet to come back into view.
pub fn request_recall() -> bool {
    let name = windows::core::HSTRING::from(RECALL_EVENT);
    let name = windows::core::PCWSTR(name.as_ptr());
    for _ in 0..10 {
        unsafe {
            if let Ok(event) = OpenEventW(EVENT_MODIFY_STATE, false, name) {
                let signaled = SetEvent(event).is_ok();
                let _ = CloseHandle(event);
                if signaled {
                    return true;
                }
            }
        }
        thread::sleep(Duration::from_millis(50));
    }
    false
}

impl SingleInstance {
    /// Start a joinable listener. The stop event lets Drop shut the thread down
    /// before any of the Win32 handles are closed.
    pub fn spawn_recall_listener(
        &mut self,
        mut callback: impl FnMut() + Send + 'static,
    ) -> Result<()> {
        let Some(recall_event) = self.recall_event else {
            crate::logging::warn("single-instance recall event unavailable");
            return Ok(());
        };
        let stop_event =
            unsafe { CreateEventW(None, true, false, w!(r"Local\desk-pet-recall-stop")) }
                .context("create single-instance stop event")?;

        let recall_raw = recall_event.0 as usize;
        let stop_raw = stop_event.0 as usize;
        self.stop_event = Some(stop_event);
        self.listener = Some(thread::spawn(move || {
            let recall = HANDLE(recall_raw as *mut core::ffi::c_void);
            let stop = HANDLE(stop_raw as *mut core::ffi::c_void);
            let handles = [recall, stop];
            loop {
                let result = unsafe { WaitForMultipleObjects(&handles, false, INFINITE) };
                match result.0 {
                    0 => callback(),
                    1 => break,
                    _ => break,
                }
            }
        }));
        Ok(())
    }
}

impl Drop for SingleInstance {
    fn drop(&mut self) {
        unsafe {
            if let Some(stop) = self.stop_event {
                let _ = SetEvent(stop);
            }
        }
        if let Some(listener) = self.listener.take() {
            let _ = listener.join();
        }
        unsafe {
            if let Some(stop) = self.stop_event {
                let _ = CloseHandle(stop);
            }
            if let Some(event) = self.recall_event {
                let _ = CloseHandle(event);
            }
            let _ = CloseHandle(self.mutex);
        }
    }
}
