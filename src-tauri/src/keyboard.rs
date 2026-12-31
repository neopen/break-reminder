/*
 * Copyright 2026 neopen (余一叶知秋尽)
 *
 * Licensed under the Apache License, Version 2.0 (the "License");
 * you may not use this file except in compliance with the License.
 * You may obtain a copy of the License at
 *
 *     `https://www.apache.org/licenses/LICENSE-2.0`
 *
 * Unless required by applicable law or agreed to in writing, software
 * distributed under the License is distributed on an "AS IS" BASIS,
 * WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
 * See the License for the specific language governing permissions and
 * limitations under the License.
 */

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, MutexGuard};

/// 是否处于拦截状态。平台钩子会读取此值，因此用全局原子变量。
static BLOCKING: AtomicBool = AtomicBool::new(false);
/// 串行化安装与卸载，避免快速重复开关时新旧线程互相清理状态。
static LIFECYCLE: Mutex<()> = Mutex::new(());

fn lifecycle_guard() -> MutexGuard<'static, ()> {
    LIFECYCLE
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// 当前编译目标是否提供键盘拦截实现。
/// 实际能否拦截还取决于系统权限和会话类型，失败时静默退化为全屏提醒。
pub fn is_supported() -> bool {
    cfg!(any(
        target_os = "windows",
        target_os = "macos",
        target_os = "linux"
    ))
}

pub fn is_blocking() -> bool {
    BLOCKING.load(Ordering::SeqCst)
}

pub fn is_installed() -> bool {
    imp::is_installed()
}

fn set_blocking(enabled: bool) {
    BLOCKING.store(enabled, Ordering::SeqCst);
}

/// 尝试安装键盘拦截。任何失败都只降级为普通置顶锁屏，不向用户提示。
pub fn start() {
    let _guard = lifecycle_guard();
    if let Err(_error) = imp::start() {
        set_blocking(false);
        #[cfg(debug_assertions)]
        eprintln!("[keyboard] 键盘拦截不可用: {_error}");
    }
}

/// 停止拦截并释放平台资源。
pub fn stop() {
    let _guard = lifecycle_guard();
    set_blocking(false);
    imp::stop();
}

#[cfg(target_os = "windows")]
mod imp {
    use std::sync::atomic::{AtomicBool, AtomicIsize, AtomicU32, Ordering};
    use std::sync::mpsc;
    use std::sync::Mutex;
    use std::thread::JoinHandle;
    use std::time::Duration;

