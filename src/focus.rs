pub enum FocusOutcome {
    Focused,
    NotFound,
    PermissionDenied,
}

#[cfg(target_os = "macos")]
pub fn focus_existing_window(app_name: &str, app_command: &str, project_name: &str) -> FocusOutcome {
    macos::focus_existing_window(app_name, app_command, project_name)
}

#[cfg(not(target_os = "macos"))]
pub fn focus_existing_window(
    _app_name: &str,
    _app_command: &str,
    _project_name: &str,
) -> FocusOutcome {
    FocusOutcome::NotFound
}

#[cfg(target_os = "macos")]
mod macos {
    use std::ffi::{c_char, c_void, CString};
    use std::ptr;

    use objc2_app_kit::{NSApplicationActivationOptions, NSWorkspace};

    use super::FocusOutcome;

    type CFTypeRef = *const c_void;
    type CFArrayRef = *const c_void;
    type CFStringRef = *const c_void;
    type CFTypeID = usize;
    type CFIndex = isize;
    type CFStringEncoding = u32;
    type AXError = i32;

    const K_CF_STRING_ENCODING_UTF8: CFStringEncoding = 0x0800_0100;
    const K_AX_ERROR_SUCCESS: AXError = 0;

    #[link(name = "ApplicationServices", kind = "framework")]
    extern "C" {
        fn AXIsProcessTrusted() -> bool;
        fn AXUIElementCreateApplication(pid: i32) -> CFTypeRef;
        fn AXUIElementCopyAttributeValue(
            element: CFTypeRef,
            attribute: CFStringRef,
            value: *mut CFTypeRef,
        ) -> AXError;
        fn AXUIElementPerformAction(element: CFTypeRef, action: CFStringRef) -> AXError;
    }

    #[link(name = "CoreFoundation", kind = "framework")]
    extern "C" {
        fn CFRelease(cf: CFTypeRef);
        fn CFGetTypeID(cf: CFTypeRef) -> CFTypeID;
        fn CFStringGetTypeID() -> CFTypeID;
        fn CFArrayGetTypeID() -> CFTypeID;
        fn CFArrayGetCount(the_array: CFArrayRef) -> CFIndex;
        fn CFArrayGetValueAtIndex(the_array: CFArrayRef, idx: CFIndex) -> CFTypeRef;
        fn CFStringCreateWithCString(
            alloc: CFTypeRef,
            c_str: *const c_char,
            encoding: CFStringEncoding,
        ) -> CFStringRef;
        fn CFStringGetLength(the_string: CFStringRef) -> CFIndex;
        fn CFStringGetMaximumSizeForEncoding(
            length: CFIndex,
            encoding: CFStringEncoding,
        ) -> CFIndex;
        fn CFStringGetCString(
            the_string: CFStringRef,
            buffer: *mut c_char,
            buffer_size: CFIndex,
            encoding: CFStringEncoding,
        ) -> bool;
    }

    struct CfRef(CFTypeRef);

    impl Drop for CfRef {
        fn drop(&mut self) {
            if !self.0.is_null() {
                unsafe { CFRelease(self.0) };
            }
        }
    }

    fn cf_string(s: &str) -> Option<CfRef> {
        let cstr = CString::new(s).ok()?;
        let ptr = unsafe { CFStringCreateWithCString(ptr::null(), cstr.as_ptr(), K_CF_STRING_ENCODING_UTF8) };
        if ptr.is_null() {
            None
        } else {
            Some(CfRef(ptr))
        }
    }

    fn read_cf_string(cf: CFTypeRef) -> Option<String> {
        if cf.is_null() || unsafe { CFGetTypeID(cf) != CFStringGetTypeID() } {
            return None;
        }
        let len = unsafe { CFStringGetLength(cf) };
        let max_size = unsafe { CFStringGetMaximumSizeForEncoding(len, K_CF_STRING_ENCODING_UTF8) } + 1;
        if max_size <= 0 {
            return None;
        }
        let mut buf = vec![0u8; max_size as usize];
        let ok = unsafe {
            CFStringGetCString(
                cf,
                buf.as_mut_ptr().cast::<c_char>(),
                max_size,
                K_CF_STRING_ENCODING_UTF8,
            )
        };
        if !ok {
            return None;
        }
        let end = buf.iter().position(|&b| b == 0).unwrap_or(buf.len());
        String::from_utf8(buf[..end].to_vec()).ok()
    }

