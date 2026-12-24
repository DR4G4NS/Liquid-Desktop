//! Check the OS change counter on both sides of a read. Only retry transient
//! contention on the same generation, within a fixed budget.
#[cfg(any(windows, target_os = "macos"))]
use super::{State, WatchStatus};
use std::error::Error;
#[cfg(any(windows, target_os = "macos"))]
use std::sync::{Arc, Mutex};
#[cfg(any(windows, target_os = "macos"))]
use std::time::{Duration, Instant};

pub(super) enum Read {
    Text(Vec<u8>),
    Ignore,
    #[cfg(any(windows, test))]
    Busy,
}
pub(super) type Result<T> = std::result::Result<T, Box<dyn Error>>;
pub(super) trait Source {
    fn generation(&self) -> Result<u64>;
    fn read(&self) -> Result<Read>;
}

struct Sampler {
    generation: u64,
    remaining: u8,
}
impl Sampler {
    fn new(source: &impl Source) -> Result<Self> {
        Ok(Self {
            generation: source.generation()?,
            remaining: 0,
        })
    }
    fn next(&mut self, source: &impl Source) -> Result<Option<Vec<u8>>> {
        let generation = source.generation()?;
        if generation != self.generation {
            self.generation = generation;
            self.remaining = 4;
        }
        if self.remaining == 0 {
            return Ok(None);
        }
        self.remaining -= 1;
        match source.read()? {
            #[cfg(any(windows, test))]
            Read::Busy => Ok(None),
            result => {
                self.remaining = 0;
                match result {
                    Read::Text(bytes) if source.generation()? == generation => Ok(Some(bytes)),
                    _ => Ok(None),
                }
            }
        }
    }
}

#[cfg(any(windows, target_os = "macos"))]
pub(super) fn watch(state: &Arc<Mutex<State>>, source: impl Source) -> Result<()> {
    let mut sampler = Sampler::new(&source)?;
    {
        let mut s = state.lock().unwrap_or_else(|e| e.into_inner());
        if s.phase != WatchStatus::Starting {
            return Ok(());
        }
        s.phase = WatchStatus::Watching;
    }
    loop {
        {
            let mut s = state.lock().unwrap_or_else(|e| e.into_inner());
            if s.phase != WatchStatus::Watching {
                break;
            }
            s.expire(Instant::now());
        }
        if let Some(bytes) = sampler.next(&source)? {
            state
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .offer(&bytes, Instant::now());
        }
        std::thread::park_timeout(Duration::from_millis(250));
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;
    struct Fake {
        generation: Cell<u64>,
        action: Cell<u8>,
        reads: Cell<u8>,
    }
    impl Source for Fake {
        fn generation(&self) -> Result<u64> {
            Ok(self.generation.get())
        }
        fn read(&self) -> Result<Read> {
            self.reads.set(self.reads.get() + 1);
            Ok(match self.action.get() {
                0 => Read::Busy,
                1 => Read::Ignore,
                2 => {
                    self.generation.set(self.generation.get() + 1);
                    Read::Text(b"stale".to_vec())
                }
                _ => Read::Text(b"current".to_vec()),
            })
        }
    }
    #[test]
    fn skips_existing_and_stale_contents_and_bounds_contended_reads() {
        let source = Fake {
            generation: Cell::new(4),
            action: Cell::new(0),
            reads: Cell::new(0),
        };
        let mut sampler = Sampler::new(&source).unwrap();
        assert!(sampler.next(&source).unwrap().is_none());
        assert_eq!(source.reads.get(), 0);
        source.generation.set(5);
        for _ in 0..10 {
            assert!(sampler.next(&source).unwrap().is_none());
        }
        assert_eq!(source.reads.get(), 4);
        source.generation.set(6);
        source.action.set(2);
        assert!(sampler.next(&source).unwrap().is_none());
        source.action.set(3);
        assert_eq!(
            sampler.next(&source).unwrap().as_deref(),
            Some(&b"current"[..])
        );
        assert!(sampler.next(&source).unwrap().is_none());
        source.generation.set(8);
        source.action.set(1);
        assert!(sampler.next(&source).unwrap().is_none());
    }
}
