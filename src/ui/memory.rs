//! All bars use the scheduler's per-device estimates. The serving card
//! reflects the live switches of an inspected deployment.
use super::*;
use frontier_lab::memory::{Fit, Placement};

pub(super) fn mb(mb: u32) -> String {
    if mb < 1000 {
        format!("{mb} MB")
    } else if mb.is_multiple_of(1000) {
        format!("{} GB", mb / 1000)
    } else if mb < 10_000 {
        format!("{:.2} GB", mb as f32 / 1000.)
    } else {
        format!("{:.1} GB", mb as f32 / 1000.)
    }
}

fn panel(c: &mut Canvas, x: i32, fit: Placement, head: &str, hint: &str) {
    let f = fit.footprint;
    let ink = match fit.fit {
        Fit::Single => MINT,
        Fit::Split => SKY,
        Fit::Offload => GOLD,
        Fit::TooLarge => RED,
    };
    c.panel(Rect(x, 241, 536, 270), INSET, BOX);
    c.text(x + 19, 258, 5, head, NAVY);
    c.right(x + 516, 262, 2, fit.label(), ink);
    c.fit(
        x + 20,
        303,
        500,
        3,
        &format!(
            "{} each    /    {} GPU{} with {} each",
            mb(fit.per_device),
            fit.shards,
            if fit.shards == 1 { "" } else { "s" },
            mb(fit.available)
        ),
        ink,
    );

    let scale = fit.per_device.max(fit.available).max(1);
    let px = |n: u32| (n * 489 / scale) as i32;
    let size = px(fit.available);
    c.round(Rect(x + 20, 344, 490, 17), 6, 0xd2deea);
    let mut left = 0;
    let weights = f.weights.div_ceil(fit.shards);
    let state = fit.per_device - f.workspace - weights;
    for (j, (name, v, color)) in [
        ("Weights", weights, SKY),
        ("Training state", state, LILAC),
        ("Workspace", f.workspace, MINT),
    ]
    .into_iter()
    .enumerate()
    {
        if v > 0 {
            c.rect(
                x + 20 + px(left),
                345,
                (px(left + v) - px(left)).max(2),
                15,
                color,
            );
        }
        left += v;
        let xx = x + 20 + [0, 139, 333][j];
        c.oval(xx + 6, 389, 5, 5, color);
        c.text(xx + 18, 379, 1, name, MUTED);
        c.text(xx + 18, 405, 3, &mb(v), NAVY);
    }
    c.rect(
        x + 19 + size,
        339,
        3,
        27,
        if fit.per_device > fit.available {
            RED
        } else {
            NAVY
        },
    );
    c.paragraph(Rect(x + 20, 451, 496, 47), 2, hint, MUTED);
}