    use windows_sys::Win32::Foundation::{HINSTANCE, HWND, LPARAM, LRESULT, WPARAM};
    use windows_sys::Win32::System::Threading::GetCurrentThreadId;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        CallNextHookEx, DispatchMessageW, GetMessageW, PostThreadMessageW, SetWindowsHookExW,
        TranslateMessage, UnhookWindowsHookEx, HHOOK, KBDLLHOOKSTRUCT, MSG, WH_KEYBOARD_LL,
        WM_QUIT,
    };

    static INSTALLED: AtomicBool = AtomicBool::new(false);
    static STOP_REQUESTED: AtomicBool = AtomicBool::new(false);
    static HOOK: AtomicIsize = AtomicIsize::new(0);
    static HOOK_THREAD: AtomicU32 = AtomicU32::new(0);
    static THREAD: Mutex<Option<JoinHandle<()>>> = Mutex::new(None);

    // 音量键必须放行，否则用户无法调节音量。
    const VK_VOLUME_MUTE: u32 = 0xAD;
    const VK_VOLUME_DOWN: u32 = 0xAE;
    const VK_VOLUME_UP: u32 = 0xAF;

    unsafe extern "system" fn keyboard_proc(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
        if code >= 0 && super::is_blocking() {
            let event = &*(lparam as *const KBDLLHOOKSTRUCT);
            if !matches!(event.vkCode, VK_VOLUME_MUTE | VK_VOLUME_DOWN | VK_VOLUME_UP) {
                // 低级键盘钩子返回 1 表示吞掉该按键。
                return 1;
            }
        }

        CallNextHookEx(HHOOK::default(), code, wparam, lparam)
    }

    pub fn is_installed() -> bool {
        INSTALLED.load(Ordering::SeqCst)
    }

    fn join_thread() {
        let mut thread = THREAD
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if let Some(handle) = thread.take() {
            let _ = handle.join();
        }
    }

    pub fn start() -> Result<(), String> {
        if INSTALLED.load(Ordering::SeqCst) {
            super::set_blocking(true);
            return Ok(());
        }
        join_thread();
        STOP_REQUESTED.store(false, Ordering::SeqCst);

        let (ready_tx, ready_rx) = mpsc::channel::<Result<(), String>>();

        let handle = std::thread::Builder::new()
            .name("hc-keyboard-hook".into())
            .spawn(move || unsafe {
                let hook =
                    SetWindowsHookExW(WH_KEYBOARD_LL, Some(keyboard_proc), HINSTANCE::default(), 0);
                if hook as isize == 0 {
                    let error = std::io::Error::last_os_error();
                    let _ = ready_tx.send(Err(format!("SetWindowsHookExW 失败: {error}")));
                    return;
                }

                HOOK.store(hook as isize, Ordering::SeqCst);
                HOOK_THREAD.store(GetCurrentThreadId(), Ordering::SeqCst);
                INSTALLED.store(true, Ordering::SeqCst);
                super::set_blocking(true);
                let _ = ready_tx.send(Ok(()));

                if STOP_REQUESTED.load(Ordering::SeqCst) {
                    let remaining = HOOK.swap(0, Ordering::SeqCst);
                    if remaining != 0 {
                        UnhookWindowsHookEx(remaining as HHOOK);
                    }
                    HOOK_THREAD.store(0, Ordering::SeqCst);
                    INSTALLED.store(false, Ordering::SeqCst);
                    super::set_blocking(false);
                    return;
                }

                // 低级键盘钩子要求安装线程持续派发消息。
                let mut msg: MSG = std::mem::zeroed();
                while GetMessageW(&mut msg, HWND::default(), 0, 0) > 0 {
                    TranslateMessage(&msg);
                    DispatchMessageW(&msg);
                }

                let remaining = HOOK.swap(0, Ordering::SeqCst);
                if remaining != 0 {
                    UnhookWindowsHookEx(remaining as HHOOK);
                }
                HOOK_THREAD.store(0, Ordering::SeqCst);
                INSTALLED.store(false, Ordering::SeqCst);
                super::set_blocking(false);
            })
            .map_err(|error| format!("创建键盘钩子线程失败: {error}"))?;

        *THREAD
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = Some(handle);

        match ready_rx.recv_timeout(Duration::from_secs(3)) {
            Ok(Ok(())) => Ok(()),
            Ok(Err(error)) => {
                join_thread();
                Err(error)
            }
            Err(error) => {
                stop_unlocked();
                Err(format!("安装键盘钩子超时: {error}"))
            }
        }
    }

    pub fn stop() {
        stop_unlocked();
    }

    fn stop_unlocked() {
        STOP_REQUESTED.store(true, Ordering::SeqCst);
        let hook = HOOK.swap(0, Ordering::SeqCst);
        if hook != 0 {
            unsafe {
                UnhookWindowsHookEx(hook as HHOOK);
            }
        }

        let thread_id = HOOK_THREAD.swap(0, Ordering::SeqCst);
        if thread_id != 0 {
            unsafe {
                PostThreadMessageW(thread_id, WM_QUIT, 0, 0);
            }
        }

        INSTALLED.store(false, Ordering::SeqCst);
        join_thread();
    }
}

#[cfg(target_os = "macos")]
mod imp {
    use std::ffi::c_void;
    use std::sync::atomic::{AtomicBool, AtomicPtr, Ordering};
    use std::sync::mpsc;
    use std::sync::Mutex;
    use std::thread::JoinHandle;
    use std::time::Duration;

    use core_foundation::base::TCFType;
    use core_foundation::runloop::{kCFRunLoopCommonModes, kCFRunLoopDefaultMode, CFRunLoop};
    use core_graphics::event::{
        CGEvent, CGEventTap, CGEventTapLocation, CGEventTapOptions, CGEventTapPlacement,
        CGEventTapProxy, CGEventType, CallbackResult, EventField,
    };

    static INSTALLED: AtomicBool = AtomicBool::new(false);
    static STOP_REQUESTED: AtomicBool = AtomicBool::new(false);
    static TAP_PORT: AtomicPtr<c_void> = AtomicPtr::new(std::ptr::null_mut());
    static THREAD: Mutex<Option<JoinHandle<()>>> = Mutex::new(None);

