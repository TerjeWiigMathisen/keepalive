#![no_std]
#![no_main]

use core::ptr;

    unsafe extern "system" {
        fn SetThreadExecutionState(esFlags: u32) -> u32;
        fn ExitProcess(uExitCode: u32) -> !;
        fn MessageBoxA(
            hWnd: *mut u8,
            lpText: *const u8,
            lpCaption: *const u8,
            uType: u32,
        ) -> i32;
    }

#[allow(non_snake_case)]
// Define WinMain as the actual symbol
#[unsafe(no_mangle)]
pub unsafe extern "system" fn WinMain(
    _hInstance: *mut u8,
    _hPrevInstance: *mut u8,
    _lpCmdLine: *mut u8,
    _nCmdShow: i32,
) -> i32
{
    const ES_CONTINUOUS: u32 = 0x80000000;
    const ES_SYSTEM_REQUIRED: u32 = 0x00000001;
    const MB_OK: u32 = 0x00000000;

    unsafe {
        SetThreadExecutionState(ES_CONTINUOUS | ES_SYSTEM_REQUIRED);

        const TEXT: &[u8; 24] = b"Keepalive is running...\0";
        const CAPTION: &[u8; 15] = b"Keepalive Tool\0";

        MessageBoxA(ptr::null_mut(), TEXT.as_ptr(), CAPTION.as_ptr(), MB_OK);
        ExitProcess(0);
    }
}
#[panic_handler]
fn panic(_info: &core::panic::PanicInfo) -> ! {
    loop {}
}
