#![windows_subsystem = "windows"]

use std::sync::atomic::{AtomicBool, Ordering};

use windows::Win32::Foundation::{ERROR_ALREADY_EXISTS, GetLastError, LPARAM, LRESULT, WPARAM};
use windows::Win32::System::Threading::{
    CreateMutexW, GetCurrentProcess, SetProcessWorkingSetSize,
};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, GetKeyboardLayout, GetKeyboardLayoutList, HKL, INPUT, INPUT_0,
    INPUT_KEYBOARD, KEYBD_EVENT_FLAGS, KEYBDINPUT, KEYEVENTF_KEYUP, SendInput, VK_CAPITAL,
    VK_SHIFT,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, DispatchMessageW, GetForegroundWindow, GetMessageW, GetWindowThreadProcessId,
    KBDLLHOOKSTRUCT, LLKHF_INJECTED, MSG, PostMessageW, SetWindowsHookExW, TranslateMessage,
    UnhookWindowsHookEx, WH_KEYBOARD_LL, WM_INPUTLANGCHANGEREQUEST, WM_KEYDOWN, WM_SYSKEYDOWN,
};
use windows::core::w;

// Holding CapsLock auto-repeats keydown; act only on the first one.
static CAPS_HELD: AtomicBool = AtomicBool::new(false);

unsafe extern "system" fn hook_proc(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if code >= 0 {
        let kb = unsafe { &*(lparam.0 as *const KBDLLHOOKSTRUCT) };
        if kb.vkCode == u32::from(VK_CAPITAL.0) && (kb.flags & LLKHF_INJECTED).0 == 0 {
            let msg = wparam.0 as u32;
            if msg == WM_KEYDOWN || msg == WM_SYSKEYDOWN {
                if !CAPS_HELD.swap(true, Ordering::Relaxed) {
                    if shift_pressed() {
                        toggle_capslock();
                    } else {
                        switch_layout();
                    }
                }
            } else {
                CAPS_HELD.store(false, Ordering::Relaxed);
            }
            return LRESULT(1);
        }
    }
    unsafe { CallNextHookEx(None, code, wparam, lparam) }
}

fn shift_pressed() -> bool {
    unsafe { GetAsyncKeyState(i32::from(VK_SHIFT.0)) as u16 & 0x8000 != 0 }
}

fn caps_input(flags: KEYBD_EVENT_FLAGS) -> INPUT {
    INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: VK_CAPITAL,
                wScan: 0,
                dwFlags: flags,
                time: 0,
                dwExtraInfo: 0,
            },
        },
    }
}

fn toggle_capslock() {
    let inputs = [
        caps_input(KEYBD_EVENT_FLAGS(0)),
        caps_input(KEYEVENTF_KEYUP),
    ];
    unsafe { SendInput(&inputs, size_of::<INPUT>() as i32) };
}

fn switch_layout() {
    let mut layouts = [HKL::default(); 32];
    let n = unsafe { GetKeyboardLayoutList(Some(&mut layouts)) } as usize;
    if n < 2 {
        return;
    }
    let layouts = &layouts[..n];

    let hwnd = unsafe { GetForegroundWindow() };
    let current = unsafe { GetKeyboardLayout(GetWindowThreadProcessId(hwnd, None)) };
    let next = layouts
        .iter()
        .position(|&l| l == current)
        .map_or(layouts[0], |i| layouts[(i + 1) % n]);

    let _ = unsafe {
        PostMessageW(
            hwnd,
            WM_INPUTLANGCHANGEREQUEST,
            WPARAM(0),
            LPARAM(next.0 as isize),
        )
    };
}

fn main() {
    // Two instances would each switch the layout, cancelling each other out.
    let _mutex = unsafe { CreateMutexW(None, false, w!("Local\\capslang-rs")) };
    if unsafe { GetLastError() } == ERROR_ALREADY_EXISTS {
        return;
    }

    let Ok(hook) = (unsafe { SetWindowsHookExW(WH_KEYBOARD_LL, Some(hook_proc), None, 0) }) else {
        return;
    };

    // Startup pages are never touched again; release them from RAM.
    let _ = unsafe { SetProcessWorkingSetSize(GetCurrentProcess(), usize::MAX, usize::MAX) };

    let mut msg = MSG::default();
    while unsafe { GetMessageW(&mut msg, None, 0, 0) }.as_bool() {
        unsafe {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }

    let _ = unsafe { UnhookWindowsHookEx(hook) };
}