    // 与 Windows 保持一致：静音、降低音量、提高音量不拦截。
    const KEYCODE_VOLUME_UP: u16 = 0x48;
    const KEYCODE_VOLUME_DOWN: u16 = 0x49;
    const KEYCODE_VOLUME_MUTE: u16 = 0x4A;

    #[link(name = "CoreGraphics", kind = "framework")]
    extern "C" {
        fn CGEventTapEnable(tap: *mut c_void, enable: bool);
    }

    #[link(name = "ApplicationServices", kind = "framework")]
    extern "C" {
        fn AXIsProcessTrusted() -> u8;
    }

    pub fn is_installed() -> bool {
        INSTALLED.load(Ordering::SeqCst)
    }

    fn join_thread() {
        let mut thread = THREAD
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if let Some(handle) = thread.take() {
            let _ = handle.join();
        }
    }

    pub fn start() -> Result<(), String> {
        if INSTALLED.load(Ordering::SeqCst) {
            super::set_blocking(true);
            return Ok(());
        }
        join_thread();

        // 只查询、不主动弹出辅助功能授权引导；未授权时静默保留全屏提醒。
        if unsafe { AXIsProcessTrusted() } == 0 {
            return Err("未获得 macOS 辅助功能权限".to_string());
        }

        STOP_REQUESTED.store(false, Ordering::SeqCst);

        let (ready_tx, ready_rx) = mpsc::channel::<Result<(), String>>();

        let handle = std::thread::Builder::new()
            .name("hc-keyboard-tap".into())
            .spawn(move || {
                let callback = |_proxy: CGEventTapProxy,
                                event_type: CGEventType,
                                event: &CGEvent| match event_type {
                    CGEventType::TapDisabledByTimeout | CGEventType::TapDisabledByUserInput => {
                        // 系统可能因回调超时或用户输入临时停用事件监听，这里尝试恢复。
                        let port = TAP_PORT.load(Ordering::SeqCst);
                        if super::is_blocking() && !port.is_null() {
                            unsafe { CGEventTapEnable(port, true) };
                        }
                        CallbackResult::Keep
                    }
                    CGEventType::KeyDown | CGEventType::KeyUp | CGEventType::FlagsChanged
                        if super::is_blocking() =>
                    {
                        let keycode = event
                            .get_integer_value_field(EventField::KEYBOARD_EVENT_KEYCODE)
                            as u16;
                        if matches!(
                            keycode,
                            KEYCODE_VOLUME_UP | KEYCODE_VOLUME_DOWN | KEYCODE_VOLUME_MUTE
                        ) {
                            CallbackResult::Keep
                        } else {
                            CallbackResult::Drop
                        }
                    }
                    _ => CallbackResult::Keep,
                };

                let tap = match CGEventTap::new(
                    CGEventTapLocation::HID,
                    CGEventTapPlacement::HeadInsertEventTap,
                    CGEventTapOptions::Default,
                    vec![
                        CGEventType::KeyDown,
                        CGEventType::KeyUp,
                        CGEventType::FlagsChanged,
                    ],
                    callback,
                ) {
                    Ok(tap) => tap,
                    Err(()) => {
                        let _ = ready_tx.send(Err("无法创建 macOS 事件监听".to_string()));
                        return;
                    }
                };

                let run_loop = CFRunLoop::get_current();
                let source = match tap.mach_port().create_runloop_source(0) {
                    Ok(source) => source,
                    Err(()) => {
                        let _ = ready_tx.send(Err("无法注册 macOS 事件源".to_string()));
                        return;
                    }
                };

                TAP_PORT.store(
                    tap.mach_port().as_concrete_TypeRef() as *mut c_void,
                    Ordering::SeqCst,
                );
                run_loop.add_source(&source, unsafe { kCFRunLoopCommonModes });
                tap.enable();
                INSTALLED.store(true, Ordering::SeqCst);
                super::set_blocking(true);
                let _ = ready_tx.send(Ok(()));

                while !STOP_REQUESTED.load(Ordering::SeqCst) {
                    // 短周期运行可在 stop 时可靠退出，也避免依赖 RunLoopStop 的调用时机。
                    CFRunLoop::run_in_mode(
                        unsafe { kCFRunLoopDefaultMode },
                        Duration::from_millis(200),
                        true,
                    );
                }

                TAP_PORT.store(std::ptr::null_mut(), Ordering::SeqCst);
                drop(tap);
                super::set_blocking(false);
                INSTALLED.store(false, Ordering::SeqCst);
            })
            .map_err(|error| format!("创建 macOS 键盘监听线程失败: {error}"))?;

        *THREAD
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = Some(handle);

        match ready_rx.recv_timeout(Duration::from_secs(3)) {
            Ok(Ok(())) => Ok(()),
            Ok(Err(error)) => {
                join_thread();
                Err(error)
            }
            Err(error) => {
                stop_unlocked();
                Err(format!("安装 macOS 键盘监听超时: {error}"))
            }
        }
    }

