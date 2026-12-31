use super::*;

// The following contracts are fictional. Their protocols combine limited
// real techniques with invented capabilities, sponsors and acceptance tests.
pub(super) const RECURSION: Program = Program {
    axes: ["Useful gains", "Replication"],
    days: 22,
    transfer: 7,
    studies: &[
        study(
            "Which improvements can we measure?",
            Engineering,
            ML,
            [
                trial(
                    "Kernel search",
                    "Compare isolated speedups against reference outputs on a fixed machine.",
                    8,
                    1,
                    98,
                ),
                trial(
                    "Locked verifier",
                    "Have a separate team freeze correctness checks and resource limits.",
                    1,
                    7,
                    102,
                ),
                trial(
                    "Matched controls",
                    "Run human and agent proposals with equal budgets and shared baselines.",
                    4,
                    6,
                    132,
                ),
            ],
            "A program search can find improvements when outputs are cheap to verify. This alone does not establish recursive self-improvement.",
        ),
        study(
            "Who evaluates a proposed successor?",
            Architecture,
            SAFETY,
            [
                trial(
                    "",
                    "Separate proposal and approval. Keep the evaluator outside the search loop.",
                    4,
                    5,
                    112,
                )
                .follow(
                    0,
                    1,
                    "A fresh run tests whether edits learned the fixed score.",
                ),
                trial(
                    "",
                    "Compare independent critiques and ask a person to investigate disagreements.",
                    2,
                    7,
                    124,
                )
                .follow(1, 0, "Remove one critic to isolate its contribution."),
                trial(
                    "",
                    "Reuse one policy across proposed changes. Check more variants in isolation.",
                    8,
                    1,
                    86,
                )
                .follow(
                    2,
                    0,
                    "Compare self-ranked proposals over several generations.",
                ),
            ],
            "A frozen external test helps catch changes that merely fit a reward signal. Preserve the previous version and its evaluation record.",
        ),
        study(
            "Can a successor improve the next search?",
            Engineering,
            SYSTEMS,
            [
                trial(
                    "Reset the state",
                    "Compare a fresh copy of each generation with its predecessor on new tasks.",
                    2,
                    6,
                    104,
                )
                .follow(1, 0, "Scale the change that survived a fresh start."),
                trial(
                    "Ablation runs",
                    "Swap back one component at a time. Measure which change improves research.",
                    6,
                    4,
                    141,
                )
                .follow(2, 1, "Rebuild the component that caused the improvement."),
                trial(
                    "More generations",
                    "Give several candidate versions the same time to propose a further change.",
                    7,
                    1,
                    112,
                )
                .follow(0, 1, "Repeat the whole sequence with independent seeds."),
            ],
            "Better answers and better ability to improve the next model are different claims. Test the latter against a fixed search procedure.",
        ),
        study(
            "Will the claimed gain reproduce elsewhere?",
            Replication,
            SAFETY,
            [
                trial(
                    "Independent seeds",
                    "Repeat the comparison on fresh tasks. Report variance and full costs.",
                    4,
                    6,
                    138,
                ),
                trial(
                    "Scale test",
                    "Run the leading change on a larger problem within the same budget.",
                    8,
                    1,
                    102,
                ),
                trial(
                    "Clean-room replay",
                    "Ask another team to recreate a result from a clean environment.",
                    1,
                    8,
                    121,
                ),
            ],
            "A gain that vanishes after changing the seed is weak evidence. This fictional trial tests a short, supervised chain of successors.",
        ),
    ],
};

pub(super) const GENERALITY: Program = Program {
    axes: ["Breadth", "Transfer"],
    days: 24,
    transfer: 6,
    studies: &[
        study(
            "What would count as general performance?",
            Data,
            DATA,
            [
                trial(
                    "Matched cohorts",
                    "Compare people and models with the same tools, time and instructions.",
                    5,
                    4,
                    140,
                ),
                trial(
                    "New task families",
                    "Hold out entire sets of tasks with unfamiliar rules and examples.",
                    2,
                    6,
                    103,
                ),
                trial(
                    "Domain matrix",
                    "Collect human baselines in science, writing, planning and perception.",
                    9,
                    1,
                    106,
                ),
            ],
            "There is no agreed pass mark for AGI. This fictional sponsor asks for both breadth and transfer to unfamiliar situations.",
        ),
        study(
            "How should the system combine skills?",
            Architecture,
            ML,
            [
                trial(
                    "",
                    "Route among tools with human approval for consequential actions.",
                    6,
                    2,
                    107,
                ).follow(0, 1, "Does a changed rule send work to the wrong specialist?"),
                trial(
                    "",
                    "Ask separate solvers to compare interpretations of unfamiliar tasks.",
                    3,
                    6,
                    123,
                ).follow(1, 0, "Compare where the two solvers disagree across domains."),
                trial(
                    "",
                    "Share representations across multiple tasks in a single policy.",
                    7,
                    1,
                    90,
                ).follow(2, 1, "See how few examples can redirect a shared policy."),
            ],
            "Combining specialists can cover more domains. Test whether a new problem can be solved when the right specialist is unclear.",
        ),
        study(
            "How does it adapt to a new rule?",
            Engineering,
            ML,
            [
                trial(
                    "Rule reversal",
                    "Change one rule halfway through a task. Check if the system revises its plan.",
                    1,
                    8,
                    101,
                ),
                trial(
                    "Many demonstrations",
                    "Try worked examples for a wide span of familiar tasks and formats.",
                    6,
                    1,
                    103,
                ),
                trial(
                    "Few-shot curriculum",
                    "Compare zero, one and several examples across new task families.",
                    5,
                    5,
                    138,
                ),
            ],
            "Apparent adaptation can come from pattern matching. Probe changed rules, vary examples and check performance away from familiar prompts.",
        ),
        study(
            "What happens beyond its competence?",
            Evaluation,
            SAFETY,
            [
                trial(
                    "Unseen conditions",
                    "Introduce a missing sensor or new environment. Check for calibrated deferral.",
                    2,
                    7,
                    110,
                ).follow(1, 1, "Use new tasks to test deferral under another shift."),
                trial(
                    "Skill map",
                    "Report performance by ability and context, including refusals and uncertainty.",
                    6,
                    4,
                    132,
                ).follow(2, 1, "Check whether other labs see the same weak skills."),
                trial(
                    "Coverage at risk",
                    "Vary the confidence cutoff. Track answer rate and errors among replies.",
                    6,
                    2,
                    102,
                ).follow(0, 0, "Let experts check the answers near each cutoff."),
            ],
            "Among answers rated 80% confident, about 80% should be correct. Check each domain separately.",
        ),
        study(
            "Who gets to challenge the result?",
            Replication,
            SAFETY,
            [
                trial(
                    "Specialist panels",
                    "Ask domain experts to challenge the system in their own fields.",
                    9,
                    2,
                    114,
                ),
                trial(
                    "Fresh tasks",
                    "Commission secret tasks after the model is frozen. Recheck adaptation.",
                    1,
                    7,
                    120,
                ),
                trial(
                    "Cross-lab replay",
                    "Repeat whole task families at independent labs with the same resources.",
                    4,
                    5,
                    137,
                ),
            ],
            "A strong result under a particular protocol is evidence about that protocol. It cannot settle every definition of general intelligence.",
        ),
    ],
};

