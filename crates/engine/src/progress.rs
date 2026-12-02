//! How far the work on this thread has got, for whoever is watching: the
//! analysis queue shows each track's own progress. A thread with nobody
//! watching reports to no one, at no cost beyond a thread-local look-up.

use std::cell::RefCell;

thread_local! {
    static SINK: RefCell<Option<Box<dyn Fn(f32)>>> = const { RefCell::new(None) };
}

/// Sends this thread's progress (0 to 1) to `sink`, or to no one.
pub fn watch(sink: Option<Box<dyn Fn(f32)>>) {
    SINK.with(|s| *s.borrow_mut() = sink);
}

/// Says how far the work has got, 0 to 1.
pub fn report(done: f32) {
    SINK.with(|s| {
        if let Some(f) = s.borrow().as_ref() {
            f(done.clamp(0.0, 1.0));
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU32, Ordering};
    use std::sync::Arc;

    #[test]
    fn reports_reach_the_watcher_only() {
        report(0.5); // nobody watching: nothing happens
        let seen = Arc::new(AtomicU32::new(0));
        let s = seen.clone();
        watch(Some(Box::new(move |x| s.store((x * 100.0) as u32, Ordering::Relaxed))));
        report(0.42);
        assert_eq!(seen.load(Ordering::Relaxed), 42);
        report(3.0);
        assert_eq!(seen.load(Ordering::Relaxed), 100);
        watch(None);
        report(0.1);
        assert_eq!(seen.load(Ordering::Relaxed), 100);
    }
}
