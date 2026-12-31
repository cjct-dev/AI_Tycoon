//! Miniature stage. The room and its movable props share a Blender camera.
//! Project the floor anchors to the corresponding points in the rendered layers.
use crate::{art, draw::*};
use frontier_lab::{catalog::KIT, layout::Zone, sim::Game};

mod cooling;

const SIDE: [f32; 3] = [7.6, 9.6, 12.0];
const RACK_SIDE: [f32; 3] = [7.6, 7.8, 10.4];
const CENTER: (i32, i32) = (515, 484);
const FLOOR_Y: f32 = 0.29324; // sin(24.5 degrees) / sqrt(2)
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Prop {
    Desk(usize),
    Rig(usize),
    RackBay(usize),
    Plant,
    Facility(usize),
    Trophy(usize),
    Run(usize),
    Paper(usize),
    Pilot(usize),
}

/// All visible meters and cooling fans show the same lab-wide workload.
#[derive(Clone, Copy)]
struct Workload {
    capacity: i32,
    served: i32,
    fitting: bool,
    fault: bool,
}

impl Workload {
    fn read(g: &Game) -> Self {
        Self {
            capacity: g.capacity(),
            served: g.served(),
            fitting: g.fitting(),
            fault: g.throttle > 0,
        }
    }
}

#[derive(Clone, Copy)]
struct Piece {
    kind: Prop,
    x: i32,
    y: i32,
    ppm: f32,
    mirrored: bool,
}
impl Piece {
    fn hitbox(&self, g: &Game) -> Rect {
        let n = self.ppm;
        let (width, height) = match self.kind {
            Prop::Desk(_) => (2.22, 2.08),
            Prop::Rig(id) => (1.38, [1.22, 1.47, 1.82, 2., 2., 2.25, 2.3][g.rigs[id]]),
            Prop::Facility(_) => (1.45, 1.38),
            Prop::Trophy(_) => (0.94, 0.93),
            Prop::Run(_) | Prop::Paper(_) | Prop::Pilot(_) | Prop::RackBay(_) | Prop::Plant => {
                unreachable!()
            }
        };
        Rect(
            self.x - (width * n * 0.5) as i32,
            self.y - (height * n) as i32,
            (width * n) as i32,
            ((height + 0.42) * n) as i32,
        )
    }
    fn sprite(
        &self,
        g: &Game,
        t: f32,
        active: bool,
        turn: f32,
        cheer: f32,
    ) -> (String, i32, i32, i32) {
        let (name, w, dy) = match self.kind {
            Prop::Desk(id) => {
                let p = &g.team[id];
                let dt = t + id as f32 * 1.333;
                let ct = 3. - cheer - id as f32 * 0.081;
                let lift = (ct * 3.9)
                    .clamp(0., 1.)
                    .min(((1.36 - ct) * 3.9).clamp(0., 1.));
                let pose = if p.course != 0 {
                    9
                } else if cheer > 0. && lift > 0.05 {
                    13 + (lift * (7. + (ct * 18.).cos())).ceil() as i32
                } else if turn > 0.05 {
                    9 + (turn * 4.).ceil() as i32
                } else if (dt * 10.) as i32 % 53 == 39 {
                    8
                } else {
                    (dt * if active { 8.0 } else { 2.3 }) as i32 % 8
                };
                let w = (self.ppm * 3.4).round() as i32;
                let name = if pose == 9 {
                    format!("desk09@{w}")
                } else if p.name >= 8 {
                    format!("desk{}_{pose}@{w}", p.name)
                } else {
                    format!("desk{}{pose}@{w}", p.name)
                };
                (name, w, (w as f32 * 0.7367).round() as i32)
            }
            Prop::Rig(id) => {
                let k = g.rigs[id];
                let w = (self.ppm * 3.).round() as i32;
                let count = g.device_count(id);
                let name = if k < 2 && count > 1 {
                    format!("gpu{k}{count}")
                } else {
                    format!("gpu{k}")
                };
                (name, w, w * 286 / 360)
            }
            Prop::Trophy(id) => {
                let w = (self.ppm * 1.19).round() as i32;
                (format!("award{id}"), w, w * 86 / 100)
            }
            Prop::Facility(id) => {
                let w = (self.ppm * 3.).round() as i32;
                (format!("add{id}"), w, w * 286 / 360)
            }
            Prop::Run(_) | Prop::Paper(_) | Prop::Pilot(_) | Prop::RackBay(_) | Prop::Plant => {
                unreachable!()
            }
        };
        (name, self.x - w / 2, self.y - dy, w)
    }
    // Place project pins above the worker. Keep the
    // campus front row clear of the faces behind it, even after turning
    // one desk toward its neighbour. Index by seat rather than by person.
    fn pin_anchor(&self, g: &Game) -> (i32, i32) {
        let dir = if self.mirrored { 1 } else { -1 };
        if g.office == 2
            && let Prop::Desk(i) = self.kind
        {
            return match g.layout.at(Zone::Desks, i) {
                5 | 7 if self.mirrored => (self.x + 43, self.y - 139),
                6 => (self.x + 25 * dir, self.y - 143),
                _ => (self.x + 16 * dir, self.y - 145),
            };
        }
        (
            self.x + dir * (self.ppm * 0.54) as i32,
            self.y - (self.ppm * 2.09) as i32 - 31,
        )
    }