    pub fn stop() {
        stop_unlocked();
    }

    fn stop_unlocked() {
        STOP_REQUESTED.store(true, Ordering::SeqCst);
        INSTALLED.store(false, Ordering::SeqCst);
        join_thread();
    }
}

#[cfg(target_os = "linux")]
mod imp {
    use std::ffi::{c_ulong, CString};
    use std::ptr;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::mpsc;
    use std::sync::Mutex;
    use std::thread::JoinHandle;
    use std::time::Duration;

    use x11_dl::xlib::{KeyPress, KeyPressMask, KeyRelease, KeyReleaseMask, Xlib};
    use x11_dl::xtest::Xf86vmode as XTest;

    static INSTALLED: AtomicBool = AtomicBool::new(false);
    static STOP_REQUESTED: AtomicBool = AtomicBool::new(false);
    static THREAD: Mutex<Option<JoinHandle<()>>> = Mutex::new(None);

    const CURRENT_TIME: c_ulong = 0;
    const GRAB_MODE_ASYNC: i32 = 1;
    const GRAB_SUCCESS: i32 = 0;

    pub fn is_installed() -> bool {
        INSTALLED.load(Ordering::SeqCst)
    }

    fn join_thread() {
        let mut thread = THREAD
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if let Some(handle) = thread.take() {
            let _ = handle.join();
        }
    }

