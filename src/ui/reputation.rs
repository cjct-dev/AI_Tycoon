use super::*;
use frontier_lab::reputation::{BASE_REPUTATION, HISTORY_LIMIT};

fn impact(c: &mut Canvas, g: &Game) {
    c.round(Rect(170, 157, 454, 321), 16, INSET);
    c.text(192, 175, 4, "Your score", NAVY);
    c.right(601, 167, 6, &format!("{} / 100", g.rep), SKY);
    c.progress(Rect(193, 214, 408, 11), g.rep as f32 / 100., SKY);
    let rate = g.customer_spending(100.).round() as i32;
    c.paragraph(
        Rect(192, 241, 409, 46),
        2,
        &format!(
            "API customers spend {rate}% of the normal rate. At {BASE_REPUTATION} reputation they pay 100%."
        ),
        NAVY,
    );
    let income = g.income();
    let reference = g.reference_income();
    let difference = income - reference;
    let baseline = format!("At {BASE_REPUTATION} reputation");
    for (index, (label, amount)) in [
        ("API income today", money(income)),
        (baseline.as_str(), money(reference)),
        ("Daily difference", delta(difference)),
    ]
    .into_iter()
    .enumerate()
    {
        let y = 300 + index as i32 * 30;
        let color = match (index, difference.signum()) {
            (2, 1) => MINT,
            (2, -1) => RED,
            _ => NAVY,
        };
        c.text(192, y, 2, label, MUTED);
        c.right(601, y, 4, &amount, color);
    }
    c.rect(193, 397, 408, 1, BORDER);
    let downloads = g.extra_downloads();
    let unit = if downloads == 1 {
        "download"
    } else {
        "downloads"
    };
    c.paragraph(
        Rect(192, 411, 409, 49),
        2,
        &format!(
            "Each open model gets {downloads} extra {unit} daily. Reputation does not change license fees."
        ),
        MUTED,
    );
}

fn changes(c: &mut Canvas, g: &Game) {
    c.text(651, 168, 5, "Recent changes", NAVY);
    c.right(
        1264,
        173,
        1,
        &format!("Last {HISTORY_LIMIT} changes    /    Newest first"),
        MUTED,
    );
    let entries = &g.standing.changes;
    if entries.is_empty() {
        c.round(Rect(650, 218, 618, 356), 16, INSET);
        icon(c, 10, 901, 257, 116);
        c.center(959, 393, 5, "No changes recorded yet", NAVY);
        c.center(
            959,
            445,
            2,
            "Deliveries, incidents and missed requests can",
            MUTED,
        );
        c.center(
            959,
            469,
            2,
            "change your score. Each change will appear here.",
            MUTED,
        );
        return;
    }
    c.text(664, 218, 0, "DAY", MUTED);
    c.text(768, 218, 0, "REASON", MUTED);
    c.right(1161, 218, 0, "CHANGE", MUTED);
    c.right(1251, 218, 0, "SCORE", MUTED);
    for (i, &entry) in entries.iter().enumerate() {
        let y = 245 + i as i32 * 43;
        if i % 2 == 0 {
            c.round(Rect(650, y, 618, 40), 9, INSET);
        }
        let date = if entry.first_day() == entry.day {
            entry.day.to_string()
        } else {
            format!("{}-{}", entry.first_day(), entry.day)
        };
        let delta = entry.delta();
        let color = if delta > 0 { MINT } else { RED };
        c.fit(664, y + 9, 94, 2, &date, MUTED);
        c.fit(768, y + 9, 327, 2, &entry.reason.label(), NAVY);
        c.right(1161, y + 8, 4, &format!("{delta:+}"), color);
        c.right(1251, y + 9, 2, &entry.after.to_string(), NAVY);
    }
}

impl App {
    pub(super) fn reputation(&mut self, c: &mut Canvas) {
        let g = &self.g;
        impact(c, g);
        changes(c, g);
        c.text(173, 495, 4, "How to gain reputation", NAVY);
        for (i, (label, gain)) in [
            ("License or host a passing model", 6),
            ("Publish a study", 10),
            ("Open a model at release", 12),
            ("Open a private model from the library", 4),
            ("Sponsor a local workshop", 8),
            ("Fund a public benchmark", 5),
            ("Earn a client benchmark award", 3),
            ("Meet a service contract", 10),
        ]
        .into_iter()
        .take(if g.won { 8 } else { 7 })
        .enumerate()
        {
            let y = 530 + i as i32 * 23;
            c.text(174, y, 2, label, MUTED);
            c.right(600, y, 2, &format!("+{gain}"), MINT);
        }
        let short = g.load() - g.served();
        let message = if short > 0 {
            format!(
                "Short by {short} CU. Free up compute or rent more to avoid losing 1 point a day."
            )
        } else if g.rep == 100 {
            "You've reached 100. Further gains stop here. Each day of missed requests still costs 1 point.".into()
        } else if g.apis.is_empty() {
            "Host a model to earn daily API income. Missing a project target costs 5 reputation points.".into()
        } else {
            "All requests are covered. A day of missed requests costs 1 point. A failed release costs 5.".into()
        };
        c.paragraph(
            Rect(653, 599, 610, 47),
            2,
            &message,
            if short > 0 { RED } else { MUTED },
        );
        let (label, page) = if short > 0 {
            ("Manage compute", Compute)
        } else if g.apis.is_empty() && g.run.is_some() {
            ("View current run", Report)
        } else if g.apis.is_empty() {
            ("View projects", Projects)
        } else {
            ("Check serving", Serving)
        };
        self.button(
            c,
            Rect(650, 661, 295, 45),
            "View finances",
            Show(Ledger),
            BOX,
        );
        self.button(c, Rect(957, 661, 310, 45), label, Show(page), MINT);
    }
}
