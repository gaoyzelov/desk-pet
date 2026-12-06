use std::time::{Duration, Instant};

use crate::platform::windows::system::{cpu_times, power_status};

const CPU_SAMPLE_INTERVAL: Duration = Duration::from_secs(2);
const BATTERY_SAMPLE_INTERVAL: Duration = Duration::from_secs(60);
const CPU_THRESHOLD: f32 = 85.0;
const ACTIVE_THRESHOLD: f32 = 90.0 * 60.0;
const GLOBAL_COOLDOWN: Duration = Duration::from_secs(8 * 60);

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum EnvSignal {
    Cpu,
    Battery,
    Tired,
}

pub struct Environment {
    enabled: bool,
    last_tick: Instant,
    last_cpu_check: Option<Instant>,
    last_battery_check: Option<Instant>,
    previous_cpu: Option<(u64, u64)>,
    high_cpu_samples: u8,
    battery_low_latched: bool,
    active_secs: f32,
    tired_latched: bool,
    last_signal: Option<Instant>,
    last_signal_at: [Option<Instant>; 3],
}

impl Default for Environment {
    fn default() -> Self {
        Self::new()
    }
}

impl Environment {
    pub fn new() -> Self {
        Self {
            enabled: true,
            last_tick: Instant::now(),
            last_cpu_check: None,
            last_battery_check: None,
            previous_cpu: None,
            high_cpu_samples: 0,
            battery_low_latched: false,
            active_secs: 0.0,
            tired_latched: false,
            last_signal: None,
            last_signal_at: [None; 3],
        }
    }

    pub fn set_enabled(&mut self, enabled: bool) {
        self.enabled = enabled;
        if !enabled {
            self.high_cpu_samples = 0;
            self.active_secs = 0.0;
            self.tired_latched = false;
            self.battery_low_latched = false;
        }
    }

    pub fn update(&mut self, now: Instant, system_idle: Duration) -> Option<EnvSignal> {
        let dt = now
            .duration_since(self.last_tick)
            .as_secs_f32()
            .clamp(0.0, 5.0);
        self.last_tick = now;
        if !self.enabled {
            return None;
        }

        if system_idle < Duration::from_secs(60) {
            self.active_secs += dt;
        } else if system_idle > Duration::from_secs(300) {
            self.active_secs = 0.0;
            self.tired_latched = false;
        }

        if self.can_emit(EnvSignal::Cpu, now)
            && self
                .last_cpu_check
                .is_none_or(|last| now.duration_since(last) >= CPU_SAMPLE_INTERVAL)
        {
            self.last_cpu_check = Some(now);
            if let Some(times) = cpu_times() {
                if let Some(previous) = self.previous_cpu {
                    let usage = cpu_usage(previous, times);
                    if usage >= CPU_THRESHOLD {
                        self.high_cpu_samples = self.high_cpu_samples.saturating_add(1);
                    } else {
                        self.high_cpu_samples = 0;
                    }
                    if self.high_cpu_samples >= 2 {
                        self.high_cpu_samples = 0;
                        return Some(self.emit(EnvSignal::Cpu, now));
                    }
                }
                self.previous_cpu = Some(times);
            }
        }

        if self.can_emit(EnvSignal::Battery, now)
            && self
                .last_battery_check
                .is_none_or(|last| now.duration_since(last) >= BATTERY_SAMPLE_INTERVAL)
        {
            self.last_battery_check = Some(now);
            if let Some(power) = power_status() {
                if !power.is_low() {
                    self.battery_low_latched = false;
                } else if !self.battery_low_latched {
                    self.battery_low_latched = true;
                    return Some(self.emit(EnvSignal::Battery, now));
                }
            }
        }

        if !self.tired_latched
            && self.active_secs >= ACTIVE_THRESHOLD
            && self.can_emit(EnvSignal::Tired, now)
        {
            self.tired_latched = true;
            return Some(self.emit(EnvSignal::Tired, now));
        }

        None
    }

    fn can_emit(&self, signal: EnvSignal, now: Instant) -> bool {
        if self
            .last_signal
            .is_some_and(|last| now.duration_since(last) < GLOBAL_COOLDOWN)
        {
            return false;
        }
        let index = match signal {
            EnvSignal::Cpu => 0,
            EnvSignal::Battery => 1,
            EnvSignal::Tired => 2,
        };
        let cooldown = match signal {
            EnvSignal::Cpu => Duration::from_secs(30 * 60),
            EnvSignal::Battery | EnvSignal::Tired => Duration::from_secs(60 * 60),
        };
        self.last_signal_at[index].is_none_or(|last| now.duration_since(last) >= cooldown)
    }

    fn emit(&mut self, signal: EnvSignal, now: Instant) -> EnvSignal {
        self.last_signal = Some(now);
        let index = match signal {
            EnvSignal::Cpu => 0,
            EnvSignal::Battery => 1,
            EnvSignal::Tired => 2,
        };
        self.last_signal_at[index] = Some(now);
        signal
    }
}

pub fn cpu_usage(previous: (u64, u64), current: (u64, u64)) -> f32 {
    let idle = current.0.saturating_sub(previous.0);
    let total = current.1.saturating_sub(previous.1);
    if total == 0 {
        0.0
    } else {
        (100.0 * (1.0 - idle as f32 / total as f32)).clamp(0.0, 100.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cpu_usage_is_percentage() {
        assert_eq!(cpu_usage((0, 0), (100, 100)), 0.0);
        assert!((cpu_usage((0, 0), (25, 100)) - 75.0).abs() < 0.01);
        assert_eq!(cpu_usage((100, 100), (100, 100)), 0.0);
    }

    #[test]
    fn disabled_environment_emits_nothing() {
        let mut env = Environment::new();
        env.set_enabled(false);
        let now = Instant::now();
        assert_eq!(env.update(now, Duration::ZERO), None);
    }

    #[test]
    fn global_cooldown_blocks_other_signals() {
        let mut env = Environment::new();
        let now = Instant::now();
        assert!(env.can_emit(EnvSignal::Cpu, now));
        env.emit(EnvSignal::Cpu, now);
        assert!(!env.can_emit(EnvSignal::Battery, now + Duration::from_secs(60)));
        assert!(env.can_emit(EnvSignal::Battery, now + Duration::from_secs(9 * 60)));
    }

    #[test]
    fn cpu_signal_has_its_own_cooldown() {
        let mut env = Environment::new();
        let now = Instant::now();
        env.emit(EnvSignal::Cpu, now);
        assert!(!env.can_emit(EnvSignal::Cpu, now + Duration::from_secs(10 * 60)));
        assert!(env.can_emit(EnvSignal::Cpu, now + Duration::from_secs(31 * 60)));
    }
}