    fn badge(&self, c: &mut Canvas, g: &Game) -> Option<Rect> {
        let Prop::Desk(i) = self.kind else {
            return None;
        };
        let p = &g.team[i];
        let n = g.assignment_days(i);
        if n > 0 {
            let (x, y) = self.pin_anchor(g);
            let r = Rect(x - 31, y - 14, 62, 28);
            c.round(r, 14, LILAC);
            c.center(x, y - 9, 0, &format!("Task {n}d"), PAPER);
            return Some(r);
        }
        if p.course == 0 {
            return None;
        }
        let why = match p.career.visit {
            Some(frontier_lab::careers::Visit::Conference) => "Talk",
            Some(frontier_lab::careers::Visit::Press) => "Press",
            None => "Study",
        };
        // Centre this label over the empty chair, leaving room below
        // it for the front row's pins even at full animation height.
        let y = if g.office == 2 {
            self.y - 120
        } else {
            self.y - 92
        };
        let r = Rect(self.x - 39, y, 78, 30);
        c.round(r, 13, NAVY);
        c.center(self.x, y + 5, 0, &format!("{why}  {}d", p.course), PAPER);
        Some(r)
    }

    fn draw(
        &self,
        c: &mut Canvas,
        workload: Option<Workload>,
        at: &(String, i32, i32, i32),
        light: Option<&art::Ambient>,
        t: f32,
        mouse: (i32, i32),
    ) -> bool {
        let (name, x, y, w) = at;
        if matches!(self.kind, Prop::Trophy(_)) {
            for v in 0..5 {
                let span = w * 66 / 100 + v * 3;
                let h = w * 21 / 100 + v;
                c.glass(
                    Rect(self.x - span / 2, self.y - h / 2, span, h),
                    h / 2,
                    0x223457,
                    18,
                );
            }
        }
        if let Some(light) = light {
            light.paint(c, name, *x, *y, *w, self.mirrored);
        } else {
            art::facing(c, name, *x, *y, *w, self.mirrored);
        }
        let mut hit = art::hit(name, *x, *y, *w, self.mirrored, mouse);
        if let (Prop::Rig(id), Some(load)) = (self.kind, workload) {
            let train = load.fitting && load.served < load.capacity;
            if load.fault || train || load.served > 0 {
                let w = (self.ppm * 0.96) as i32;
                let x = self.x - w / 2;
                let y = self.y + (self.ppm * 0.395) as i32;
                let base = Rect(x - 4, y - 4, w + 8, 14);
                c.glass(base, 7, 0x142740, 224);
                c.round(Rect(x, y, w, 6), 3, 0x58728e);
                let consumed = if load.fault { w / 2 } else { w };
                let used = (consumed * load.served / load.capacity).max(i32::from(load.served > 0));
                if used > 0 {
                    c.round(Rect(x, y, used, 6), 3, 0x43ead1);
                }
                if train {
                    c.round(Rect(x + used, y, consumed - used, 6), 3, 0x58afff);
                }
                if consumed < w {
                    c.round(Rect(x + consumed, y, w - consumed, 6), 3, 0xff995c);
                }
                let flow = if train { consumed } else { used };
                if flow >= 5 {
                    let p = (t * 0.78 + id as f32 * 0.328).fract();
                    c.oval(x + 2 + (p * (flow - 4) as f32) as i32, y + 3, 2, 2, PAPER);
                }
                hit |= base.has(mouse)
            }
        }
        hit
    }
}

