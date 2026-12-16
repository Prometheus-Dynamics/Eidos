//! Named LED animation request node: `eidos:led.play`.
//!
//! Translates optional vision signals (`when`, `detections`, `ml`, `count`)
//! into a compact JSON animation request string suitable for publishing on
//! `led.queue` (`daedalus:pipeline.publish`).

use core::fmt::Write as _;

use daedalus::prelude::{NodeConfig, node};
use daedalus_cpu_author::Fault;

use crate::ml_infer::MlOutput;
use crate::types::Detections;

/// Configuration for `eidos:led.play`.
#[derive(Clone, Debug, PartialEq, NodeConfig)]
pub struct LedPlayConfig {
    #[port(
        default = "target",
        description = "Named LED animation (e.g. target, looking, tracking, mapping, idle, capture_ok).",
        label = "Animation",
        group = "LED",
        advanced = false
    )]
    pub animation: String,
    #[port(
        default = "",
        description = "Optional animation when inactive (empty releases the request).",
        label = "Fallback Animation",
        group = "LED",
        advanced = false
    )]
    pub else_animation: String,
    #[port(
        default = "replace",
        description = "Queue dispatch mode: replace, queue, interrupt, once, or clear.",
        label = "Queue Mode",
        group = "Queue",
        policy = "one_of:replace,queue,interrupt,once,clear",
        options = ["replace", "queue", "interrupt", "once", "clear"],
        advanced = false
    )]
    pub queue_mode: String,
    #[port(
        default = 50,
        min = 0,
        max = 100,
        description = "Request priority from 0 (lowest) to 100 (highest).",
        label = "Priority (0-100)",
        group = "Queue",
        advanced = false
    )]
    pub priority: i64,
    #[port(
        default = 450,
        min = 0,
        max = 60000,
        description = "Hold time-to-live in milliseconds before the request expires.",
        label = "Hold TTL (ms)",
        unit = "ms",
        group = "Queue",
        advanced = false
    )]
    pub ttl_ms: i64,
    #[port(
        default = 0,
        min = 0,
        max = 60000,
        description = "Optional one-shot duration in milliseconds (0 uses animation default).",
        label = "One-shot Duration (ms)",
        unit = "ms",
        group = "Queue",
        advanced = false
    )]
    pub duration_ms: i64,
    #[port(
        default = 100,
        min = 0,
        max = 100,
        description = "Requested LED brightness percentage (0-100).",
        label = "Brightness (%)",
        unit = "%",
        group = "LED",
        advanced = false
    )]
    pub brightness: i64,
    #[port(
        default = "",
        description = "Optional source tag identifying the requesting graph or stage.",
        label = "Source Tag",
        group = "Queue",
        advanced = false
    )]
    pub source: String,
}

impl Default for LedPlayConfig {
    fn default() -> Self {
        Self {
            animation: "target".to_owned(),
            else_animation: String::new(),
            queue_mode: "replace".to_owned(),
            priority: 50,
            ttl_ms: 450,
            duration_ms: 0,
            brightness: 100,
            source: String::new(),
        }
    }
}

/// Persistent edge-tracking and formatting scratch for `eidos:led.play`.
#[derive(Default)]
pub struct LedPlayState {
    prev_active: bool,
    edge_seq: u64,
    buf: String,
}

fn push_json_escaped(out: &mut String, s: &str) {
    out.push('"');
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                let _ = write!(out, "\\u{:04x}", c as u32);
            }
            c => out.push(c),
        }
    }
    out.push('"');
}