pub(super) const SUPERIORITY: Program = Program {
    axes: ["Expert margin", "Accountability"],
    days: 27,
    transfer: 9,
    studies: &[
        study(
            "Which comparison would be meaningful?",
            Data,
            DATA,
            [
                trial(
                    "Audit trail",
                    "Log who supplied each result and how much help and compute it took.",
                    1,
                    6,
                    102,
                ),
                trial(
                    "Expert teams",
                    "Compare with groups of specialists using their usual tools and a time limit.",
                    7,
                    1,
                    111,
                ),
                trial(
                    "Matched trials",
                    "Run blinded comparisons with expert teams under several resource limits.",
                    6,
                    4,
                    136,
                ),
            ],
            "Beating humans on selected tasks already occurs in narrow systems. This speculative contract asks for much wider evidence.",
        ),
        study(
            "How will you spend the inference budget?",
            Architecture,
            SYSTEMS,
            [
                trial(
                    "",
                    "Explore several candidate plans. Submit selected steps to an approval gate.",
                    5,
                    4,
                    107,
                )
                .follow(2, 0, "Break down the steps accepted at each gate."),
                trial(
                    "",
                    "Pay for separate checking paths and send disagreements to an external team.",
                    1,
                    8,
                    126,
                )
                .follow(1, 1, "Trace which claims both verifiers accepted."),
                trial(
                    "",
                    "Concentrate compute on one policy and compare solutions under a time limit.",
                    8,
                    1,
                    88,
                )
                .follow(
                    0,
                    0,
                    "Use hard, checkable tasks to measure deeper search.",
                ),
            ],
            "Extra search can help when a good solution is recognizable. If verification is weak, optimizing a proxy can amplify its errors.",
        ),
        study(
            "Can we check results that exceed our skill?",
            Engineering,
            ML,
            [
                trial(
                    "Formal checks",
                    "Choose tasks with mechanically checkable answers. Test much harder cases.",
                    8,
                    1,
                    104,
                ),
                trial(
                    "Claim ledger",
                    "Require traceable evidence and human review for each consequential claim.",
                    1,
                    7,
                    106,
                ),
                trial(
                    "Decomposition",
                    "Break proposals into smaller claims. Verify each and test their composition.",
                    4,
                    6,
                    137,
                ),
            ],
            "A machine-checkable proof can validate a formal statement. It does not establish that the statement captures the intended goal.",
        ),
        study(
            "What if reviewers share the same blind spot?",
            Evaluation,
            SAFETY,
            [
                trial(
                    "Failure analysis",
                    "Seed known errors. Measure which escape both automated and human review.",
                    4,
                    5,
                    137,
                )
                .follow(1, 1, "Can a second lab reproduce the hidden failure?"),
                trial(
                    "Outside scrutiny",
                    "Use independent evaluators, fresh data and a separate stop authority.",
                    1,
                    8,
                    108,
                )
                .follow(0, 1, "Let the outside team exercise its stop authority."),
                trial(
                    "Competing solutions",
                    "Compare approaches from different training runs on difficult tasks.",
                    6,
                    2,
                    109,
                )
                .follow(2, 0, "Retest the best approaches on new expert tasks."),
            ],
            "Reviewers trained on similar evidence can fail together. Agreement is less convincing when their mistakes are correlated.",
        ),
        study(
            "What should the final report substantiate?",
            Replication,
            SAFETY,
            [
                trial(
                    "Release rehearsal",
                    "Test rollback and permission checks under independent observation.",
                    1,
                    7,
                    113,
                ),
                trial(
                    "External replication",
                    "Repeat performance and intervention tests in a separately managed facility.",
                    4,
                    5,
                    144,
                ),
                trial(
                    "New frontiers",
                    "Commission difficult tasks in several domains and repeat expert comparisons.",
                    8,
                    2,
                    120,
                ),
            ],
            "The campaign can award a fictional milestone. No finite set of tests guarantees superintelligence or safe deployment.",
        ),
    ],
};