#[derive(Default)]
struct LightingCache {
    backdrops: [Option<(usize, Canvas)>; 2],
    cached: Option<(usize, i32, Canvas)>,
}
#[derive(Default)]
pub struct Scene {
    rooms: [LightingCache; 2],
    pub turning: bool,
    last_time: f32,
    looking: [f32; 8],
    pub cheer: f32,
    pub planning: bool,
    pub server_room: bool,
    pub frozen: bool,
}
impl Scene {
    pub fn pad(g: &Game, zone: Zone, i: usize) -> (i32, i32) {
        let ppm = 664.
            / if zone == Zone::Racks {
                RACK_SIDE[g.office]
            } else {
                SIDE[g.office]
            };
        let (x, y) = match zone {
            Zone::Desks => {
                let desks: &[(f32, f32)] = match g.office {
                    0 if g.layout.centered && g.team.len() == 1 => &[(-0.02, 0.12), (2.12, -0.28)],
                    0 => &[(-0.74, -0.33), (2.06, -0.33)],
                    1 => &[(-1.35, 0.93), (1.85, 0.93), (-1.35, -1.93), (1.85, -1.93)],
                    _ => &[
                        (-3.36, 1.44),
                        (-1., 1.44),
                        (1.89, 1.44),
                        (4.25, 1.44),
                        (-3.36, -1.96),
                        (-1., -1.96),
                        (1.89, -1.96),
                        (4.25, -1.96),
                    ],
                };
                desks[i]
            }
            Zone::Racks => match g.office {
                1 => ([-1.578, 1.441][i % 2], [1.711, -2.086][i / 2]),
                _ => ([-2.827, 0.076, 2.979][i % 3], [2.237, -2.621][i / 3]),
            },
            Zone::Machines => match g.office {
                0 => (0.58 + 1.92 * i as f32, 2.71),
                1 => (3.5 - 1.708 * i as f32, 3.48),
                _ => (4.696 - 1.708 * i as f32, 4.52),
            },
            Zone::Facilities => {
                let x = match g.office {
                    0 => 0.51,
                    1 => -1.28,
                    _ => -1.53,
                } + i as f32 * 1.65;
                (x, 0.94 - SIDE[g.office] / 2.)
            }
        };
        (
            CENTER.0 + ((x + y) * std::f32::consts::FRAC_1_SQRT_2 * ppm).round() as i32,
            CENTER.1 + ((x - y) * FLOOR_Y * ppm).round() as i32,
        )
    }
    fn pieces(g: &Game, server: bool) -> Vec<Piece> {
        let mut elements = vec![];
        let ppm = 664.
            / if server {
                RACK_SIDE[g.office]
            } else {
                SIDE[g.office]
            };
        let mut add = |kind: Prop, zone: Zone, n: usize| {
            let pad = g.layout.at(zone, n);
            let (x, y) = Self::pad(g, zone, pad);
            let mirrored = zone == Zone::Desks && g.layout.mirror(pad);
            elements.push(Piece {
                kind,
                x,
                y,
                ppm,
                mirrored,
            })
        };
        for (i, &k) in g.rigs.iter().enumerate() {
            if server == (k >= 2) {
                add(
                    Prop::Rig(i),
                    if server { Zone::Racks } else { Zone::Machines },
                    i,
                )
            }
        }
        if server {
            elements.sort_by_key(|p| p.y);
            return elements;
        }
        for i in 0..g.team.len() {
            add(Prop::Desk(i), Zone::Desks, i)
        }
        for (n, (i, _)) in g
            .fitout
            .iter()
            .enumerate()
            .filter(|&(_, built)| *built)
            .enumerate()
        {
            add(Prop::Facility(i), Zone::Facilities, n)
        }
        if g.built() == 0 {
            add(Prop::Facility(4), Zone::Facilities, 0)
        }
        if let Some(id) = g.company.shown() {
            let (x, y) = [(740, 571), (131, 491), (173, 493)][g.office];
            elements.push(Piece {
                kind: Prop::Trophy(id),
                x,
                y,
                ppm,
                mirrored: false,
            });
        }
        elements.sort_by_key(|p| p.y);
        elements
    }

