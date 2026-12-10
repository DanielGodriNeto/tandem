//! Idle-tab hibernation: which tabs are due (pure, clock injected) and the
//! timer thread that asks the event loop to check.

use std::time::{Duration, Instant};

use winit::event_loop::EventLoopProxy;

use crate::UserEvent;

const TICK: Duration = Duration::from_secs(30);

/// Hidden pages are paused (not unloaded) after this long, whatever the user setting.
pub const SUSPEND_MINUTES: u64 = 1;

/// Idle time under which memory pressure leaves a tab alone: the user has just left it.
const PRESSURE_MIN_IDLE: Duration = Duration::from_secs(3 * 60);

/// What the policy needs to know about one tab.
pub struct Candidate {
    pub id: u32,
    pub active: bool,
    pub pinned: bool,
    /// A web tab that currently owns an engine.
    pub live_web: bool,
    pub last_active: Instant,
    /// The page makes sound now.
    pub audible: bool,
    /// The page holds text typed into a form that nothing has sent yet.
    pub dirty: bool,
    /// Chance, per thousand, that the user returns to this tab's site (`reuse::NEUTRAL` if unknown).
    pub reuse: u32,
}

impl Candidate {
    /// Could be unloaded: a web tab nobody is looking at, holding nothing the user would miss.
    pub fn unloadable(&self) -> bool {
        self.live_web && !self.active && !self.pinned && !self.audible && !self.dirty
    }
}

/// What one tick should do.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Plan {
    /// Hidden pages to pause (they stay loaded).
    pub suspend: Vec<u32>,
    /// Tabs to unload.
    pub unload: Vec<u32>,
}

/// Ids of tabs idle for longer than `minutes` at `now`. 0 minutes = never.
/// Tabs with sound or unsent form text are never due.
pub fn due(tabs: &[Candidate], now: Instant, minutes: u64) -> Vec<u32> {
    if minutes == 0 {
        return Vec::new();
    }
    let limit = Duration::from_secs(minutes.saturating_mul(60));
    tabs.iter()
        .filter(|t| t.unloadable())
        .filter(|t| now.saturating_duration_since(t.last_active) > limit)
        .map(|t| t.id)
        .collect()
}

/// The tick's decision. Pausing follows `SUSPEND_MINUTES`; unloading follows the idle limit
/// and, when `used_mb` is over `ceiling_mb` (0 = no ceiling), also takes the tab idle the
/// longest, one per tick. A running download keeps every tab loaded.
pub fn plan(tabs: &[Candidate], now: Instant, minutes: u64, used_mb: u64, ceiling_mb: u64, downloading: bool) -> Plan {
    let suspend = due(tabs, now, SUSPEND_MINUTES);
    if downloading {
        return Plan { suspend, unload: Vec::new() };
    }
    let mut unload = due(tabs, now, minutes);
    if let Some(id) = over_budget(tabs, now, used_mb, ceiling_mb).filter(|id| !unload.contains(id)) {
        unload.push(id);
    }
    Plan { suspend, unload }
}

/// Reuse chances closer than this (per thousand) count as equal; then idle time decides.
const REUSE_BAND: u32 = 100;

