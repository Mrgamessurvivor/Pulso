//! Wake the UI thread for animation without changing system timer resolution.
//! Normal messages (including MIDI and input) remain responsive between frames.
use std::{
    ptr::{null, null_mut},
    time::{Duration, Instant},
};
use windows_sys::Win32::{Foundation::*, System::Threading::*, UI::WindowsAndMessaging::*};
const STEP: Duration = Duration::from_nanos(1_000_000_000 / 60);
pub struct Clock {
    timer: HANDLE,
    next: Option<Instant>,
}
impl Clock {
    pub unsafe fn new() -> Self {
        Self {
            timer: CreateWaitableTimerExW(
                null(),
                null(),
                CREATE_WAITABLE_TIMER_HIGH_RESOLUTION,
                TIMER_ALL_ACCESS,
            ),
            next: None,
        }
    }
    pub unsafe fn message(&mut self, h: HWND, msg: &mut MSG, active: bool) -> bool {
        if active && !self.timer.is_null() {
            loop {
                let now = Instant::now();
                let end = *self.next.get_or_insert(now + STEP);
                if now >= end {
                    // Never replay a backlog of frames after a slow draw.
                    self.next = Some(if now - end >= STEP {
                        now + STEP
                    } else {
                        end + STEP
                    });
                    *msg = MSG {
                        hwnd: h,
                        message: WM_TIMER,
                        wParam: 1,
                        ..Default::default()
                    };
                    return true;
                }
                let due = -(((end - now).as_nanos() / 100).max(1) as i64);
                if SetWaitableTimer(self.timer, &due, 0, None, null(), 0) == 0 {
                    break;
                }
                match MsgWaitForMultipleObjectsEx(
                    1,
                    &self.timer,
                    100,
                    QS_ALLINPUT,
                    MWMO_INPUTAVAILABLE,
                ) {
                    WAIT_OBJECT_0 => continue,
                    1 => {
                        if PeekMessageW(msg, null_mut(), 0, 0, PM_REMOVE) != 0 {
                            if msg.message == WM_TIMER && msg.hwnd == h && msg.wParam == 1 {
                                continue;
                            }
                            return msg.message != WM_QUIT;
                        }
                    }
                    _ => break,
                }
            }
        }
        self.next = None;
        GetMessageW(msg, null_mut(), 0, 0) > 0
    }
}
impl Drop for Clock {
    fn drop(&mut self) {
        if !self.timer.is_null() {
            unsafe {
                CloseHandle(self.timer);
            }
        }
    }
}
