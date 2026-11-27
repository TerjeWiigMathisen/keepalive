use windows::{
    core::*,
    Win32::UI::WindowsAndMessaging::*,
};
use windows::Win32::System::Power::{
    SetThreadExecutionState, ES_CONTINUOUS, 
    ES_DISPLAY_REQUIRED, ES_SYSTEM_REQUIRED,
};

fn main() -> Result<()> {
    unsafe {
        let prev = SetThreadExecutionState(
            ES_CONTINUOUS | ES_SYSTEM_REQUIRED | ES_DISPLAY_REQUIRED,
        );
        MessageBoxW(
            None,
            w!("Keep the screen on!"),
            w!("SetThreadExecutionState Win32 API"),
            MB_OK | MB_ICONINFORMATION,
        );
        SetThreadExecutionState(prev);
    }
    Ok(())
}