    fn task_bubble(c: &mut Canvas, g: &Game, t: f32, p: &Piece, task: Prop, progress: f32) -> Rect {
        let (x, y) = p.pin_anchor(g);
        let y = y + (t * 3.5).sin().mul_add(3., 0.) as i32;
        let size = if matches!(task, Prop::Paper(_)) {
            43
        } else if g.office == 0 {
            66
        } else if g.office == 2 {
            if g.parallel.is_empty() && g.papers.active.is_empty() {
                49
            } else {
                45
            }
        } else if g.parallel.is_empty() {
            54
        } else {
            49
        };
        let rect = Rect(x - size / 2, y - size / 2, size, size);
        let rad = size / 2;
        c.glass(
            Rect(rect.0 - 3, rect.1 - 1, size + 6, size + 7),
            rad + 4,
            NAVY,
            50,
        );
        let tail = if g.office == 2 { 6 } else { 9 };
        for i in 0..tail {
            c.rect(x - tail + i, y + rad - 1 + i, 2 * (tail - i), 1, PAPER)
        }
        c.round(rect, rad, PAPER);
        c.round(
            Rect(rect.0 + 3, rect.1 + 3, size - 6, size - 6),
            rad - 3,
            0xd8e7f5,
        );
        // Phase ring and a miniature of the actual job above its lead worker.
        let (icon, ink) = match task {
            Prop::Run(j) => (format!("job{j}"), MINT),
            Prop::Pilot(k) => (format!("job{k}"), LILAC),
            _ => ("icon3".to_owned(), LILAC),
        };
        let count = (progress.clamp(0., 1.) * 96.) as i32;
        for j in 0..count {
            let angle = j as f32 * std::f32::consts::TAU / 96.;
            c.oval(
                x + (angle.sin() * (rad - 5) as f32).round() as i32,
                y - (angle.cos() * (rad - 5) as f32).round() as i32,
                2,
                2,
                ink,
            )
        }
        c.oval(x, y, rad - 7, rad - 7, PAPER);
        art::paint(c, &icon, rect.0 + 8, rect.1 + 8, size - 16);
        rect
    }

