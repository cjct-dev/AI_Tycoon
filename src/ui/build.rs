//! Office upgrades, lab facilities and lighting.
use super::*;

impl App {
    pub(super) fn build(&mut self, c: &mut Canvas) {
        let office = self.g.office;
        let light = self.g.company.lighting;
        self.button(
            c,
            Rect(449, 79, 135, 39),
            if office == 0 {
                "Server rooms"
            } else {
                "Server room"
            },
            if office == 0 { Show(Power) } else { Room(true) },
            SKY,
        );
        self.button(
            c,
            Rect(596, 79, 272, 39),
            &format!("Lighting     /     {}   >", light.label()),
            Lights,
            BOX,
        );
        c.round(Rect(170, 157, 384, 554), 16, INSET);
        c.text(188, 178, 5, OFFICES[office], NAVY);
        c.right(535, 182, 2, &format!("{}/day", money(RENT[office])), MUTED);
        let room = if light.dusk(self.g.day) > 128 {
            "roomDusk"
        } else {
            "room"
        };
        art::paint(c, &format!("{room}{office}_297"), 214, 197, 297);
        self.button(
            c,
            Rect(209, 376, 304, 37),
            "Arrange the floor",
            Show(Arrange),
            MINT,
        );
        c.text(
            192,
            428,
            2,
            &format!(
                "{} desks    /    {} machines    /    {} facilities",
                DESKS[office],
                SLOTS[office],
                self.g.space()
            )
            .replace("1 facilities", "1 facility"),
            SKY,
        );
        c.rect(190, 468, 345, 1, BORDER);
        if office < 2 {
            let i = office + 1;
            c.text(191, 488, 4, &format!("Next    /    {}", OFFICES[i]), NAVY);
            c.text(
                191,
                528,
                2,
                &format!(
                    "{} desks, {} machines, {} facilities",
                    DESKS[i],
                    SLOTS[i],
                    i + 1
                ),
                MUTED,
            );
            c.text(
                191,
                562,
                2,
                &format!("New rent    {}/day", money(RENT[i])),
                MUTED,
            );
            let net = self.g.net() + RENT[office] - RENT[i];
            c.text(
                191,
                591,
                2,
                &format!("New daily net    {}", delta(net)),
                if net < 0 { RED } else { MINT },
            );
            self.button(
                c,
                Rect(190, 640, 342, 48),
                &format!("Move     {}", money(MOVE[office])),
                Move,
                SKY,
            );
        } else {
            c.wrap(192,501,340,4,"Your campus is at full size. Improve existing machines or replace a facility to adapt to the next challenge.",NAVY);
            self.button(
                c,
                Rect(190, 640, 342, 48),
                "Upgrade machines",
                Show(Compute),
                SKY,
            );
        }
        c.text(
            578,
            161,
            4,
            &format!(
                "Facilities    {} / {} built",
                self.g.built(),
                self.g.space()
            ),
            NAVY,
        );
        c.right(1265, 163, 1, "Sell for half the purchase price.", MUTED);
        for (i, f) in FACILITIES.iter().enumerate() {
            let x = 577 + i as i32 % 2 * 353;
            let y = 201 + i as i32 / 2 * 260;
            let selected = self.highlight == Some(Prop::Facility(i));
            let built = self.g.fitout[i];
            c.panel(
                Rect(x, y, 340, 247),
                if selected { 0xe3efff } else { INSET },
                if built {
                    MINT
                } else {
                    if selected { SKY } else { BOX }
                },
            );
            art::paint(c, &format!("add{i}"), x + 2, y - 9, 114);
            c.fit(x + 108, y + 19, 224, 4, f.name, NAVY);
            c.text(x + 108, y + 54, 2, f.benefit, MINT);
            c.wrap(x + 18, y + 103, 303, 1, f.description, MUTED);
            let label = if built {
                format!("Sell    {}", money(f.cost / 2))
            } else {
                format!("Build    {}", money(f.cost))
            };
            self.button(
                c,
                Rect(x + 16, y + 187, 307, 43),
                &label,
                if built { Show(Sell(i)) } else { Install(i) },
                if built || self.g.built() >= self.g.space() {
                    BOX
                } else {
                    MINT
                },
            );
        }
    }
}
