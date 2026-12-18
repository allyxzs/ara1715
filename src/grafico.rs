use crate::nucleo::{build, clock, demo_input};
/// Deterministic station-loop chart of the demo circuit.
pub fn grafico_svg() -> String {
    let r = build(demo_input());
    let n = r.stations.len();
    let (cx, cy, rad) = (380.0f64, 225.0f64, 128.0f64);
    let mut s = String::from("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 760 450\"><rect width=\"760\" height=\"450\" rx=\"24\" fill=\"#07110d\"/><text x=\"36\" y=\"52\" font-family=\"sans-serif\" font-size=\"26\" font-weight=\"700\" fill=\"#ecfdf5\">ARA 1715 — Circuit station loop</text>");
    s += &format!("<text x=\"36\" y=\"84\" font-family=\"sans-serif\" font-size=\"16\" fill=\"#9fc7b4\">{} stations · {} rounds · work:rest {:.1}:1 · {:.0} kcal est.</text>", n, r.rounds, r.ratio, r.kcal);
    s += &format!("<circle cx=\"{:.0}\" cy=\"{:.0}\" r=\"{:.0}\" fill=\"none\" stroke=\"#34d399\" stroke-width=\"3\" stroke-dasharray=\"7 9\" opacity=\"0.55\"/>", cx, cy, rad);
    for (i, st) in r.stations.iter().enumerate() {
        let a = -std::f64::consts::FRAC_PI_2 + i as f64 * 2.0 * std::f64::consts::PI / n as f64;
        let (x, y) = (cx + rad * a.cos(), cy + rad * a.sin());
        s += &format!("<circle cx=\"{:.0}\" cy=\"{:.0}\" r=\"36\" fill=\"#34d399\" opacity=\"{:.2}\"/><text x=\"{:.0}\" y=\"{:.0}\" font-family=\"sans-serif\" font-size=\"18\" font-weight=\"800\" fill=\"#052e1f\" text-anchor=\"middle\">{}</text><text x=\"{:.0}\" y=\"{:.0}\" font-family=\"sans-serif\" font-size=\"12\" fill=\"#052e1f\" text-anchor=\"middle\">{}</text>",
            x, y, 0.45 + i as f64 * 0.07, x, y - 1.0, i + 1, x, y + 16.0, st.pattern);
    }
    s += &format!("<text x=\"{:.0}\" y=\"{:.0}\" font-family=\"sans-serif\" font-size=\"44\" font-weight=\"800\" fill=\"#34d399\" text-anchor=\"middle\">{}</text><text x=\"{:.0}\" y=\"{:.0}\" font-family=\"sans-serif\" font-size=\"15\" fill=\"#9fc7b4\" text-anchor=\"middle\">total time</text></svg>\n",
        cx, cy + 2.0, clock(r.total_sec), cx, cy + 28.0);
    s
}