    /// Project onto the four air handlers and the cold aisle modelled in
    /// tools/art/datacenter.py. Draw before the racks so they mask the fans.
    fn airflow(c: &mut Canvas, office: usize, workload: Workload, t: f32) {
        let Workload {
            served,
            fitting,
            fault,
            capacity,
        } = workload;
        if !(fault || fitting || served > 0) {
            return;
        }
        let side = RACK_SIDE[office];
        let ppm = 664. / side;
        let project = |x: f32, y: f32, z: f32| {
            (
                CENTER.0 as f32 + (x + y) * ppm * std::f32::consts::FRAC_1_SQRT_2,
                CENTER.1 as f32 + ((x - y) * FLOOR_Y - z * 0.90996) * ppm,
            )
        };
        let load = if fitting {
            1.
        } else {
            served as f32 / capacity as f32
        };
        let mut phase = t * (1.9 + 2.7 * load);
        let (inset, scale) = if office == 1 {
            (0.483, 1.)
        } else {
            (0.573, 1.22)
        };
        let radius = ppm * scale * 0.338;
        let plane = -side * 0.5 - 0.028 + inset + (0.414 + 0.031 * 0.338 / 0.2) * scale;
        let fan = cooling::rotor(office, radius);
        for slot in [-0.336, -0.187, 0.181, 0.33] {
            for z in [0.786, 1.456] {
                let (cx, cy) = project(plane, side * slot, z * scale);
                phase += 0.32;
                fan.paint(c, cx as i32, cy as i32, phase, fault);
            }
        }
        let hue = if fault {
            0xff9459
        } else if fitting {
            0x4bcaff
        } else {
            0x4ae8cb
        };
        for sign in [-1., 1.] {
            let y = -0.192 + sign * 0.481;
            for i in 0..4 {
                let head = if fault {
                    i as f32 / 4. + 0.12
                } else {
                    (t * (0.09 + 0.13 * load) + i as f32 / 4.).fract()
                };
                let x = (head - 0.5) * sign * (side - 1.);
                let (a, b) = project(x - 0.28 * sign, y, 0.022);
                let (d, e) = project(x + 0.28 * sign, y, 0.022);
                c.stroke(a as i32, b as i32, d as i32, e as i32, 4, hue);
                c.stroke(a as i32, b as i32, d as i32, e as i32, 2, 0xd5ffff);
            }
        }
    }