/// Requests or queues a named LED ring animation as a compact JSON command
/// string for `led.queue`.
#[node(
    id = "eidos:led.play",
    summary = "Requests or queues a named LED ring animation (led.queue)",
    inputs("when", "detections", "ml", "count", config = LedPlayConfig),
    outputs("command"),
    state(LedPlayState)
)]
pub fn led_play(
    when: Option<bool>,
    detections: Option<&Detections>,
    ml: Option<&MlOutput>,
    count: Option<i64>,
    config: LedPlayConfig,
    state: &mut LedPlayState,
) -> Result<String, Fault> {
    let any_wired = when.is_some() || detections.is_some() || ml.is_some() || count.is_some();
    let active = if !any_wired {
        true
    } else {
        when == Some(true)
            || detections.is_some_and(|d| !d.detections.items.is_empty())
            || ml.is_some_and(|m| !m.detections.is_empty() || !m.classes.is_empty())
            || count.is_some_and(|c| c > 0)
    };

    let rising_edge = active && !state.prev_active;
    if rising_edge {
        state.edge_seq = state.edge_seq.wrapping_add(1);
    }
    state.prev_active = active;

    let chosen = if active {
        config.animation.trim()
    } else {
        config.else_animation.trim()
    };
    let mode_raw = config.queue_mode.trim();
    let mode = if mode_raw.is_empty() {
        "replace"
    } else {
        mode_raw
    };
    let source = config.source.trim();
    let priority = config.priority.clamp(0, 100);
    let ttl_ms = config.ttl_ms.max(0);
    let duration_ms = config.duration_ms.max(0);
    let brightness = config.brightness.clamp(0, 100);
    let is_edge_mode = matches!(mode, "queue" | "interrupt" | "once");
    let trigger = if is_edge_mode { rising_edge } else { active };

    state.buf.clear();
    if state.buf.capacity() < 256 {
        state.buf.reserve(256 - state.buf.capacity());
    }
    let buf = &mut state.buf;
    if !chosen.is_empty() {
        buf.push_str("{\"animation\":");
        push_json_escaped(buf, chosen);
        buf.push_str(",\"mode\":");
        push_json_escaped(buf, mode);
        let _ = write!(
            buf,
            ",\"priority\":{priority},\"ttl_ms\":{ttl_ms},\"duration_ms\":{duration_ms},\"brightness\":{brightness},\"source\":"
        );
        push_json_escaped(buf, source);
        let _ = write!(
            buf,
            ",\"active\":{active},\"trigger\":{trigger},\"edge\":{}}}",
            state.edge_seq
        );
    } else {
        let release_mode = if mode == "clear" { "clear" } else { "release" };
        buf.push_str("{\"mode\":");
        push_json_escaped(buf, release_mode);
        buf.push_str(",\"source\":");
        push_json_escaped(buf, source);
        let _ = write!(buf, ",\"active\":false,\"edge\":{}}}", state.edge_seq);
    }
    Ok(buf.clone())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ml_infer::MlInferDetection2d;

    #[test]
    fn always_on_when_no_inputs_wired() {
        let mut state = LedPlayState::default();
        let cmd = led_play(None, None, None, None, LedPlayConfig::default(), &mut state)
            .expect("led_play");
        let v: serde_json::Value = serde_json::from_str(&cmd).expect("valid json");
        assert_eq!(v["animation"], "target");
        assert_eq!(v["mode"], "replace");
        assert_eq!(v["active"], true);
        assert_eq!(v["trigger"], true);
        assert_eq!(v["edge"], 1);
    }

    #[test]
    fn edge_modes_trigger_once_per_rising_edge() {
        let mut state = LedPlayState::default();
        let cfg = LedPlayConfig {
            animation: "capture_ok".to_owned(),
            queue_mode: "once".to_owned(),
            source: "cal".to_owned(),
            ..LedPlayConfig::default()
        };
        // Inactive initially -> release.
        let r0: serde_json::Value = serde_json::from_str(
            &led_play(Some(false), None, None, None, cfg.clone(), &mut state).unwrap(),
        )
        .unwrap();
        assert_eq!(r0["mode"], "release");
        assert_eq!(r0["active"], false);
        assert_eq!(r0["edge"], 0);

        // Rising edge -> trigger = true, edge = 1.
        let r1: serde_json::Value = serde_json::from_str(
            &led_play(Some(true), None, None, None, cfg.clone(), &mut state).unwrap(),
        )
        .unwrap();
        assert_eq!(r1["animation"], "capture_ok");
        assert_eq!(r1["mode"], "once");
        assert_eq!(r1["trigger"], true);
        assert_eq!(r1["edge"], 1);

        // Held true -> trigger = false, edge stays 1 (no queue spam at 120 Hz!).
        let r2: serde_json::Value = serde_json::from_str(
            &led_play(Some(true), None, None, None, cfg.clone(), &mut state).unwrap(),
        )
        .unwrap();
        assert_eq!(r2["trigger"], false);
        assert_eq!(r2["edge"], 1);

        // Drop then rise again -> trigger = true, edge = 2.
        let _ = led_play(Some(false), None, None, None, cfg.clone(), &mut state).unwrap();
        let r3: serde_json::Value =
            serde_json::from_str(&led_play(Some(true), None, None, None, cfg, &mut state).unwrap())
                .unwrap();
        assert_eq!(r3["trigger"], true);
        assert_eq!(r3["edge"], 2);
    }

    #[test]
    fn ml_and_count_and_fallback_animation() {
        let mut state = LedPlayState::default();
        let cfg = LedPlayConfig {
            animation: "tracking".to_owned(),
            else_animation: "looking".to_owned(),
            ..LedPlayConfig::default()
        };
        let empty_ml = MlOutput::default();
        let v0: serde_json::Value = serde_json::from_str(
            &led_play(
                None,
                None,
                Some(&empty_ml),
                Some(0),
                cfg.clone(),
                &mut state,
            )
            .unwrap(),
        )
        .unwrap();
        assert_eq!(v0["animation"], "looking");
        assert_eq!(v0["active"], false);

        let mut hit_ml = MlOutput::default();
        hit_ml.detections.push(MlInferDetection2d::default());
        let v1: serde_json::Value = serde_json::from_str(
            &led_play(None, None, Some(&hit_ml), Some(0), cfg, &mut state).unwrap(),
        )
        .unwrap();
        assert_eq!(v1["animation"], "tracking");
        assert_eq!(v1["active"], true);
    }
}
