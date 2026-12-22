use std::io;

use windows_sys::Win32::System::Threading::{
    GetCurrentProcess, GetPriorityClass, HIGH_PRIORITY_CLASS, SetPriorityClass,
};

/// Runs this process at high priority until dropped. At normal priority, other
/// busy programs can delay motor commands past the control deadline.
pub(crate) struct HighPriority {
    previous: u32,
}

impl HighPriority {
    pub(crate) fn raise() -> io::Result<Self> {
        let previous = priority_class()?;
        set_priority_class(HIGH_PRIORITY_CLASS)?;
        Ok(Self { previous })
    }
}

impl Drop for HighPriority {
    fn drop(&mut self) {
        let _ = set_priority_class(self.previous);
    }
}

fn priority_class() -> io::Result<u32> {
    // SAFETY: the current-process pseudo-handle is always valid.
    match unsafe { GetPriorityClass(GetCurrentProcess()) } {
        0 => Err(io::Error::last_os_error()),
        class => Ok(class),
    }
}

fn set_priority_class(class: u32) -> io::Result<()> {
    // SAFETY: the current-process pseudo-handle is always valid.
    match unsafe { SetPriorityClass(GetCurrentProcess(), class) } {
        0 => Err(io::Error::last_os_error()),
        _ => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn priority_is_high_only_while_held() {
        let before = priority_class().unwrap();
        let guard = HighPriority::raise().unwrap();
        assert_eq!(priority_class().unwrap(), HIGH_PRIORITY_CLASS);
        drop(guard);
        assert_eq!(priority_class().unwrap(), before);
    }
}
