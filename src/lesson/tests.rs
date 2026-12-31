use super::*;
use super::{
    models::layer_counts,
    operations::{expected_cents, profit},
    perception::{Change, EDITS, align},
};

#[test]
fn restored_badges_preserve_partial_cases_and_ignore_unknown_bits() {
    let mut lesson = Lesson::default();
    lesson.explore(Experiment::Open(Topic::Ocr));
    lesson.explore(Experiment::Threshold(2));
    let badges = lesson.badges();
    let mut resumed = Lesson::default();
    resumed.restore_badges(&badges);
    assert_eq!(resumed.badges(), badges);
    assert_eq!(resumed.progress(Topic::Ocr), (1, 2));
    assert_eq!(resumed.topic, Topic::Spam);
    resumed.restore_badges(&[u8::MAX; TOPICS.len() + 2]);
    for topic in TOPICS {
        assert!((1..=8).contains(&Lesson::case_count(topic)));
        assert!(resumed.completed(topic), "{topic:?}");
    }
    resumed.restore_badges(&[0b1000_0001, 0b1111_1110]);
    assert_eq!(resumed.badges()[0], 1);
    assert!(resumed.badges()[1..].iter().all(|&b| b == 0));
    resumed.restore_badges(&[]);
    assert_eq!(resumed.badges(), [0; TOPICS.len()]);
}
#[test]
fn mail_cutoff_moves_decisions_without_changing_predictions() {
    let mut lesson = Lesson::default();
    lesson.step();
    assert_eq!(lesson.errors(), (1, 1));
    let weights = lesson.weights;
    lesson.threshold = 60;
    assert_eq!(lesson.errors(), (0, 1));
    assert_eq!(weights, lesson.weights);
}
#[test]
fn validation_loss_bottoms_out_long_before_training_loss() {
    assert!(CURVE.windows(2).all(|pair| pair[0].0 > pair[1].0));
    assert_eq!(*BEST_CHECKPOINT, 2);
    assert!(CURVE[20].1 > CURVE[0].1);
}
#[test]
fn weights_and_cache_scale_independently() {
    let mut m = Memory {
        precision: 0,
        context: 2,
        users: 1,
    };
    let initial = m.components();
    assert!(initial.iter().sum::<f32>() > 24.);
    m.precision = 1;
    assert_eq!(m.components()[0], initial[0] / 2.);
    assert_eq!(m.components()[1], initial[1]);
    m.users = 2;
    assert_eq!(m.components()[1], initial[1] * 2.);
}
#[test]
fn batches_wait_for_arrivals_and_run_in_order() {
    for traffic in 0..2 {
        for batch in 0..3 {
            for delay in 0..3 {
                let plan = Queue {
                    traffic,
                    batch,
                    delay,
                }
                .simulate();
                for request in plan {
                    assert!(request.start >= request.arrival && request.finish > request.start);
                }
                assert!(plan.windows(2).all(|p| p[0].finish <= p[1].finish));
                for request in plan {
                    let group = plan.iter().filter(|r| r.start == request.start).count();
                    assert!(group <= [1, 4, 8][batch]);
                    assert_eq!(request.finish - request.start, 8 + 2 * group as i32);
                }
            }
        }
    }
    let plan = Queue {
        traffic: 1,
        batch: 1,
        delay: 1,
    }
    .simulate();
    assert_eq!(plan[0].start, 3);
    assert_eq!(plan[0].finish, 19);
    assert_eq!(plan[4].start, 33);
}
#[test]
fn stock_policy_follows_scenario_weights() {
    for (market, chances) in DEMAND.iter().enumerate() {
        assert_eq!(chances.iter().sum::<i32>(), 100);
        assert_eq!(best_order(market), market);
    }
    assert_eq!(profit(12, 4), -16);
    assert_eq!(expected_cents(1, 1), 1200);
}
#[test]
fn rotating_the_photo_changes_which_filter_finds_the_edge() {
    for photo in 0..2 {
        let mut wins = Vec::new();
        for filter in 0..2 {
            for x in 1..=3 {
                for y in 1..=3 {
                    let response = Edge {
                        photo,
                        filter,
                        x,
                        y,
                    }
                    .contrast();
                    assert!((0.0..=100.0).contains(&response));
                    if response >= 80. {
                        wins.push((filter, x, y));
                    }
                }
            }
        }
        assert_eq!(
            wins,
            if photo == 0 {
                vec![(0, 1, 2)]
            } else {
                vec![(1, 2, 3)]
            }
        );
    }
}
#[test]
fn caption_error_rates_count_each_word_edit() {
    assert_eq!(align("a b c", "a b c").count(), 0);
    assert_eq!(align("a b c", "a c").missing, 1);
    assert_eq!(align("one", "one two three").extra, 2);
    assert_eq!(EDITS[0][0].wrong, 1);
    assert_eq!(EDITS[0][1].extra, 2);
    assert_eq!(EDITS[1][1].missing, 1);
    assert_eq!(EDITS[2][0].count(), EDITS[2][1].count());
    use Change::*;
    assert_eq!(EDITS[0][0].details, vec![(5, Replace("nine", "five"))]);
    assert_eq!(
        EDITS[1][1].details,
        vec![(1, Omit("not")), (6, Replace("seven", "eleven"))]
    );
    assert_eq!(
        EDITS[0][1].details,
        vec![(0, Insert("please")), (9, Insert("thanks"))]
    );
    assert_eq!(EDITS[2][1].details, vec![(0, Omit("the"))]);
    assert_eq!(align("", "all extra").extra, 2);
    assert_eq!(align("all missing", "").missing, 2);
    for e in EDITS.iter().flatten() {
        assert_eq!(e.count(), e.wrong + e.missing + e.extra);
    }
}
#[test]
fn temperature_changes_sampling_but_preserves_attention() {
    let mut prompt = Completion::default();
    let (weights, cold) = prompt.probabilities();
    prompt.temperature = 2;
    let (same, warm) = prompt.probabilities();
    assert_eq!(weights, same);
    assert!(cold[0] > warm[0]);
    assert!((cold.iter().sum::<f32>() - 1.).abs() < 1e-6);
    prompt.mask = 1;
    let (masked, neutral) = prompt.probabilities();
    assert_eq!(masked[1], 0.);
    assert_eq!(neutral[0], neutral[1]);
}
#[test]
fn pair_counts_and_recurrent_costs_are_distinct() {
    assert_eq!(layer_counts(0, 0), (4 * 128 * 129 / 2, 0));
    assert_eq!(layer_counts(1, 0), (128 * 129 / 2, 3 * 128));
    assert_eq!(layer_counts(2, 0), (0, 4 * 128));
}
#[test]
fn isolated_final_review_cannot_fix_upstream_failures() {
    let mut chain = Chain {
        success: 1,
        steps: 2,
        review: 0,
    };
    let unassisted = chain.survival()[10];
    assert!((unassisted - 0.95f32.powi(10)).abs() < 1e-6);
    chain.review = 1;
    let last = chain.survival()[10];
    assert!(last > unassisted && last < 0.95f32.powi(9));
    chain.review = 2;
    assert!(chain.survival()[10] > last);
}
