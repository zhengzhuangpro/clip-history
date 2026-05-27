#[repr(C)]
struct ProcessSerialNumber {
    high_long: u32,
    low_long: u32,
}

#[allow(non_upper_case_globals)]
const kCurrentProcess: u32 = 2;
#[allow(non_upper_case_globals)]
const kProcessTransformToUIElementApplication: i32 = 4;
#[allow(non_upper_case_globals)]
const kProcessTransformToForegroundApplication: i32 = 1;

#[link(name = "ApplicationServices", kind = "framework")]
extern "C" {
    fn TransformProcessType(psn: *const ProcessSerialNumber, transform_state: i32) -> i32;
}

pub fn hide_dock_icon() {
    unsafe {
        let psn = ProcessSerialNumber {
            high_long: 0,
            low_long: kCurrentProcess,
        };
        TransformProcessType(&psn, kProcessTransformToUIElementApplication);
    }
}

pub fn show_dock_icon() {
    unsafe {
        let psn = ProcessSerialNumber {
            high_long: 0,
            low_long: kCurrentProcess,
        };
        TransformProcessType(&psn, kProcessTransformToForegroundApplication);
    }
}
