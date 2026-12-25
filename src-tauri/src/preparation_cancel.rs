use std::io;
use std::sync::atomic::{AtomicU8, Ordering};

const PREPARING: u8 = 0;
const CANCELLED: u8 = 1;
const STARTING: u8 = 2;

#[derive(Default)]
pub struct LaunchCancellation(AtomicU8);

impl LaunchCancellation {
    pub fn cancel(&self) -> bool {
        self.0
            .compare_exchange(PREPARING, CANCELLED, Ordering::AcqRel, Ordering::Acquire)
            .is_ok()
    }

    pub fn is_cancelled(&self) -> bool {
        self.0.load(Ordering::Acquire) == CANCELLED
    }

    pub fn check(&self) -> io::Result<()> {
        if self.is_cancelled() {
            // Interrupted would make io::copy retry the read rather than aborting it.
            return Err(io::Error::other("launch preparation cancelled"));
        }
        Ok(())
    }

    pub fn begin_start(&self) -> bool {
        self.0
            .compare_exchange(PREPARING, STARTING, Ordering::AcqRel, Ordering::Acquire)
            .is_ok()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cancellation_and_start_are_mutually_exclusive() {
        let first = LaunchCancellation::default();
        assert!(first.cancel());
        assert!(!first.begin_start());
        assert!(first.check().is_err());
        let second = LaunchCancellation::default();
        assert!(second.begin_start());
        assert!(!second.cancel());
        assert!(second.check().is_ok());
    }
}