    fn matches_app(
        localized: &str,
        bundle_id: &str,
        app_name: &str,
        cmd_bin: &str,
    ) -> bool {
        let loc = localized.to_lowercase();
        let bid = bundle_id.to_lowercase();
        for raw in [app_name, cmd_bin] {
            let needle = raw.trim().to_lowercase();
            if needle.is_empty() {
                continue;
            }
            if loc == needle || bid == needle {
                return true;
            }
            if needle.len() >= 3 && (loc.contains(&needle) || bid.contains(&needle)) {
                return true;
            }
        }
        false
    }

    pub fn focus_existing_window(
        app_name: &str,
        app_command: &str,
        project_name: &str,
    ) -> FocusOutcome {
        if unsafe { !AXIsProcessTrusted() } {
            return FocusOutcome::PermissionDenied;
        }

        let cmd_bin = app_command.split_whitespace().next().unwrap_or("");
        let target = project_name.to_lowercase();
        let my_pid = std::process::id() as i32;

        let Some(windows_attr) = cf_string("AXWindows") else {
            return FocusOutcome::NotFound;
        };
        let Some(title_attr) = cf_string("AXTitle") else {
            return FocusOutcome::NotFound;
        };
        let Some(raise_action) = cf_string("AXRaise") else {
            return FocusOutcome::NotFound;
        };

        let workspace = NSWorkspace::sharedWorkspace();
        let running = workspace.runningApplications();

        for app in running.iter() {
            let pid = app.processIdentifier();
            if pid <= 0 || pid == my_pid {
                continue;
            }

            let localized = app
                .localizedName()
                .map(|s| s.to_string())
                .unwrap_or_default();
            let bundle_id = app
                .bundleIdentifier()
                .map(|s| s.to_string())
                .unwrap_or_default();

            if !matches_app(&localized, &bundle_id, app_name, cmd_bin) {
                continue;
            }

            let ax_app = unsafe { AXUIElementCreateApplication(pid) };
            if ax_app.is_null() {
                continue;
            }
            let ax_app = CfRef(ax_app);

            let mut windows_val: CFTypeRef = ptr::null();
            let err = unsafe { AXUIElementCopyAttributeValue(ax_app.0, windows_attr.0, &mut windows_val) };
            if err != K_AX_ERROR_SUCCESS || windows_val.is_null() {
                continue;
            }
            let windows_ref = CfRef(windows_val);

            if unsafe { CFGetTypeID(windows_ref.0) != CFArrayGetTypeID() } {
                continue;
            }

            let count = unsafe { CFArrayGetCount(windows_ref.0) };
            for i in 0..count {
                let win = unsafe { CFArrayGetValueAtIndex(windows_ref.0, i) };
                if win.is_null() {
                    continue;
                }
                let mut title_val: CFTypeRef = ptr::null();
                let terr = unsafe { AXUIElementCopyAttributeValue(win, title_attr.0, &mut title_val) };
                if terr != K_AX_ERROR_SUCCESS || title_val.is_null() {
                    continue;
                }
                let title_ref = CfRef(title_val);
                if let Some(title) = read_cf_string(title_ref.0) {
                    if title.to_lowercase().contains(&target) {
                        unsafe {
                            let _ = AXUIElementPerformAction(win, raise_action.0);
                        }
                        #[allow(deprecated)]
                        let _ = app.activateWithOptions(
                            NSApplicationActivationOptions::ActivateIgnoringOtherApps,
                        );
                        return FocusOutcome::Focused;
                    }
                }
            }
        }

        FocusOutcome::NotFound
    }
}
