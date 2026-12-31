//! Throughput, revenue and the next expected interruption.
use super::*;
use frontier_lab::market::quote;

impl App {
    pub(super) fn pulse(&mut self, c: &mut Canvas, net: i32) {
        let g = &self.g;
        let x = 1055;
        let end = 1394;
        c.card(Rect(1030, 440, 389, 257));
        let cap = g.capacity();
        let serve = g.served();
        let train = if g.fitting() { cap - serve } else { 0 };
        let short = serve < g.load();
        c.text(
            x,
            459,
            4,
            if g.development.active.is_some() {
                "Outside pilot"
            } else {
                "Lab activity"
            },
            NAVY,
        );
        c.right(
            end,
            461,
            2,
            &format!("{} / {cap} CU", train + serve),
            if short { RED } else { SKY },
        );
        c.progress(
            Rect(x, 498, 339, 12),
            (train + serve) as f32 / cap as f32,
            MINT,
        );
        let train_width = 339 * train / cap;
        c.round(Rect(x, 498, train_width, 12), 6, SKY);
        let idle = cap - train - serve;
        for (dx, label, n, col) in [
            (0, "Train", train, SKY),
            (115, "Serve", serve, MINT),
            (236, "Free", idle, MUTED),
        ] {
            c.oval(x + 5 + dx, 537, 5, 5, col);
            c.fit(x + 16 + dx, 526, 95, 2, &format!("{label} {n}"), col)
        }
        c.rect(x, 560, 339, 1, BORDER);
        if let Some(r) = &g.run {
            c.paragraph(Rect(x, 569, 338, 71), 1, r.phase_note(), MUTED);
        } else {
            c.text(x, 573, 2, "Daily costs", MUTED);
            c.right(end, 573, 2, &money(g.expenses()), NAVY);
            c.text(x, 603, 2, "API income", MUTED);
            c.right(end, 603, 2, &money(g.income()), MINT);
        }
        let q = quote(g.day);
        let (s, col, dest) = if short {
            (
                "Traffic lost    /    -1 reputation daily".to_string(),
                RED,
                Serving,
            )
        } else if let Some((d, event)) = g.event_forecast() {
            (
                format!("In {d}d    /    {event}"),
                if g.forecast_needs_attention() {
                    GOLD
                } else {
                    MUTED
                },
                Ledger,
            )
        } else if net < 0 && g.cash / -net < 15 {
            (
                format!("{} days of cash left", g.cash.max(0) / -net),
                RED,
                Ledger,
            )
        } else if g.tutorial <= 1 && g.run.is_none() {
            (
                if self.playing() {
                    "Time running. Space to pause"
                } else {
                    "Time pauses while you plan"
                }
                .into(),
                SKY,
                Help,
            )
        } else if g.run.is_some() {
            (
                format!("{} a day    /    {} active APIs", delta(net), g.apis.len()),
                SKY,
                Ledger,
            )
        } else {
            (
                format!("GPU prices    /    {}% of list", q.index),
                if q.index > 105 { GOLD } else { MINT },
                Compute,
            )
        };
        let bar = Rect(x - 4, 644, 347, 36);
        let over = self.hit(bar, Show(dest));
        c.round(bar, 12, mix(PAPER, col, if over { 45 } else { 24 }));
        c.oval(x + 14, 662, 4, 4, col);
        c.fit(x + 28, 651, 290, 2, &s, col);
        c.stroke(end - 16, 658, end - 12, 662, 2, col);
        c.stroke(end - 12, 662, end - 16, 666, 2, col)
    }
}
