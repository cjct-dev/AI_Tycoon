//! Inference hardware, request scheduling and inventory choices.
use super::*;
use crate::lesson::operations as lab;

impl App {
    pub(super) fn memory_lab(&mut self, c: &mut Canvas) {
        let m = self.lesson.memory;
        let parts = m.components();
        let total = parts.iter().sum::<f32>();
        let free = lab::Memory::LIMIT_GB - total;
        for (x, label) in [
            (422, "WEIGHT PRECISION"),
            (706, "TOKENS PER CHAT"),
            (990, "CHATS AT ONCE"),
        ] {
            c.text(x, 271, 0, label, MUTED)
        }
        self.choices(
            c,
            Rect(422, 298, 270, 38),
            &["16 bit", "8 bit", "4 bit"],
            m.precision,
            E::Precision,
        );
        self.choices(
            c,
            Rect(706, 298, 270, 38),
            &["2k", "8k", "16k"],
            m.context,
            E::Context,
        );
        self.choices(
            c,
            Rect(990, 298, 276, 38),
            &["1", "4", "8"],
            m.users,
            E::Users,
        );
        c.round(Rect(LEFT, 360, SPAN, 238), 14, INSET);
        c.text(445, 381, 5, &format!("{total:.2} GB required"), NAVY);
        c.right(
            1241,
            384,
            3,
            &if free < 0. {
                format!("{:.2} GB over budget", -free)
            } else {
                format!("{free:.2} GB free")
            },
            if free < 0. { RED } else { MINT },
        );
        let cap = 449 + lab::Memory::LIMIT_GB as i32 * 22;
        let mut prev = 449;
        let mut gb = 0.;
        c.round(Rect(449, 445, 792, 32), 9, BORDER);
        for (&val, color) in parts.iter().zip([SKY, LILAC, GOLD]) {
            gb += val;
            let next = 449 + (gb * 22.).round() as i32;
            c.round(Rect(prev, 445, next - prev - 2, 32), 5, color);
            prev = next;
        }
        c.stroke(cap, 434, cap, 488, 3, NAVY);
        c.center(cap, 493, 1, "24 GB card limit", NAVY);
        for (i, (label, color)) in [
            ("Model weights", SKY),
            ("Context cache", LILAC),
            ("Other memory", GOLD),
        ]
        .iter()
        .enumerate()
        {
            let x = 449 + 266 * i as i32;
            c.round(Rect(x, 534, 12, 12), 6, *color);
            c.text(x + 20, 528, 1, label, MUTED);
            c.text(x + 20, 553, 4, &format!("{:.2} GB", parts[i]), *color);
        }
        let (color, title, body) = if free < 0. {
            (
                GOLD,
                "The model and chats need more than 24 GB",
                "Try storing each of the model's eight billion weights in fewer bits. That saves space but can affect answer quality. The chat memory stays the same.",
            )
        } else if m.full_load() {
            (
                MINT,
                "Eight long chats fit",
                "Four-bit weights leave enough room for the cache. The 128 kB per token and 2 GB of other memory are assumptions for this example.",
            )
        } else {
            (
                SKY,
                "The model fits at this load",
                "Raise the chat count and context length. Each extra conversation needs its own cache, but the server can share the model weights.",
            )
        };
        finding(c, color, title, body)
    }
    pub(super) fn serve_lab(&mut self, c: &mut Canvas) {
        let q = self.lesson.queue;
        let jobs = q.simulate();
        for (x, label) in [
            (422, "TRAFFIC"),
            (706, "MAXIMUM BATCH"),
            (990, "WAIT LIMIT"),
        ] {
            c.text(x, 269, 0, label, MUTED)
        }
        self.cases(
            c,
            Rect(422, 295, 270, 37),
            &["Steady", "Bursts"],
            q.traffic,
            E::Traffic,
        );
        self.choices(
            c,
            Rect(706, 295, 270, 37),
            &["1", "4", "8"],
            q.batch,
            E::Batch,
        );
        self.choices(
            c,
            Rect(990, 295, 276, 37),
            &["0 ms", "4 ms", "12 ms"],
            q.delay,
            E::Delay,
        );
        let slowest = jobs.iter().map(|r| r.latency()).max().unwrap_or(0);
        let mean = jobs.iter().map(|r| r.latency()).sum::<i32>() as f32 / jobs.len() as f32;
        let limit = q.limit();
        c.round(Rect(LEFT, 352, SPAN, 250), 14, INSET);
        c.text(448, 365, 0, "REQUEST TIMELINE", MUTED);
        c.text(644, 363, 2, "Waiting", GOLD);
        c.text(744, 363, 2, "Processing", SKY);
        c.right(1240, 363, 2, &format!("Target  {} ms or less", limit), NAVY);
        for i in 0..=4 {
            let x = 496 + 166 * i;
            c.rect(x, 397, 1, 167, BORDER);
            c.center(x, 570, 0, &format!("{} ms", 20 * i), MUTED)
        }
        for (i, r) in jobs.into_iter().enumerate() {
            let y = 399 + i as i32 * 21;
            let t = |ms| 496 + ms * 83 / 10;
            let latency = r.latency();
            c.text(448, y - 3, 0, &format!("#{}", i + 1), MUTED);
            if r.start > r.arrival {
                c.round(
                    Rect(t(r.arrival), y, t(r.start) - t(r.arrival), 12),
                    4,
                    GOLD,
                )
            }
            c.round(Rect(t(r.start), y, t(r.finish) - t(r.start), 12), 4, SKY);
            c.right(
                1243,
                y - 4,
                0,
                &format!("{latency} ms"),
                if latency > limit { RED } else { MINT },
            );
        }
        let body = if slowest <= limit && self.lesson.completed(Topic::Queues) {
            "Both traffic patterns solved! Batching saves setup time, but waiting for a bigger group can also slow down the first caller."
        } else if slowest <= limit {
            "Every caller meets the target. Try the other traffic pattern. Compare how much time people spend waiting before their batch starts."
        } else if q.batch == 0 {
            "One request takes 10 ms, but late arrivals must wait for earlier calls. Process several together to share the 8 ms setup cost."
        } else {
            "The slowest caller still waits too long. Change the wait limit or batch size. In this simulation a batch takes 8 ms plus 2 ms per request."
        };
        finding(
            c,
            if slowest <= limit { MINT } else { GOLD },
            &format!("Average reply {mean:.1} ms    /    Slowest reply {slowest} ms"),
            body,
        )
    }
    pub(super) fn decision_lab(&mut self, c: &mut Canvas) {
        let demand = self.lesson.demand;
        let stock = self.lesson.stock;
        let boxes = lab::BOXES[stock];
        c.text(LEFT, 270, 0, "MARKET", MUTED);
        c.text(856, 270, 0, "YOUR ORDER", MUTED);
        self.cases(
            c,
            Rect(LEFT, 295, 405, 39),
            &["Quiet", "Typical", "Festival"],
            demand,
            E::Demand,
        );
        self.choices(
            c,
            Rect(856, 295, 410, 39),
            &["4 boxes", "8 boxes", "12 boxes"],
            stock,
            E::Stock,
        );
        c.round(Rect(LEFT, 356, SPAN, 247), 14, INSET);
        for (x, title) in [
            (448, "DEMAND"),
            (593, "FORECAST CHANCE"),
            (860, "BOXES SOLD"),
            (1000, "LEFT OVER"),
            (1154, "PROFIT"),
        ] {
            c.text(x, 375, 0, title, MUTED)
        }
        for (i, need) in lab::BOXES.into_iter().enumerate() {
            let y = 413 + i as i32 * 43;
            let p = lab::DEMAND[demand][i];
            let profit = lab::profit(boxes, need);
            c.text(448, y, 3, &format!("{need} boxes"), NAVY);
            c.progress(Rect(593, y + 6, 158, 11), p as f32 / 100., SKY);
            c.right(813, y, 2, &format!("{p}%"), SKY);
            c.center(903, y, 3, &boxes.min(need).to_string(), NAVY);
            c.center(1033, y, 3, &(boxes - need).max(0).to_string(), NAVY);
            c.right(
                1228,
                y,
                4,
                &money(profit),
                if profit >= 0 { MINT } else { RED },
            );
        }
        c.rect(448, 545, 791, 1, BORDER);
        c.text(
            448,
            563,
            2,
            "Average profit weighted by demand chances",
            NAVY,
        );
        let best = lab::best_order(demand);
        let chosen = lab::expected_cents(demand, stock);
        c.right(
            1228,
            557,
            5,
            &format!(
                "{}${:.2}",
                if chosen < 0 { "-" } else { "" },
                chosen.abs() as f32 / 100.
            ),
            if chosen >= 0 { MINT } else { RED },
        );
        let (color, title, body) = if stock == best && self.lesson.completed(Topic::Stock) {
            (
                MINT,
                "You found a policy for all three markets!",
                "Order 4 boxes on quiet days, 8 on typical days and 12 at festivals. Your choices maximize average profit for these forecasts, even though some days lose money.",
            )
        } else if stock == best {
            (
                MINT,
                "This order maximizes expected profit",
                "A forecast estimates what could happen. A policy turns that forecast into an action using the rewards and costs you set. Try another market.",
            )
        } else if stock > best {
            (
                GOLD,
                "Some boxes may go to waste",
                "Selling out on a busy day sounds painful, but a large order is expensive when demand is low. Compare the average profit with a smaller order.",
            )
        } else {
            (
                GOLD,
                "A larger order could pay off",
                "A small order limits waste but also limits how much you can sell. Try a larger order and compare the profit averaged over the forecast.",
            )
        };
        finding(c, color, title, body)
    }
}
