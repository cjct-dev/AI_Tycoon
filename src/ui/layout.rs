//! The markers are computed from the same isometric anchors as the props.
//! An occupied destination exchanges two places, including across rows.
use super::*;

pub(super) fn pulse(t: f32) -> i32 {
    (t * 4.).sin().mul_add(3., 0.) as i32
}

impl App {
    fn pad_label(&self, zone: Zone, index: usize) -> String {
        let g = &self.g;
        let Some(item) = g.occupant_at(zone, index) else {
            return "Empty".to_string();
        };
        match zone {
            Zone::Desks => NAMES[g.team[item].name].to_string(),
            Zone::Machines | Zone::Racks => {
                format!("{}     /     Slot {}", KIT[g.rigs[item]], item + 1)
            }
            Zone::Facilities => {
                let idx = g
                    .fitout
                    .iter()
                    .enumerate()
                    .filter(|&(_, &built)| built)
                    .nth(item)
                    .unwrap()
                    .0;
                FACILITIES[idx].name.to_string()
            }
        }
    }
    pub(super) fn arrange(&mut self, c: &mut Canvas, t: f32) {
        c.card(Rect(18, 12, 1404, 69));
        icon(c, 8, 39, 17, 57);
        c.text(103, 28, 6, "Floor plan", NAVY);
        for (j, (group, label)) in [
            (Zone::Desks, "Desks"),
            (Zone::Machines, "Office PCs"),
            (Zone::Facilities, "Facilities"),
            (Zone::Racks, "Server room"),
        ]
        .into_iter()
        .take(if self.g.office == 0 { 3 } else { 4 })
        .enumerate()
        {
            self.button(
                c,
                Rect(291 + j as i32 * 201, 24, 190, 42),
                label,
                Area(group),
                if self.area == group { SKY } else { BOX },
            );
        }
        self.button(
            c,
            Rect(1125, 24, 181, 42),
            "Restore layout",
            RestorePlan,
            BOX,
        );
        self.close(c, Rect(1354, 24, 45, 42), Show(Build));
        c.card(Rect(1030, 99, 389, 598));
        c.text(1054, 121, 5, OFFICES[self.g.office], NAVY);
        let n = self.g.pads(self.area);
        c.right(
            1391,
            123,
            2,
            &format!("{} / {n}", self.g.occupants(self.area)),
            SKY,
        );
        let hint = match self.selected {
            Some(_) => "Pick a destination to move or swap. Select the same spot to cancel.",
            None if self.g.occupants(self.area) == 0 && self.area != Zone::Facilities => {
                "Buy machines in Compute. Racks go to the server room and PCs stay in the office."
            }
            None if self.g.occupants(self.area) == 0 => {
                "Build a facility first. New equipment appears on a free pad."
            }
            None => {
                "Choose an occupied spot in the room or on the list. Then choose a new position."
            }
        };
        c.wrap(1054, 164, 336, 2, hint, MUTED);
        for i in 0..n {
            let y = 243 + i as i32 * 47;
            let (x, fy) = scene::Scene::pad(&self.g, self.area, i);
            let label = self.pad_label(self.area, i);
            let empty = label == "Empty";
            let marked = Some(i) == self.selected;
            let py = fy - if empty { 0 } else { 45 };
            let on_floor = self.hit(Rect(x - 26, py - 26, 52, 52), Pad(i));
            let on_list = self.hit(Rect(1049, y, 349, 40), Pad(i));
            let col = if marked {
                MINT
            } else if on_floor || on_list {
                LILAC
            } else if empty {
                MUTED
            } else {
                SKY
            };
            let over = on_floor || on_list;
            c.round(
                Rect(1049, y, 349, 40),
                13,
                if marked || over {
                    mix(PAPER, col, 38)
                } else {
                    INSET
                },
            );
            c.oval(1070, y + 20, 14, 14, col);
            let numeral = format!("{}", i + 1);
            c.center(1070, y + 11, 0, &numeral, PAPER);
            c.text(1101, y + 10, 2, &label, if empty { MUTED } else { NAVY });
            if marked {
                c.right(1382, y + 12, 0, "SELECTED", col)
            }
            let r = if over || marked { 24 } else { 20 };
            if marked {
                let k = r + 9 + pulse(t);
                c.glass(Rect(x - k, py - k, k * 2, k * 2), k, MINT, 92)
            }
            c.oval(x, py + 2, r + 4, r + 4, NAVY);
            c.oval(x, py, r + 3, r + 3, PAPER);
            c.oval(x, py, r, r, col);
            c.center(
                x,
                py - 13,
                5,
                &if empty { "+".into() } else { numeral },
                PAPER,
            );
        }
        if self.area == Zone::Desks && self.selected.is_some() {
            self.button(
                c,
                Rect(1053, 635, 340, 41),
                "Rotate selected desk",
                Rotate,
                SKY,
            )
        }
        if matches!(self.area, Zone::Machines | Zone::Racks) && self.g.occupants(self.area) == 0 {
            self.button(
                c,
                Rect(1053, 635, 340, 41),
                "Shop for computers",
                Show(Compute),
                SKY,
            );
        }
        if self.area == Zone::Facilities && self.g.occupants(self.area) == 0 {
            self.button(
                c,
                Rect(1053, 635, 340, 41),
                "Build a facility",
                Show(Build),
                SKY,
            )
        }
        c.card(Rect(19, 718, 1402, 79));
        c.text(44, 738, 2, "Time paused", NAVY);
        c.text(
            44,
            760,
            1,
            "Moving desks and equipment is free. Existing hardware and duties are preserved.",
            MUTED,
        );
        self.button(
            c,
            Rect(953, 734, 195, 45),
            "Back to build",
            Show(Build),
            BOX,
        );
        self.button(
            c,
            Rect(1161, 734, 235, 45),
            "Done",
            Show(if self.shop_back.is_some() {
                Build
            } else {
                Home
            }),
            MINT,
        )
    }
}
