//! Lets code deep in the model reach the winit `ActiveEventLoop`, which winit only hands to
//! the handler callbacks. The pointer is set for the length of one callback and nothing else
//! can keep it: `with` runs a closure inside that window and returns `None` outside it.

use std::cell::Cell;
use std::ptr;

use winit::event_loop::ActiveEventLoop;

thread_local! {
    static CURRENT: Cell<*const ActiveEventLoop> = const { Cell::new(ptr::null()) };
}

/// Marks the loop as reachable until dropped. Nests: the previous value comes back on drop.
pub struct Scope {
    previous: *const ActiveEventLoop,
}

impl Scope {
    pub fn enter(event_loop: &ActiveEventLoop) -> Self {
        let previous = CURRENT.with(|c| c.replace(event_loop as *const _));
        Self { previous }
    }
}

impl Drop for Scope {
    fn drop(&mut self) {
        CURRENT.with(|c| c.set(self.previous));
    }
}

/// Runs `f` with the loop of the callback now running; `None` when called outside one.
pub fn with<R>(f: impl FnOnce(&ActiveEventLoop) -> R) -> Option<R> {
    let current = CURRENT.with(Cell::get);
    // SAFETY: a non-null pointer was stored by a live `Scope`, which borrows the loop for the
    // whole callback and clears the pointer on drop; this thread is the one running that callback.
    unsafe { current.as_ref() }.map(f)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn outside_a_callback_there_is_no_loop() {
        assert!(with(|_| ()).is_none());
    }
}
