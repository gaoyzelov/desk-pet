use std::thread;
use std::time::Duration;

use windows::Win32::Foundation::{
    CloseHandle, ERROR_ALREADY_EXISTS, GetLastError, HANDLE, WAIT_OBJECT_0,
};
use windows::Win32::System::Threading::{
    CreateEventW, CreateMutexW, EVENT_MODIFY_STATE, INFINITE, OpenEventW, SetEvent,
    WaitForSingleObject,
};
use windows::core::w;

const RECALL_EVENT: &str = r"Local\desk-pet-recall";

pub struct SingleInstance {
    mutex: HANDLE,
    recall_event: Option<HANDLE>,
}

pub fn acquire() -> Option<SingleInstance> {
    unsafe {
        let mutex = CreateMutexW(None, true, w!(r"Local\desk-pet-singleton")).ok()?;
        if GetLastError() == ERROR_ALREADY_EXISTS {
            let _ = CloseHandle(mutex);
            return None;
        }

        let recall_event = CreateEventW(None, false, false, w!(r"Local\desk-pet-recall")).ok();
        Some(SingleInstance {
            mutex,
            recall_event,
        })
    }
}

/// Called by a second instance to ask the running pet to come back into view.
pub fn request_recall() {
    let name = windows::core::HSTRING::from(RECALL_EVENT);
    let name = windows::core::PCWSTR(name.as_ptr());
    for _ in 0..10 {
        unsafe {
            if let Ok(event) = OpenEventW(EVENT_MODIFY_STATE, false, name) {
                let _ = SetEvent(event);
                let _ = CloseHandle(event);
                return;
            }
        }
        thread::sleep(Duration::from_millis(50));
    }
}

impl SingleInstance {
    pub fn spawn_recall_listener(&self, mut callback: impl FnMut() + Send + 'static) {
        let Some(event) = self.recall_event else {
            return;
        };
        let event = event.0 as usize;
        thread::spawn(move || unsafe {
            let event = HANDLE(event as *mut core::ffi::c_void);
            loop {
                if WaitForSingleObject(event, INFINITE) != WAIT_OBJECT_0 {
                    break;
                }
                callback();
            }
        });
    }
}

impl Drop for SingleInstance {
    fn drop(&mut self) {
        unsafe {
            if let Some(event) = self.recall_event {
                let _ = CloseHandle(event);
            }
            let _ = CloseHandle(self.mutex);
        }
    }
}
