//! Circuit core: balanced cross-training stations rotating movement
//! patterns (legs/push/pull/core/cardio), work/rest timing, density,
//! calorie estimate and a balance score. Deterministic, stdlib only.
#[derive(Clone, Copy, Debug)]
pub struct Input { pub stations: usize, pub work_sec: u32, pub rest_sec: u32, pub rounds: u32, pub level: u32 }
#[derive(Clone, Copy, Debug)]
pub struct Station { pub pattern: &'static str, pub exercise: &'static str, pub work: u32, pub rest: u32 }
#[derive(Clone, Debug)]
pub struct Report {
    pub stations: Vec<Station>, pub rounds: u32, pub total_sec: u32, pub work_total: u32,
    pub ratio: f64, pub density: f64, pub kcal: f64, pub balance: f64,
    pub patterns_covered: usize, pub recommendation: &'static str,
}
pub const ROUND_REST: u32 = 60;
const PATTERNS: [&str; 5] = ["legs", "push", "pull", "core", "cardio"];
const POOL: [[&str; 3]; 5] = [
    ["chair_squat", "squat", "jump_squat"],
    ["wall_pushup", "pushup", "diamond_pushup"],
    ["towel_row", "band_row", "pullup"],
    ["dead_bug", "plank", "hollow_hold"],
    ["march", "jumping_jack", "burpee"],
];
pub fn clock(sec: u32) -> String { format!("{}:{:02}", sec / 60, sec % 60) }
pub fn build(inp: Input) -> Report {
    let n = inp.stations.clamp(4, 12);
    let work = inp.work_sec.clamp(10, 90);
    let rest = inp.rest_sec.clamp(5, 60);
    let rounds = inp.rounds.clamp(1, 6);
    let level = inp.level.clamp(1, 3) as usize;
    let stations: Vec<Station> = (0..n).map(|i| {
        let p = i % 5;
        Station { pattern: PATTERNS[p], exercise: POOL[p][(i / 5 + level - 1) % 3], work, rest }
    }).collect();
    let per_round = n as u32 * work + (n as u32 - 1) * rest;
    let total_sec = rounds * per_round + (rounds - 1) * ROUND_REST;
    let work_total = rounds * n as u32 * work;
    let ratio = work as f64 / rest as f64;
    let density = work_total as f64 / total_sec as f64;
    let met = [6.0, 8.0, 10.0][level - 1];
    let kcal = met * 3.5 * 70.0 / 200.0 * (work_total as f64 / 60.0);
    let mut covered = [false; 5];
    for i in 0..n { covered[i % 5] = true; }
    let patterns_covered = covered.iter().filter(|c| **c).count();
    let balance = (patterns_covered as f64 / 5.0 * 70.0 + (30.0 - (ratio - 2.0).abs() * 10.0).clamp(0.0, 30.0)).clamp(0.0, 100.0);
    let recommendation = if density > 0.75 { "dense" } else if density >= 0.5 { "balanced" } else { "gentle" };
    Report { stations, rounds, total_sec, work_total, ratio, density, kcal, balance, patterns_covered, recommendation }
}
pub fn demo_input() -> Input { Input { stations: 8, work_sec: 40, rest_sec: 20, rounds: 3, level: 2 } }
fn num_after(text: &str, key: &str) -> Option<f64> {
    let pat = format!("\"{}\"", key);
    let i = text.find(&pat)? + pat.len();
    let rest = &text[i..];
    let colon = rest.find(':')?;
    let s = rest[colon + 1..].trim_start();
    let end = s.find(|c: char| !(c.is_ascii_digit() || c == '.' || c == '-')).unwrap_or(s.len());
    s[..end].parse::<f64>().ok()
}
/// Parse {"stations":8,"work_sec":40,"rest_sec":20,"rounds":3,"level":2}
pub fn parse_input(text: &str) -> Input {
    let d = demo_input();
    Input {
        stations: num_after(text, "stations").map(|v| v as usize).unwrap_or(d.stations),
        work_sec: num_after(text, "work_sec").map(|v| v as u32).unwrap_or(d.work_sec),
        rest_sec: num_after(text, "rest_sec").map(|v| v as u32).unwrap_or(d.rest_sec),
        rounds: num_after(text, "rounds").map(|v| v as u32).unwrap_or(d.rounds),
        level: num_after(text, "level").map(|v| v as u32).unwrap_or(d.level),
    }
}
pub fn report_json(r: &Report) -> String {
    let stations: Vec<String> = r.stations.iter()
        .map(|s| format!("{{\"k\":\"{}\",\"p\":\"{}\",\"work\":{},\"rest\":{}}}", s.exercise, s.pattern, s.work, s.rest)).collect();
    let values: Vec<String> = r.stations.iter().map(|s| s.work.to_string()).collect();
    let labels: Vec<String> = r.stations.iter().map(|s| format!("\"{}\"", s.pattern)).collect();
    format!(
        "{{\"metrics\":[{{\"k\":\"total\",\"v\":\"{}\"}},{{\"k\":\"ratio\",\"v\":\"{:.1}:1\"}},{{\"k\":\"density\",\"v\":\"{:.0}%\"}},{{\"k\":\"kcal\",\"v\":\"{:.0}\"}}],\"rows\":[{{\"k\":\"work_total\",\"v\":\"{}\"}},{{\"k\":\"round_rest\",\"v\":\"{}s\"}},{{\"k\":\"balance\",\"v\":\"{:.0}\"}},{{\"k\":\"patterns\",\"v\":\"{}/5\"}},{{\"k\":\"recommendation\",\"v\":\"@rec_{}\"}}],\"hero\":{{\"values\":[{}],\"labels\":[{}]}},\"stations\":[{}],\"rounds\":{}}}",
        clock(r.total_sec), r.ratio, r.density * 100.0, r.kcal, clock(r.work_total), ROUND_REST,
        r.balance, r.patterns_covered, r.recommendation, values.join(","), labels.join(","), stations.join(","), r.rounds)
}
pub fn demo_json() -> String { report_json(&build(demo_input())) }
