//! Timer and stopwatch. Set in the dashboard's Timer tab, shown live in the
//! pill (like an iPhone Live Activity) or as a ring in the small circle while
//! music plays. The timer rings with a banner and a sound.

use std::time::{Duration, Instant};

pub struct Clock {
    pub stopwatch: bool, // false: counting down
    pub focus: bool,     // a focus session (counts down, holds notifications)
    pub set: u64,        // timer length, seconds
    run_from: Option<Instant>,
    before: f64, // seconds counted before the current run
    pub gen: u64, // changes on every start/pause/reset: cancels old alarms
}

impl Default for Clock {
    fn default() -> Clock {
        Clock { stopwatch: false, focus: false, set: 300, run_from: None, before: 0.0, gen: 0 }
    }
}

impl Clock {
    pub fn running(&self) -> bool {
        self.run_from.is_some()
    }
    pub fn elapsed(&self) -> f64 {
        self.before + self.run_from.map_or(0.0, |t| t.elapsed().as_secs_f64())
    }
    /// Started and not reset: the pill shows it.
    pub fn live(&self) -> bool {
        self.running() || self.before > 0.0
    }
    pub fn remaining(&self) -> f64 {
        (self.set as f64 - self.elapsed()).max(0.0)
    }
    /// 0..1: the timer's part done, or the stopwatch's current minute.
    pub fn progress(&self) -> f64 {
        if self.stopwatch {
            (self.elapsed() % 60.0) / 60.0
        } else if self.set > 0 {
            1.0 - self.remaining() / self.set as f64
        } else {
            0.0
        }
    }
    pub fn start(&mut self) {
        if !self.running() {
            self.run_from = Some(Instant::now());
            self.gen += 1;
        }
    }
    pub fn pause(&mut self) {
        if let Some(t) = self.run_from.take() {
            self.before += t.elapsed().as_secs_f64();
            self.gen += 1;
        }
    }
    /// Carry on a run that started earlier (in a process before this one).
    pub fn resume(&mut self, set: u64, done: f64) {
        self.set = set;
        self.before = done;
        self.run_from = Some(Instant::now());
        self.gen += 1;
    }
    pub fn reset(&mut self) {
        self.run_from = None;
        self.before = 0.0;
        self.gen += 1;
    }
    /// The pill: 04:59 (a timer rounds up, like a phone does).
    pub fn short(&self) -> String {
        let s = if self.stopwatch { self.elapsed().floor() } else { self.remaining().ceil() };
        hms(s as u64)
    }
    /// The dashboard: the stopwatch also shows tenths.
    pub fn long(&self) -> String {
        if self.stopwatch {
            let e = self.elapsed();
            format!("{}.{}", hms(e.floor() as u64), ((e.fract() * 10.0).floor() as u64).min(9))
        } else {
            self.short()
        }
    }
    /// How long until a running timer rings.
    pub fn until_done(&self) -> Option<Duration> {
        (!self.stopwatch && self.running()).then(|| Duration::from_secs_f64(self.remaining()))
    }
}

pub fn hms(s: u64) -> String {
    if s >= 3600 {
        format!("{}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60)
    } else {
        format!("{:02}:{:02}", s / 60, s % 60)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn timer_counts_down() {
        let mut c = Clock { set: 90, ..Default::default() };
        assert_eq!(c.short(), "01:30");
        assert!(!c.live());
        c.start();
        assert!(c.live() && c.running());
        c.pause();
        assert!(c.live() && !c.running());
        c.reset();
        assert!(!c.live());
        assert_eq!(hms(3725), "1:02:05");
        c.stopwatch = true;
        assert_eq!(c.long(), "00:00.0");
    }
}