    fn light(layer: &mut Option<(usize, Canvas)>, office: usize, dusk: bool) -> &Canvas {
        if layer.as_ref().is_none_or(|b| b.0 != office) {
            let bg = art::background(&format!(
                "stage{}{}{}",
                if office >= 3 { "Data" } else { "" },
                if dusk { "Dusk" } else { "" },
                office % 3
            ));
            debug_assert_eq!((bg.w, bg.h), (W, H));
            *layer = Some((office, bg));
        }
        &layer.as_ref().unwrap().1
    }
    fn backdrop(&mut self, c: &mut Canvas, office: usize, amount: i32) {
        // Both tabs keep their own lighting, even halfway through a sunset.
        let room = &mut self.rooms[usize::from(office >= 3)];
        let [sun, night] = &mut room.backdrops;
        if amount == 0 {
            c.buf.copy_from_slice(&Self::light(sun, office, false).buf);
            return;
        }
        if amount == 256 {
            c.buf.copy_from_slice(&Self::light(night, office, true).buf);
            return;
        }
        // The time of day steps with the simulation. Cache the mix, so
        // paused games only pay the cost of copying the current backdrop.
        let (previous, dusk, bg) = room
            .cached
            .get_or_insert_with(|| (usize::MAX, -1, Canvas::new(W, H)));
        if *previous != office || *dusk != amount {
            let a = &Self::light(sun, office, false).buf;
            let b = &Self::light(night, office, true).buf;
            for ((d, &u), &v) in bg.buf.iter_mut().zip(a).zip(b) {
                *d = mix(u, v, amount)
            }
            *previous = office;
            *dusk = amount;
        }
        c.buf.copy_from_slice(&bg.buf);
    }
    pub fn draw(
        &mut self,
        c: &mut Canvas,
        g: &Game,
        t: f32,
        active: bool,
        mouse: (i32, i32),
    ) -> Option<(Prop, Rect)> {
        let server = self.server_room && g.office > 0;
        let dusk = g.company.lighting.dusk(g.day);
        let light = art::Ambient::dusk(dusk, server || g.office == 2);
        self.backdrop(c, g.office + if server { 3 } else { 0 }, dusk);
        let pieces = Self::pieces(g, server);
        let workload = pieces
            .iter()
            .any(|p| matches!(p.kind, Prop::Rig(_)))
            .then(|| Workload::read(g));
        let dt = (t - self.last_time).clamp(0., 0.1);
        self.last_time = t;
        let moving = if self.frozen { 0. } else { t };
        let mut hover = None;
        if server && !self.planning {
            if let Some(load) = workload {
                Self::airflow(c, g.office, load, moving);
            }
            for i in 0..g.pads(Zone::Racks) {
                if g.occupant_at(Zone::Racks, i).is_some() {
                    continue;
                }
                let (x, y) = Self::pad(g, Zone::Racks, i);
                let r = Rect(x - 46, y - 24, 92, 48);
                let over = r.has(mouse);
                c.oval(x, y, 19, 19, if over { PAPER } else { 0x233b5b });
                c.oval(x, y, 17, 17, if over { MINT } else { 0x315674 });
                c.round(Rect(x - 2, y - 9, 4, 18), 2, PAPER);
                c.round(Rect(x - 9, y - 2, 18, 4), 2, PAPER);
                if over {
                    hover = Some((Prop::RackBay(i), r))
                }
            }
            let board = Rect(701, 213, 218, 172);
            if board.has(mouse) {
                hover = Some((Prop::Plant, board));
            }
        }
        for p in &pieces {
            let turn = if let Prop::Desk(i) = p.kind {
                self.looking[i]
            } else {
                0.
            };
            let at = p.sprite(g, moving, active, turn, self.cheer);
            if p.draw(c, workload, &at, light.as_ref(), moving, mouse) {
                let Rect(x, y, w, h) = p.hitbox(g);
                // Tooltips use a tidy anchor but the hit rectangle includes
                // every visible pixel, including hands, signs and case sides.
                let x0 = x.min(mouse.0);
                let y0 = y.min(mouse.1);
                hover = Some((
                    p.kind,
                    Rect(
                        x0,
                        y0,
                        (x + w).max(mouse.0 + 1) - x0,
                        (y + h).max(mouse.1 + 1) - y0,
                    ),
                ));
            }
        }
        if !self.planning {
            for p in &pieces {
                if let Some(r) = p.badge(c, g)
                    && r.has(mouse)
                {
                    hover = Some((p.kind, r));
                }
            }
        }
        self.turning = false;
        for (i, v) in self.looking.iter_mut().enumerate() {
            let watched = hover.is_some_and(|(prop, _)| prop == Prop::Desk(i));
            self.turning |= *v != if watched { 1. } else { 0. };
            let delta = if watched { 4.8 } else { -4.1 };
            *v = (*v + delta * dt).clamp(0., 1.);
        }
        if !self.planning && !server && self.cheer <= 0. {
            // Pin each project to one of its actual workers. When two
            // specialists tie, keep the lead stable as desks are moved.
            let mut pin = |role: usize, staff: u32, task: Prop, fraction: f32| {
                let leader = pieces
                    .iter()
                    .filter_map(|piece| {
                        if let Prop::Desk(i) = piece.kind {
                            let p = &g.team[i];
                            if (staff == 0 || staff & (1 << p.name) != 0)
                                && p.course == 0
                                && g.assignment_days(i) == 0
                            {
                                return Some((
                                    (p.rank(role), p.role == role, std::cmp::Reverse(p.name)),
                                    piece,
                                ));
                            }
                        }
                        None
                    })
                    .max_by_key(|(priority, _)| *priority);
                if let Some((_, piece)) = leader {
                    let b = Self::task_bubble(c, g, moving, piece, task, fraction);
                    if b.has(mouse) {
                        hover = Some((task, b));
                    }
                }
            };
            for r in g.jobs() {
                let role = match r.phase() {
                    0 => 1,
                    1..=3 => 2,
                    _ => 3,
                };
                pin(role, r.staff, Prop::Run(r.plan.kind), r.done / r.work());
            }
            if let Some(a) = g.development.active {
                pin(
                    a.result.study().role,
                    a.staff,
                    Prop::Pilot(a.result.kind),
                    1. - a.left as f32 / a.result.days as f32,
                );
            }
            for study in &g.papers.active {
                let role = frontier_lab::papers::TOPICS[study.tech].role;
                pin(
                    role,
                    study.staff,
                    Prop::Paper(study.tech),
                    1. - study.left as f32 / study.days as f32,
                );
            }
        }
        hover
    }
}