    pub fn start() -> Result<(), String> {
        if INSTALLED.load(Ordering::SeqCst) {
            super::set_blocking(true);
            return Ok(());
        }
        join_thread();

        // Wayland 的安全模型不允许客户端全局抓取键盘；XWayland 抓取也无法
        // 覆盖原生 Wayland 窗口，因此直接静默退化为全屏提醒。
        if is_wayland_session() {
            return Err("Wayland 不支持全局键盘抓取".to_string());
        }

        STOP_REQUESTED.store(false, Ordering::SeqCst);
        let (ready_tx, ready_rx) = mpsc::channel::<Result<(), String>>();

        let handle = std::thread::Builder::new()
            .name("hc-keyboard-x11".into())
            .spawn(move || unsafe {
                let Ok(xlib) = Xlib::open() else {
                    let _ = ready_tx.send(Err("无法加载 libX11".to_string()));
                    return;
                };

                let display = (xlib.XOpenDisplay)(ptr::null());
                if display.is_null() {
                    let _ = ready_tx.send(Err("无法连接 X11 显示服务".to_string()));
                    return;
                }

                // XTest 只用于转发音量键；扩展不可用时仍保留普通按键拦截。
                let mut xtest = XTest::open().ok();
                if let Some(test) = xtest.as_ref() {
                    let mut event_base = 0;
                    let mut error_base = 0;
                    let mut major = 0;
                    let mut minor = 0;
                    if (test.XTestQueryExtension)(
                        display,
                        &mut event_base,
                        &mut error_base,
                        &mut major,
                        &mut minor,
                    ) == 0
                    {
                        xtest = None;
                    }
                }

                let volume_keycodes = if xtest.is_some() {
                    collect_volume_keycodes(&xlib, display)
                } else {
                    Vec::new()
                };

                let root = (xlib.XDefaultRootWindow)(display);
                (xlib.XSelectInput)(display, root, KeyPressMask | KeyReleaseMask);
                let status = (xlib.XGrabKeyboard)(
                    display,
                    root,
                    0,
                    GRAB_MODE_ASYNC,
                    GRAB_MODE_ASYNC,
                    CURRENT_TIME,
                );
                if status != GRAB_SUCCESS {
                    (xlib.XCloseDisplay)(display);
                    let _ = ready_tx.send(Err("XGrabKeyboard 失败".to_string()));
                    return;
                }
                (xlib.XFlush)(display);

                INSTALLED.store(true, Ordering::SeqCst);
                super::set_blocking(true);
                let _ = ready_tx.send(Ok(()));

                let mut event: x11_dl::xlib::XEvent = std::mem::zeroed();
                while !STOP_REQUESTED.load(Ordering::SeqCst) {
                    while (xlib.XPending)(display) > 0 {
                        (xlib.XNextEvent)(display, &mut event);
                        let event_type = event.type_;
                        if event_type == KeyPress || event_type == KeyRelease {
                            let keycode = event.key.keycode as x11_dl::xlib::KeyCode;
                            if volume_keycodes.contains(&keycode) {
                                if let Some(test) = xtest.as_ref() {
                                    // XTest 合成事件同样遵循主动键盘抓取。先释放抓取，
                                    // 让音量键交给当前焦点窗口，发送后立即恢复拦截。
                                    (xlib.XUngrabKeyboard)(display, CURRENT_TIME);
                                    (test.XTestFakeKeyEvent)(
                                        display,
                                        keycode as libc::c_uint,
                                        if event_type == KeyPress { 1 } else { 0 },
                                        CURRENT_TIME,
                                    );
                                    (xlib.XFlush)(display);
                                    let status = (xlib.XGrabKeyboard)(
                                        display,
                                        root,
                                        0,
                                        GRAB_MODE_ASYNC,
                                        GRAB_MODE_ASYNC,
                                        CURRENT_TIME,
                                    );
                                    if status != GRAB_SUCCESS {
                                        INSTALLED.store(false, Ordering::SeqCst);
                                        break;
                                    }
                                    (xlib.XFlush)(display);
                                }
                            }
                        }
                    }

                    if STOP_REQUESTED.load(Ordering::SeqCst) {
                        break;
                    }

                    // 低频等待 X11 事件，停止请求最迟在一次轮询周期内生效。
                    let mut poll_fd = libc::pollfd {
                        fd: (xlib.XConnectionNumber)(display),
                        events: libc::POLLIN,
                        revents: 0,
                    };
                    libc::poll(&mut poll_fd, 1, 200);
                }

                (xlib.XUngrabKeyboard)(display, CURRENT_TIME);
                (xlib.XFlush)(display);
                (xlib.XCloseDisplay)(display);
                INSTALLED.store(false, Ordering::SeqCst);
                super::set_blocking(false);
            })
            .map_err(|error| format!("创建 X11 键盘拦截线程失败: {error}"))?;

        *THREAD
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = Some(handle);

        match ready_rx.recv_timeout(Duration::from_secs(3)) {
            Ok(Ok(())) => Ok(()),
            Ok(Err(error)) => {
                join_thread();
                Err(error)
            }
            Err(error) => {
                stop_unlocked();
                Err(format!("安装 X11 键盘抓取超时: {error}"))
            }
        }
    }

    pub fn stop() {
        stop_unlocked();
    }

    fn stop_unlocked() {
        STOP_REQUESTED.store(true, Ordering::SeqCst);
        INSTALLED.store(false, Ordering::SeqCst);
        join_thread();
    }

    fn is_wayland_session() -> bool {
        let session_type = std::env::var("XDG_SESSION_TYPE")
            .unwrap_or_default()
            .to_ascii_lowercase();
        if session_type == "wayland" {
            return true;
        }
        session_type.is_empty() && std::env::var_os("WAYLAND_DISPLAY").is_some()
    }

    unsafe fn collect_volume_keycodes(
        xlib: &Xlib,
        display: *mut x11_dl::xlib::Display,
    ) -> Vec<x11_dl::xlib::KeyCode> {
        const VOLUME_KEYSYMS: [&str; 3] = [
            "XF86AudioMute",
            "XF86AudioLowerVolume",
            "XF86AudioRaiseVolume",
        ];

        let mut keycodes = Vec::with_capacity(VOLUME_KEYSYMS.len());
        for name in VOLUME_KEYSYMS {
            let Ok(name) = CString::new(name) else {
                continue;
            };
            let keysym = (xlib.XStringToKeysym)(name.as_ptr());
            if keysym == 0 {
                continue;
            }
            let keycode = (xlib.XKeysymToKeycode)(display, keysym);
            if keycode != 0 && !keycodes.contains(&keycode) {
                keycodes.push(keycode);
            }
        }
        keycodes
    }
}

#[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "linux")))]
mod imp {
    pub fn is_installed() -> bool {
        false
    }

    pub fn start() -> Result<(), String> {
        Ok(())
    }

    pub fn stop() {}
}
