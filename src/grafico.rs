use crate::nucleo::{build_plan, Routine};

/// Turquoise walking trail with distance markers + weekly ramp bars.
/// Deterministic byte-for-byte for the demo routine.
pub fn chart_svg(routine: &Routine) -> String {
    let p = build_plan(routine).expect("demo routine is valid");
    let mut out = String::new();
    out.push_str("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 880 460\" role=\"img\" aria-label=\"Gradual walking trail with distance markers\">\n");
    out.push_str("<rect width=\"880\" height=\"460\" fill=\"#03211d\"/><text x=\"40\" y=\"46\" font-family=\"monospace\" font-size=\"24\" font-weight=\"700\" fill=\"#ecfdf5\">ARA 1111 — Gradual trail, week by week</text>\n");
    // Winding trail.
    out.push_str("<path d=\"M70 330 C 220 210, 300 360, 440 250 S 680 150, 810 190\" fill=\"none\" stroke=\"#2dd4bf\" stroke-width=\"14\" stroke-linecap=\"round\" stroke-dasharray=\"2 26\"/>\n");
    out.push_str("<path d=\"M70 330 C 220 210, 300 360, 440 250 S 680 150, 810 190\" fill=\"none\" stroke=\"#14b8a6\" stroke-width=\"4\" stroke-linecap=\"round\" opacity=\"0.55\"/>\n");
    // Markers placed along the trail (fixed anchor points, labels from the plan).
    let anchors = [(70.0, 330.0), (300.0, 322.0), (520.0, 205.0), (810.0, 190.0)];
    for (m, (x, y)) in p.markers.iter().zip(anchors.iter()) {
        out.push_str(&format!(
            "<circle cx=\"{:.0}\" cy=\"{:.0}\" r=\"17\" fill=\"#0d9488\" stroke=\"#99f6e4\" stroke-width=\"3\"/>",
            x, y
        ));
        out.push_str(&format!(
            "<text x=\"{:.0}\" y=\"{:.0}\" text-anchor=\"middle\" font-family=\"monospace\" font-size=\"15\" font-weight=\"700\" fill=\"#04201d\">{}%</text>",
            x,
            y + 5.0,
            m.at_percent
        ));
        out.push_str(&format!(
            "<text x=\"{:.0}\" y=\"{:.0}\" text-anchor=\"middle\" font-family=\"monospace\" font-size=\"15\" fill=\"#99f6e4\">{} min · {:.2} km</text>\n",
            x,
            y + 44.0,
            m.at_minute,
            m.at_km
        ));
    }
    // Weekly ramp bars.
    for (i, w) in p.weeks.iter().enumerate() {
        let x = 70 + i * 200;
        let h = w.minutes_per_session as f64 / 45.0 * 90.0;
        out.push_str(&format!(
            "<rect x=\"{}\" y=\"{:.1}\" width=\"130\" height=\"{:.1}\" rx=\"10\" fill=\"#2dd4bf\"/>",
            x,
            440.0 - h,
            h
        ));
        out.push_str(&format!(
            "<text x=\"{}\" y=\"{:.1}\" font-family=\"monospace\" font-size=\"16\" font-weight=\"700\" fill=\"#ecfdf5\">W{} {} min</text>\n",
            x,
            432.0 - h,
            w.week,
            w.minutes_per_session
        ));
    }
    out.push_str("</svg>\n");
    out
}
