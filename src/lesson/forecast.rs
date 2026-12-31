//! One walk-forward split for the shop on the history card. See the
//! forecaster's toolbox and Friedman's gradient boosting in docs/history.md.
//! Days start on Monday. Only the deliberately invalid experiment can read
//! the footfall flag for a future day. No fit can access week four's sales.
const TRAIN: [u8; 21] = [
    11, 20, 10, 11, 12, 18, 24, // week one
    10, 11, 12, 11, 11, 22, 18, // week two
    19, 10, 9, 18, 11, 16, 14, // week three
];
pub const SALES: [u8; 7] = [11, 20, 11, 11, 12, 17, 24];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Method {
    LastWeek,
    Calendar,
    Footfall,
}

#[derive(Clone, Copy)]
enum Feature {
    Weekend,
    Promotion,
    BusyAtClose,
}

impl Feature {
    fn branch(self, day: usize) -> usize {
        usize::from(match self {
            Self::Weekend => day % 7 >= 5,
            Self::Promotion => matches!(day, 1 | 6 | 9 | 12 | 14 | 17 | 22 | 24 | 27),
            // The door counter is read once a day, after the shop closes.
            Self::BusyAtClose => matches!(day, 1 | 6 | 12 | 14 | 17 | 22 | 27),
        })
    }

    // A one-split regression tree. Each leaf predicts the mean remaining
    // error of the training days that fell into it.
    fn fit(self, errors: &[f32; TRAIN.len()]) -> (f32, [f32; 2]) {
        let mut sum = [0.; 2];
        let mut count = [0.; 2];
        for (day, error) in errors.iter().enumerate() {
            let leaf = self.branch(day);
            sum[leaf] += error;
            count[leaf] += 1.;
        }
        let means = std::array::from_fn(|i| sum[i] / count[i]);
        let loss = errors
            .iter()
            .enumerate()
            .map(|(day, error)| (error - means[self.branch(day)]).powi(2))
            .sum();
        (loss, means)
    }
}

impl Method {
    pub fn forecast(self) -> [f32; 7] {
        use Feature::*;
        let features: &[_] = match self {
            Self::LastWeek => {
                return std::array::from_fn(|i| f32::from(TRAIN[i + TRAIN.len() - 7]));
            }
            Self::Calendar => &[Weekend, Promotion],
            Self::Footfall => &[Weekend, Promotion, BusyAtClose],
        };
        let mean = TRAIN.iter().copied().map(f32::from).sum::<f32>() / TRAIN.len() as f32;
        let mut errors = TRAIN.map(|v| f32::from(v) - mean);
        let mut prediction = [mean; 7];
        for _ in 0..2 {
            let (_, split, leaves) = features
                .iter()
                .map(|f| {
                    let (loss, leaves) = f.fit(&errors);
                    (loss, f, leaves)
                })
                .min_by(|a, b| a.0.total_cmp(&b.0))
                .unwrap();
            for (i, error) in errors.iter_mut().enumerate() {
                *error -= leaves[split.branch(i)];
            }
            for (i, forecast) in prediction.iter_mut().enumerate() {
                *forecast += leaves[split.branch(i + TRAIN.len())];
            }
        }
        prediction
    }
}

pub fn mean_absolute_error(prediction: [f32; 7]) -> f32 {
    prediction
        .into_iter()
        .zip(SALES)
        .map(|(p, y)| (p - f32::from(y)).abs())
        .sum::<f32>()
        / SALES.len() as f32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_late_feature_beats_a_useful_prediction_on_paper() {
        let [last, ready, late] =
            [Method::LastWeek, Method::Calendar, Method::Footfall].map(Method::forecast);
        assert_eq!(last, [19., 10., 9., 18., 11., 16., 14.]);
        // Both Tuesday and Thursday have promotions. Only Tuesday is busy.
        assert_eq!(ready[1], ready[3]);
        assert!(late[1] > late[3]);
        for (p, mae) in [(last, 5.57), (ready, 1.82), (late, 0.63)] {
            assert!((mean_absolute_error(p) - mae).abs() < 0.005);
        }
    }
}