impl App {
    pub(super) fn memory(&mut self, c: &mut Canvas, slot: Option<usize>) {
        let api = slot.and_then(|s| self.g.apis.get(s));
        let run = self
            .g
            .run
            .as_ref()
            .filter(|_| self.memory_back == Report && api.is_none());
        let p = api.map_or_else(
            || run.map_or(self.inspected_plan(), |r| r.plan),
            |a| a.plan(),
        );
        let no_run = run.is_none();
        let b = &BRIEFS[p.kind];
        let student = api.map_or_else(|| run.is_some_and(|r| r.student), |a| a.student);
        let compact = api.is_some_and(|a| a.compact);
        let training = self.g.training_fit(&p);
        let serving = api.map_or_else(
            || self.g.deployment_fit(&p, student),
            |a| self.g.inference_fit(a),
        );
        let quant = self
            .g
            .serve_fit(&p, student, !compact, self.g.tuning_for(p));
        let who = if let Some(a) = api {
            if a.student {
                "Distilled API"
            } else {
                "Live API"
            }
        } else if run.is_some() {
            "Current run"
        } else if self.preview_arch.is_some() {
            "Design preview"
        } else {
            "Projected"
        };
        job(c, p.kind, 167, 150, 75);
        let params = |m: u32| {
            if m >= 1000 {
                format!("{:.2}B", m as f32 / 1000.)
            } else {
                format!("{m}M")
            }
        };
        let size = if p.kind == 7 && !student {
            format!(
                "{} stored    /    {} active per token",
                params(p.parameters()),
                params(p.active_parameters())
            )
        } else if student && p.parameters() > 0 {
            format!(
                "Teacher {}    /    Student {}",
                params(p.parameters()),
                params(serving.footprint.params_m)
            )
        } else {
            p.size_label()
        };
        let mode = if api.is_some() {
            if compact {
                "8-bit inference"
            } else if p.parameters() == 0 {
                "Original precision"
            } else {
                "16-bit inference"
            }
        } else {
            p.training().name
        };
        c.fit(
            258,
            158,
            652,
            5,
            &format!("{}     /     {size}", b.title),
            NAVY,
        );
        c.fit(
            258,
            194,
            632,
            2,
            &format!("{who}    /    {}    /    {mode}", p.design().name),
            MUTED,
        );
        c.right(
            1262,
            159,
            4,
            &format!("{} GB installed", self.g.total_memory()),
            NAVY,
        );
        c.right(
            1262,
            193,
            2,
            &format!("Largest card   {} GB", self.g.device_memory()),
            SKY,
        );
        let header = if api.is_some() {
            "If retrained"
        } else {
            "Training peak"
        };
        let help=match training.fit{
            _ if api.is_some() && p.parameters()>0=>format!("Estimate for a new {} run using the original design. The live service only needs inference memory.",p.training().name.to_lowercase()),
            Fit::TooLarge=>"Exceeds the staging limit. Reduce the design size or add memory before starting.".into(),
            Fit::Offload=>format!("Data moves through slower system memory. Fitting runs at {}% speed.",training.speed),
            _ if p.recipe==1 && p.training().name=="LoRA" && b.phases.contains(&2)=>format!("Pretraining sets the peak. LoRA needs {} per GPU for tuning.",mb(self.g.fit_phase(&p,true).per_device)),
            _ if p.kind == 7 => "The GPU fleet stores all experts. Routing fewer of them reduces work per token. Only the shared design adds extra weights here.".into(),
            _ if (4..=6).contains(&p.kind) && p.arch == 1 => "Query heads share keys and values. This trims some training weights and saves much more cache space during generation.".into(),
            _ if p.parameters()==0=>"This small job mainly needs space for data. A real lab could use a CPU.".into(),
            _=>"The optimizer tracks how to update weights. Gradients and optimizer state add to the training peak.".into()
        };
        panel(c, 170, training, header, &help);
        let served = if let Some(a) = api {
            self.g.service_memory_speed(a, self.g.inference[p.kind])
        } else {
            serving.speed
        };
        let hint = if !serving.fits() {
            "This deployment exceeds local memory. Consider a smaller model or larger GPU.".into()
        } else if served < 100 {
            format!(
                "Transfers slow service to {served}%. Check other live APIs and memory-heavy settings."
            )
        } else if p.parameters() == 0 {
            "Inference uses the fitted model to make new predictions. It can release the training state.".into()
        } else {
            format!(
                "{} weights. With {} precision, the same API needs {} per GPU.",
                if compact { "8-bit" } else { "16-bit" },
                if compact { "full" } else { "reduced" },
                mb(quant.per_device)
            )
        };
        panel(
            c,
            732,
            serving,
            if student {
                "Student inference"
            } else {
                "Inference"
            },
            &hint,
        );

        let focus_serving = api.is_some() || serving.speed < training.speed;
        let focus = if focus_serving { serving } else { training };
        c.text(
            180,
            528,
            4,
            if focus.speed < 100 {
                "What to change"
            } else {
                "How it fits"
            },
            NAVY,
        );
        let advice = if api.is_some() && self.g.memory_used() > self.g.total_memory() * 1000 {
            format!(
                "Serving needs {} in total. Retire an old API or quantize it to avoid swapping model weights.",
                mb(self.g.memory_used())
            )
        } else {
            self.g.memory_advice(&p, focus, focus_serving)
        };
        c.paragraph(Rect(180, 561, 803, 73), 3, &advice, MUTED);
        let live = api.is_some() || run.is_some();
        // A peer in data prep can begin using the GPUs after today.
        // Quote the same overlap the scheduler used on the project board.
        let (peak, swaps) = if let Some(r) = run.filter(|r| r.phase() <= 3) {
            let time = self.g.timing(r);
            (time.peak_pool, time.swapping_days)
        } else if !live && training.fits() {
            let f = self.g.forecast(p);
            (f.peak_pool, f.swapping_days)
        } else {
            (None, 0)
        };
        if training.fits() || live {
            let (label, pool) = if let Some((day, pool)) = peak {
                (
                    if day == self.g.day {
                        "Peak today".into()
                    } else {
                        format!("Day {day} peak")
                    },
                    pool,
                )
            } else if live {
                ("Lab now".to_string(), self.g.gpu_pool())
            } else {
                ("Training peak".to_string(), self.g.projected_pool(&p))
            };
            let share = pool.fitting_percent();
            c.fit(
                181,
                642,
                787,
                2,
                &format!(
                    "{label}    /    Serving {} + training {}    /    {} installed",
                    mb(pool.serving),
                    mb(pool.training),
                    mb(pool.installed)
                ),
                if share < 100 { GOLD } else { NAVY },
            );
            let tip = if swaps > 0 {
                format!(
                    "{swaps}d of swapping. Fitting falls to {share}% of normal. Stagger jobs, retire an API or add GPUs."
                )
            } else if share < 100 {
                format!(
                    "Swapping cuts fitting speed to {share}% of normal. Stagger runs, retire an API or add GPUs."
                )
            } else {
                "Game estimates. Real memory use depends on precision, batch size and sequence length.".into()
            };
            c.fit(
                181,
                675,
                785,
                1,
                &tip,
                if share < 100 { GOLD } else { MUTED },
            );
        } else {
            c.fit(181,658,785,1,"This design cannot start yet. Each GPU needs room for its share of the model and a working buffer.",MUTED);
        }
        let back = slot.map_or(self.memory_back, Inference);
        self.button(
            c,
            Rect(1010, 531, 255, 45),
            "Shop hardware",
            Show(Compute),
            SKY,
        );
        if let Some(i) = slot {
            self.button(
                c,
                Rect(1010, 592, 255, 45),
                "Tune this API",
                Show(Inference(i)),
                LILAC,
            )
        } else if no_run && p.architectures().len() > 1 {
            self.button(
                c,
                Rect(1010, 592, 255, 45),
                "Next design   >",
                Architecture((p.arch + 1) % p.architectures().len()),
                BOX,
            )
        } else {
            self.button(c, Rect(1010, 592, 255, 45), "Research", Show(Research), BOX)
        }
        if back == Demo {
            self.button(
                c,
                Rect(1010, 652, 255, 45),
                "Back to model lab",
                Show(back),
                MINT,
            );
        } else if !live && self.can_use_design() {
            self.button(c, Rect(1010, 652, 92, 45), "Discard", Show(back), BOX);
            self.button(c, Rect(1112, 652, 153, 45), "Use design", UseDesign, MINT);
        } else {
            self.button(c, Rect(1010, 652, 255, 45), "Back", Show(back), MINT);
        }
    }
}

