//! Protocol chronology, independent of a compositor or file descriptor.
#[derive(Default)]
pub(super) struct Lifetime {
    pub generation: u64,
    reading: bool,
}
impl Lifetime {
    pub fn replace(&mut self) {
        self.generation = self.generation.wrapping_add(1);
        self.reading = false;
    }
    pub fn begin_drop(&mut self) -> bool {
        !std::mem::replace(&mut self.reading, true)
    }
    pub fn reading(&self) -> bool {
        self.reading
    }
    pub fn current(&self, generation: u64) -> bool {
        self.generation == generation
    }
}
pub(super) fn acknowledge(valid: bool, callback: Option<(bool, bool)>) -> bool {
    valid && callback == Some((false, true))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn stale_completion_after_cancel_or_window_replacement_is_invalid() {
        let mut s = Lifetime::default();
        s.replace();
        let a = s.generation;
        assert!(!s.reading()); // Leave before Drop cancels.
        s.replace();
        assert!(!s.current(a));
        let b = s.generation;
        assert!(s.begin_drop());
        assert!(!s.begin_drop());
        assert!(s.reading() && s.current(b)); // Leave after Drop is pointer-only.
        s.replace();
        assert!(!s.reading() && !s.current(b));
    }
    #[test]
    fn finishing_an_external_offer_requires_the_explicit_destination_receipt() {
        for valid in [true, false] {
            assert!(!acknowledge(valid, None));
            for propagate in [true, false] {
                for prevented in [true, false] {
                    assert_eq!(
                        acknowledge(valid, Some((propagate, prevented))),
                        valid && !propagate && prevented
                    );
                }
            }
        }
    }
}
