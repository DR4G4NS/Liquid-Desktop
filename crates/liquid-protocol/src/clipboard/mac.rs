use super::{
    State, bounded_pipe,
    sequence::{self, Read, Source},
};
use objc2::{rc::autoreleasepool, sel};
use objc2_app_kit::{NSPasteboard, NSPasteboardAccessBehavior, NSPasteboardTypeString};
use objc2_foundation::{NSArray, NSObjectProtocol, NSString};
use std::{
    process::Command,
    sync::{Arc, Mutex},
    time::Duration,
};

struct MacSource;

impl Source for MacSource {
    fn generation(&self) -> sequence::Result<u64> {
        autoreleasepool(|_| {
            let board = NSPasteboard::generalPasteboard();
            // Background reads require an explicit system grant on versions
            // exposing the per-app setting. Never trigger or retry a privacy
            // prompt in a polling loop.
            if board.respondsToSelector(sel!(accessBehavior))
                && board.accessBehavior() != NSPasteboardAccessBehavior::AlwaysAllow
            {
                return Err(std::io::Error::from(std::io::ErrorKind::PermissionDenied).into());
            }
            Ok(board.changeCount() as u64)
        })
    }
    fn read(&self) -> sequence::Result<Read> {
        let allowed = autoreleasepool(|_| {
            let board = NSPasteboard::generalPasteboard();
            let concealed = NSString::from_str("org.nspasteboard.ConcealedType");
            let transient = NSString::from_str("org.nspasteboard.TransientType");
            let excluded = NSArray::from_slice(&[&*concealed, &*transient]);
            // AppKit exports a process-lifetime immutable string constant.
            let text = NSArray::from_slice(&[unsafe { NSPasteboardTypeString }]);
            board.availableTypeFromArray(&excluded).is_none()
                && board.availableTypeFromArray(&text).is_some()
        });
        if !allowed {
            return Ok(Read::Ignore);
        }
        // The system tool materializes the pasteboard representation outside
        // either interface. Only a new, approved text selection reaches it.
        let mut reader = Command::new("/usr/bin/pbpaste");
        reader
            .args(["-pboard", "general", "-Prefer", "txt"])
            .env_clear()
            .env("LC_ALL", "en_US.UTF-8");
        Ok(bounded_pipe::text(&mut reader, Duration::from_secs(1))?
            .map_or(Read::Ignore, Read::Text))
    }
}
pub(super) fn watch(shared: &Arc<Mutex<State>>) -> sequence::Result<()> {
    sequence::watch(shared, MacSource)
}
