//! Idle-tab hibernation: which tabs are due (pure, clock injected) and the
//! timer thread that asks the event loop to check.

use std::time::{Duration, Instant};

use winit::event_loop::EventLoopProxy;

use crate::UserEvent;

const TICK: Duration = Duration::from_secs(30);

/// Hidden pages are paused (not unloaded) after this long, whatever the user setting.
pub const SUSPEND_MINUTES: u64 = 1;

/// What the policy needs to know about one tab.
pub struct Candidate {
    pub id: u32,
    pub active: bool,
    pub pinned: bool,
    /// A web tab that currently owns an engine.
    pub live_web: bool,
    pub last_active: Instant,
}

/// Ids of tabs idle for longer than `minutes` at `now`. 0 minutes = never.
pub fn due(tabs: &[Candidate], now: Instant, minutes: u64) -> Vec<u32> {
    if minutes == 0 {
        return Vec::new();
    }
    let limit = Duration::from_secs(minutes.saturating_mul(60));
    tabs.iter()
        .filter(|t| t.live_web && !t.active && !t.pinned)
        .filter(|t| now.saturating_duration_since(t.last_active) > limit)
        .map(|t| t.id)
        .collect()
}

/// Sends `UserEvent::Tick` every 30 s until the event loop is gone.
pub fn spawn_ticker(proxy: EventLoopProxy<UserEvent>) {
    std::thread::spawn(move || loop {
        std::thread::sleep(TICK);
        if proxy.send_event(UserEvent::Tick).is_err() {
            return;
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tab(id: u32, idle_min: u64, now: Instant) -> Candidate {
        Candidate {
            id,
            active: false,
            pinned: false,
            live_web: true,
            last_active: now - Duration::from_secs(idle_min * 60),
        }
    }

    #[test]
    fn selects_only_tabs_idle_longer_than_the_limit() {
        let now = Instant::now();
        let tabs = [tab(1, 20, now), tab(2, 10, now), tab(3, 15, now)];
        assert_eq!(due(&tabs, now, 15), vec![1]);
    }

    #[test]
    fn zero_minutes_means_never() {
        let now = Instant::now();
        assert!(due(&[tab(1, 999, now)], now, 0).is_empty());
    }

    #[test]
    fn skips_active_pinned_and_unloaded_tabs() {
        let now = Instant::now();
        let mut active = tab(1, 60, now);
        active.active = true;
        let mut pinned = tab(2, 60, now);
        pinned.pinned = true;
        let mut dead = tab(3, 60, now);
        dead.live_web = false;
        let ok = tab(4, 60, now);
        assert_eq!(due(&[active, pinned, dead, ok], now, 15), vec![4]);
    }
}
