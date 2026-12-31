//! Summarize the live client's constraints before players commit a run.
//! The ordinary review score remains visible for a license or different client.
use frontier_lab::{
    contracts::{ContractTargets, Requirement},
    sim::Game,
};

pub(super) fn plan(g: &Game, t: ContractTargets) -> String {
    let (_, score, _) = g.challenge();
    let need = g.contract_condition();
    match g.contract_requirement() {
        Requirement::Student => {
            return format!(
                "Contract needs a student. Distill at the checkpoint and host at {score}+."
            );
        }
        Requirement::CompactStudent => {
            return format!(
                "Contract needs an 8-bit student. Distill and reach {}+ before converting for {score}+.",
                t.student.unwrap_or(score)
            );
        }
        _ => (),
    }
    match (t.full, t.student) {
        (None, None) => {
            format!("Wrong design for this contract. {need}. Other customers still accept it.")
        }
        (None, Some(s)) if s > score => {
            format!("Contract needs a {s}+ student, then 8-bit for {score}+. {need}.")
        }
        (None, Some(s)) => format!("Contract needs a {s}+ student. {need}."),
        (Some(f), Some(s)) if f > s => {
            format!("Contract needs a {s}+ student or {f}+ full model in 8-bit. {need}.")
        }
        _ => format!("Contract target {score}+. {need}. Host a fresh API."),
    }
}

pub(super) fn checkpoint(g: &Game, t: ContractTargets, eligible: [bool; 2]) -> String {
    let (_, score, _) = g.challenge();
    match (eligible, t.full, t.student) {
        ([false, false], None, None) =>
            format!("This contract requires a different design. {}. You can still sell to another customer.", g.contract_condition()),
        ([false, false], _, _) =>
            "Neither choice can qualify for the current service contract, even with reviews and an audit. You can still pursue a regular release.".into(),
        ([false, true], _, Some(s)) if s > score =>
            format!("Only the student can qualify for this contract. Reach {s} before release, then choose 8-bit in Serving. The final score must be {score}+."),
        ([false, true], _, Some(s)) =>
            format!("Only the student can qualify for this contract. Aim for {s}+ at release, then host it. {}", g.contract_condition()),
        ([true, false], Some(f), _) =>
            format!("The student cannot qualify for this contract. Keep the full model and aim for {f}+ at release. {}", g.contract_condition()),
        ([true, true], Some(f), Some(s)) if f > s =>
            format!("For this contract, reach {f} with the full model and deploy in 8-bit. A student can qualify with {s} and full precision."),
        _ => format!("Either model can meet the contract score of {score}+ after reviews. Check serving requirements. {}.", g.contract_condition()),
    }
}

pub(super) fn release(g: &Game, t: ContractTargets, student: bool, result: i32) -> Option<String> {
    let score = g.challenge().1;
    match t.for_model(student) {
        None if t.full.is_none() && t.student.is_none() => {
            Some("Wrong design for this contract.".into())
        }
        None => Some("This contract needs a student.".into()),
        Some(n) if result < n => Some(format!("Contract needs {n}+ before deployment.")),
        Some(n) if n > score => Some(format!(
            "Convert to 8-bit in Serving. Keep {score}+ quality."
        )),
        _ => None,
    }
}

pub(super) fn timing(t: frontier_lab::training::ServiceEstimate, include_day: bool) -> String {
    let model = if t.student { "Student" } else { "Full model" };
    let reviews = match t.funded {
        0 => "free review",
        1 => "fund review 1",
        2 => "fund review 2",
        3 => "fund 1 & 2",
        4 => "fund review 3",
        5 => "fund 1 & 3",
        6 => "fund 2 & 3",
        _ => "fund all",
    };
    let day = if include_day {
        format!("Day {}  /  ", t.day)
    } else {
        String::new()
    };
    let audit = if t.audit { " + audit" } else { "" };
    format!("{day}{model}    /    {reviews}{audit}")
}