pub fn machine(c: &mut Canvas, kind: usize, x: i32, y: i32, size: i32) {
    if kind >= KIT.len() {
        return;
    }
    let top = [148, 116, 76, 55, 48, 27, 20][kind];
    let height = [166, 196, 241, 268, 277, 302, 312][kind];
    let w = 360 * size / (height + 6);
    art::paint(
        c,
        &format!("gpu{kind}"),
        x + size / 2 - w / 2,
        y - w * (top - 3) / 360,
        w,
    )
}

#[test]
fn campus_pins_clear_faces_and_timers_in_either_seating_direction() {
    let mut g = Game {
        office: 2,
        cash: 100_000,
        ..Default::default()
    };
    for role in [1, 2, 3, 4, 1, 2, 3] {
        g.hire(role).unwrap();
    }
    for mask in 0..256 {
        for i in 0..8 {
            if g.layout.mirror(i) != (mask & (1 << i) != 0) {
                g.turn_desk(i).unwrap();
            }
        }
        let pieces = Scene::pieces(&g, false);
        for p in &pieces {
            let Prop::Desk(i) = p.kind else { continue };
            let (x, y) = p.pin_anchor(&g);
            for other in &pieces {
                let Prop::Desk(j) = other.kind else { continue };
                if i == j {
                    continue;
                }
                let (ox, oy) = other.pin_anchor(&g);
                let dist = |dx: i32, dy: i32| dx * dx + dy * dy;
                // Account for the bubble shadow and bobbing.
                assert!(dist(x - ox, y - oy) >= 56 * 56);
                let face = other.x + if other.mirrored { 25 } else { -25 };
                assert!(dist(x - face, y - other.y + 91) >= 50 * 50);
                let dx = ((x - other.x).abs() - 39).max(0);
                let dy = ((y - other.y + 105).abs() - 15).max(0);
                assert!(dist(dx, dy) >= 31 * 31);
            }
        }
    }
}

#[test]
fn cooling_moves_only_under_load_and_faults_stop_the_fans() {
    use frontier_lab::sim::Api;
    let mut c = Canvas::new(W, H);
    for office in [1, 2] {
        let mut g = Game {
            office,
            rigs: vec![2],
            ..Game::default()
        };
        c.buf.fill(0);
        Scene::airflow(&mut c, office, Workload::read(&g), 1.);
        assert!(c.buf.iter().all(|v| *v == 0));
        g.apis.push(Api {
            kind: 0,
            score: 82,
            arch: 0,
            student: false,
            compact: false,
            price: 1,
            age: 0,
        });
        let draw = |c: &mut Canvas, g: &Game, t: f32| {
            c.buf.fill(0);
            Scene::airflow(c, office, Workload::read(g), t);
            c.buf.clone()
        };
        let first = draw(&mut c, &g, 0.1);
        assert_ne!(first, draw(&mut c, &g, 0.2));
        let mut room = Scene {
            server_room: true,
            frozen: true,
            ..Default::default()
        };
        room.draw(&mut c, &g, 1., true, (-1, -1));
        let paused = c.buf.clone();
        room.draw(&mut c, &g, 2., true, (-1, -1));
        assert_eq!(paused, c.buf);
        g.throttle = 3;
        let stopped = draw(&mut c, &g, 0.1);
        assert_eq!(stopped, draw(&mut c, &g, 0.2));
        assert_ne!(first, stopped);
    }
}