/// The tab to unload to get under the memory ceiling: the one least likely to be reused, and
/// among similar chances the one idle the longest (past `PRESSURE_MIN_IDLE`). None when memory
/// is fine or nothing may be unloaded.
pub fn over_budget(tabs: &[Candidate], now: Instant, used_mb: u64, ceiling_mb: u64) -> Option<u32> {
    if ceiling_mb == 0 || used_mb <= ceiling_mb {
        return None;
    }
    tabs.iter()
        .filter(|t| t.unloadable())
        .filter(|t| now.saturating_duration_since(t.last_active) >= PRESSURE_MIN_IDLE)
        .min_by_key(|t| (t.reuse / REUSE_BAND, t.last_active))
        .map(|t| t.id)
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
            audible: false,
            dirty: false,
            reuse: crate::reuse::NEUTRAL,
        }
    }

    fn plan_for(tabs: &[Candidate], now: Instant, used_mb: u64, ceiling_mb: u64, downloading: bool) -> Plan {
        plan(tabs, now, 15, used_mb, ceiling_mb, downloading)
    }

    #[test]
    fn free_memory_candidates_skip_protected_tabs() {
        let now = Instant::now();
        let mut protected = [tab(1, 0, now), tab(2, 0, now), tab(3, 0, now), tab(4, 0, now), tab(5, 0, now)];
        protected[0].active = true;
        protected[1].pinned = true;
        protected[2].audible = true;
        protected[3].dirty = true;
        protected[4].live_web = false;
        assert!(protected.iter().all(|c| !c.unloadable()));
        assert!(tab(6, 0, now).unloadable());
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

    #[test]
    fn a_tab_with_sound_is_never_due() {
        let now = Instant::now();
        let mut loud = tab(1, 60, now);
        loud.audible = true;
        assert!(due(&[loud], now, 15).is_empty());
    }

    #[test]
    fn a_tab_with_unsent_form_text_is_never_due() {
        let now = Instant::now();
        let mut typing = tab(1, 60, now);
        typing.dirty = true;
        assert_eq!(due(&[typing, tab(2, 60, now)], now, 15), vec![2]);
    }

    #[test]
    fn a_download_keeps_every_tab_loaded_but_still_pauses_them() {
        let now = Instant::now();
        let p = plan_for(&[tab(1, 60, now)], now, 5000, 2048, true);
        assert_eq!(p, Plan { suspend: vec![1], unload: vec![] });
    }

    #[test]
    fn under_the_ceiling_only_the_timer_unloads() {
        let now = Instant::now();
        let tabs = [tab(1, 20, now), tab(2, 10, now)];
        assert_eq!(plan_for(&tabs, now, 1000, 2048, false).unload, vec![1]);
    }

    #[test]
    fn over_the_ceiling_the_longest_idle_tab_goes_first_one_per_tick() {
        let now = Instant::now();
        let tabs = [tab(1, 5, now), tab(2, 9, now), tab(3, 7, now)];
        assert_eq!(over_budget(&tabs, now, 3000, 2048), Some(2));
        assert_eq!(plan_for(&tabs, now, 3000, 2048, false).unload, vec![2]);
    }

    #[test]
    fn pressure_does_not_double_count_a_tab_the_timer_already_picked() {
        let now = Instant::now();
        let tabs = [tab(1, 30, now), tab(2, 5, now)];
        assert_eq!(plan_for(&tabs, now, 3000, 2048, false).unload, vec![1]);
    }

    #[test]
    fn pressure_spares_recent_protected_pinned_and_active_tabs() {
        let now = Instant::now();
        let mut loud = tab(1, 60, now);
        loud.audible = true;
        let mut typing = tab(2, 60, now);
        typing.dirty = true;
        let mut pinned = tab(3, 60, now);
        pinned.pinned = true;
        let mut active = tab(4, 60, now);
        active.active = true;
        let fresh = tab(5, 2, now);
        assert_eq!(over_budget(&[loud, typing, pinned, active, fresh], now, 9000, 2048), None);
    }

    #[test]
    fn a_zero_ceiling_means_no_pressure_policy() {
        let now = Instant::now();
        assert_eq!(over_budget(&[tab(1, 60, now)], now, 9000, 0), None);
    }

    #[test]
    fn over_the_ceiling_a_site_the_user_rarely_returns_to_goes_before_a_longer_idle_one() {
        let now = Instant::now();
        let mut loved = tab(1, 60, now);
        loved.reuse = 900;
        let mut forgotten = tab(2, 10, now);
        forgotten.reuse = 100;
        assert_eq!(over_budget(&[loved, forgotten], now, 3000, 2048), Some(2));
    }

    #[test]
    fn similar_reuse_chances_fall_back_to_the_longest_idle() {
        let now = Instant::now();
        let mut a = tab(1, 10, now);
        a.reuse = 410;
        let mut b = tab(2, 30, now);
        b.reuse = 480;
        assert_eq!(over_budget(&[a, b], now, 3000, 2048), Some(2));
    }

    #[test]
    fn a_low_reuse_chance_never_overrides_the_protections() {
        let now = Instant::now();
        let mut loud = tab(1, 60, now);
        loud.audible = true;
        loud.reuse = 0;
        let mut typing = tab(2, 60, now);
        typing.dirty = true;
        typing.reuse = 0;
        let mut ok = tab(3, 60, now);
        ok.reuse = 900;
        assert_eq!(plan_for(&[loud, typing, ok], now, 3000, 2048, false).unload, vec![3]);
        let mut low = tab(4, 60, now);
        low.reuse = 0;
        assert_eq!(plan_for(&[low], now, 3000, 2048, true), Plan { suspend: vec![4], unload: vec![] });
    }

    #[test]
    fn the_idle_timer_ignores_the_reuse_chance() {
        let now = Instant::now();
        let mut loved = tab(1, 20, now);
        loved.reuse = 1000;
        assert_eq!(due(&[loved], now, 15), vec![1]);
    }
}