/// The hardware store and the PC workshop preview the same workload the
/// player was inspecting. The caller has already simulated the purchase on a
/// copy of the lab, so the quote includes card replacements and trade-ins.
pub(super) struct HardwareQuote {
    title: &'static str,
    rows: [(&'static str, String, Color); 3],
}

impl HardwareQuote {
    pub(super) fn draw(&self, c: &mut Canvas) {
        c.panel(Rect(170, 158, 374, 184), INSET, BOX);
        c.fit(186, 171, 340, 4, self.title, NAVY);
        c.text(186, 204, 0, "AFTER PURCHASE", SKY);
        for (j, (label, value, ink)) in self.rows.iter().enumerate() {
            let y = 232 + j as i32 * 32;
            c.text(186, y, 1, label, MUTED);
            c.right(526, y, 1, value, *ink);
        }
    }

    pub(super) fn workshop(&self, cash: i32) -> String {
        let [(first, a, _), (second, b, _), (third, c, _)] = &self.rows;
        let funds = if cash < 0 {
            String::new()
        } else {
            format!("    /    {} left", money(cash))
        };
        format!(
            "{} after fitting{funds}.  {first} {a}.  {second} {b}.  {third} {c}.",
            self.title
        )
    }
}

fn purchase_fit(fit: Placement, crowded: bool) -> (String, Color) {
    let size = mb(fit.per_device);
    let (state, ink) = match fit.fit {
        Fit::Single | Fit::Split if crowded => ("VRAM full", GOLD),
        Fit::Single | Fit::Split => ("fits", MINT),
        Fit::Offload => ("offload", GOLD),
        Fit::TooLarge => ("too large", RED),
    };
    (format!("{} x {size}   /   {state}", fit.shards), ink)
}

impl App {
    pub(super) fn hardware_quote(&self, after: &Game) -> Option<HardwareQuote> {
        let origin = self.shop_back?;
        if let ApiMemory(slot) = origin {
            let api = after.apis.get(slot)?;
            let (value, ink) = purchase_fit(after.inference_fit(api), false);
            let served = after.served();
            let used = after.memory_used();
            let total = after.total_memory() * 1000;
            return Some(HardwareQuote {
                title: BRIEFS[api.kind].title,
                rows: [
                    ("Serving", value, ink),
                    (
                        "All APIs",
                        format!("{} / {}", mb(used), mb(total)),
                        if used > total { GOLD } else { MINT },
                    ),
                    (
                        "Traffic",
                        format!("{served} / {} CU", after.load()),
                        if served < after.load() { RED } else { MINT },
                    ),
                ],
            });
        }
        let run = after
            .run
            .as_ref()
            .filter(|_| origin == Memory && self.memory_back == Report);
        let p = run.map_or(self.inspected_plan(), |r| r.plan);
        let student = run.is_some_and(|r| r.student);
        let b = &BRIEFS[p.kind];
        let owned = after.raw();
        let fit = after.training_fit(&p);
        let crowded = if let Some(r) = run {
            r.phase() <= 3 && after.timing(r).swapping_days > 0
        } else {
            fit.fits() && after.forecast(p).swapping_days > 0
        };
        let (training, color) = purchase_fit(fit, crowded);
        let (serve, serve_color) = purchase_fit(after.deployment_fit(&p, student), false);
        Some(HardwareQuote {
            title: b.title,
            rows: [
                (
                    "Owned CU",
                    format!("{owned} / {} required", b.units),
                    if owned < b.units { RED } else { MINT },
                ),
                ("Training", training, color),
                ("Serving", serve, serve_color),
            ],
        })
    }
}
