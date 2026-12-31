//! Optional experiments inside the history book. Each answers a question
//! about the current brief, without spending company time or money.
use super::*;
use crate::lesson::forecast::{self, Method as Model};

#[derive(Clone, Copy)]
pub(super) enum Example {
    Scaling,
    Forecast,
}

const SIZES: [u8; Example::OPTIONS] = [1, 2, 4];
const METHODS: [Model; Example::OPTIONS] = [Model::LastWeek, Model::Calendar, Model::Footfall];

impl Example {
    pub const OPTIONS: usize = 3;

    pub fn for_card(item: Milestone) -> Option<Self> {
        match item.label {
            "Scaling laws" => Some(Self::Scaling),
            "Boosting" => Some(Self::Forecast),
            _ => None,
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            Self::Scaling => "Try a scaling budget",
            Self::Forecast => "Try a sales forecast",
        }
    }

    pub fn draw(self, app: &mut App, c: &mut Canvas, choice: usize) {
        let (title, question, options) = match self {
            Self::Scaling => (
                "Fit a dense decoder to the budget",
                "Spend the same training compute in one pass. Use 25B tokens at most. You have 6 GB for 16-bit weights. Which model fits both limits?",
                ["1B parameters", "2B parameters", "4B parameters"],
            ),
            Self::Forecast => (
                "Which forecast can the shop use?",
                "On Sunday night you plan next week's stock. Learn from three weeks of sales. Test on week four. Which inputs do you have in time?",
                ["Repeat last week", "Use the calendar", "Add door counts"],
            ),
        };
        c.text(580, 245, 4, title, NAVY);
        c.paragraph(Rect(580, 284, 662, 53), 3, question, NAVY);
        for (i, label) in options.into_iter().enumerate() {
            app.button(
                c,
                Rect(580 + 223 * i as i32, 350, 212, 43),
                label,
                Era(Command::Choose(i)),
                if choice == i { NAVY } else { BOX },
            );
        }
        match self {
            Self::Scaling => scale_example(c, SIZES[choice]),
            Self::Forecast => backtest(c, METHODS[choice]),
        }
    }
}

fn scale_example(c: &mut Canvas, n: u8) {
    let tokens = 40 / n;
    let weights = 2 * n;
    let row = |c: &mut Canvas, y, label, value: String, fraction: f32, color| {
        c.text(580, y, 2, label, MUTED);
        c.progress(Rect(790, y + 5, 233, 11), fraction, color);
        c.right(1240, y, 2, &value, color);
    };
    row(
        c,
        409,
        "Training tokens",
        format!("{tokens}B   /   25B"),
        f32::from(tokens) / 25.,
        if tokens <= 25 { MINT } else { RED },
    );
    row(
        c,
        445,
        "Weight storage",
        format!("{weights} GB   /   6 GB"),
        f32::from(weights) / 6.,
        if weights <= 6 { MINT } else { RED },
    );
    row(
        c,
        481,
        "Work per new token",
        format!("~{}B operations", 2 * n),
        f32::from(n) / 4.,
        SKY,
    );

    let (message, ink) = if tokens > 25 {
        (
            "Too little data. Repeating the corpus would break the one-pass rule.",
            GOLD,
        )
    } else if weights > 6 {
        (
            "The weights alone exceed your memory budget. Try a smaller model.",
            GOLD,
        )
    } else {
        (
            "Both fit. Compare validation loss before committing to this size.",
            MINT,
        )
    };
    c.fit(580, 521, 660, 3, message, ink);
    c.paragraph(Rect(580, 561, 660, 47), 1,
            "Rough dense costs per token for N parameters are 6 x N operations to train and 2 x N to predict. This omits attention overhead and extra memory for training.", MUTED);
}

fn backtest(c: &mut Canvas, model: Model) {
    let prediction = model.forecast();
    let mae = forecast::mean_absolute_error(prediction);
    for (x, label, color) in [(580, "Predicted", SKY), (714, "Sold", MINT)] {
        c.round(Rect(x, 409, 12, 12), 3, color);
        c.text(x + 20, 404, 2, label, NAVY);
    }
    c.right(
        1240,
        403,
        3,
        &format!("Mean absolute error    {mae:.2} units"),
        NAVY,
    );
    let days = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];
    for (i, label) in days.into_iter().enumerate() {
        let x = 628 + i as i32 * 94;
        let sold = forecast::SALES[i];
        for (pos, n, value, ink) in [
            (x - 16, prediction[i], format!("{:.1}", prediction[i]), SKY),
            (x + 16, f32::from(sold), sold.to_string(), MINT),
        ] {
            let height = (n * 2.35).round() as i32;
            let y = 514 - height;
            c.round(Rect(pos - 12, y, 24, height), 3, ink);
            c.center(pos, y - 20, 1, &value, ink);
        }
        c.center(x, 516, 1, label, MUTED);
    }
    let (text, color) = match model {
        Model::LastWeek => (
            "Use last Monday for Monday, and so on. The shop moved its promotions. Can you use the new calendar to reduce the error?",
            NAVY,
        ),
        Model::Calendar => (
            "Two small trees correct the average using planned promotions and weekends. Both features are known on Sunday. Thursday's promotion did poorly.",
            MINT,
        ),
        Model::Footfall => (
            "Data leakage! The door counter flags busy days at closing time. That explains Thursday's weak sales after the fact. Try the calendar instead.",
            RED,
        ),
    };
    c.paragraph(Rect(580, 546, 665, 65), 2, text, color);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples_only_use_their_own_cards_and_leave_the_lab_unchanged() {
        let mut a = App::new(Game::default());
        let mut c = Canvas::new(W, H);
        a.act(Show(Guide));
        a.act(Era(Command::Start));
        for (card, expected) in [
            (
                related(4, Some(1)),
                ["Too little", "Both fit", "The weights"],
            ),
            (
                related(1, None),
                ["Use last", "Two small trees", "Data leakage"],
            ),
        ] {
            a.act(Era(Command::Read(card)));
            assert_eq!(a.chronicle.example_choice, None);
            a.act(Era(Command::Try));
            for (i, prefix) in expected.into_iter().enumerate() {
                a.act(Era(Command::Choose(i)));
                c.labels.clear();
                a.origins(&mut c);
                assert_eq!(a.chronicle.example_choice, Some(i));
                assert!(
                    c.labels.iter().any(|(_, s)| s.starts_with(prefix)),
                    "{prefix}"
                );
            }
        }
        a.act(Era(Command::Try));
        assert_eq!(a.page, Origins);
        a.act(Era(Command::Read(0)));
        a.act(Era(Command::Choose(2)));
        assert_eq!(a.chronicle.example_choice, None);
        assert_eq!(a.page, Origins);
        assert_eq!((a.g.day, a.g.cash), (1, 4200));
    }
}
