use super::*;

pub(super) const SUPPORT: Program = Program {
    axes: ["Coverage", "Grounding"],
    days: 11,
    transfer: 16,
    studies: &[
        study(
            "What goes into the language corpus?",
            Data,
            DATA,
            [
                trial(
                    "Broad mix",
                    "Tokenize licensed web text and manuals. Check how often rare terms split.",
                    8,
                    1,
                    91,
                ),
                trial(
                    "Source audit",
                    "Trace every answer to a dated manual. Remove near-duplicates across splits.",
                    2,
                    8,
                    111,
                ),
                trial(
                    "Stratified mix",
                    "Sample each product line, deduplicate and reserve whole documents for tests.",
                    5,
                    5,
                    122,
                ),
            ],
            "Tokenization sets the unit of prediction. A duplicate in the test split can make memorization look like generalization.",
        ),
        study(
            "How will you spend a fixed training budget?",
            Engineering,
            ML,
            [
                trial(
                    "More tokens",
                    "Train a smaller decoder longer on verified documents. Track held-out loss.",
                    3,
                    7,
                    99,
                ),
                trial(
                    "More weights",
                    "Fit a larger decoder to a shorter sample. Probe how many topics it covers.",
                    7,
                    2,
                    94,
                ),
                trial(
                    "Scaling sweep",
                    "Train several small models. Compare parameter counts and tokens at equal cost.",
                    6,
                    5,
                    140,
                ),
            ],
            "A bigger model can be undertrained. Estimate how loss changes with both model size and training tokens before scaling up.",
        ),
        study(
            "Which attention design should we validate?",
            Architecture,
            SYSTEMS,
            [
                trial(
                    "",
                    "Compare full causal attention against short and medium conversations.",
                    5,
                    5,
                    110,
                ),
                trial(
                    "",
                    "Share key and value heads. Measure how many simultaneous chats fit in memory.",
                    7,
                    1,
                    78,
                ),
                trial(
                    "",
                    "Extend the context window. Test citations near the start of long manuals.",
                    3,
                    8,
                    135,
                ),
            ],
            "Grouped-query attention shares cached keys and values across query heads. A long window still needs memory for more tokens.",
        ),
        study(
            "What follows the first demonstrations?",
            Evaluation,
            SAFETY,
            [
                trial(
                    "More examples",
                    "Fit a wider range of expert replies with supervised fine-tuning (SFT).",
                    8,
                    2,
                    102,
                ),
                trial(
                    "Preference pairs",
                    "Tune directly on pairs of preferred and rejected answers using DPO.",
                    4,
                    6,
                    113,
                ),
                trial(
                    "Reward model",
                    "Fit a reward to rankings. Train against it with reinforcement learning.",
                    2,
                    8,
                    147,
                ),
            ],
            "Start from the same SFT model and keep retrieval fixed. Agreement with a panel can rise while factual accuracy falls. Test both.",
        ),
    ],
};

pub(super) const CODE: Program = Program {
    axes: ["Tasks solved", "Regression tests"],
    days: 12,
    transfer: 8,
    studies: &[
        study(
            "What will the code model learn from?",
            Data,
            DATA,
            [
                trial(
                    "Repository split",
                    "Deduplicate forks. Hold back entire repositories and their tests.",
                    3,
                    7,
                    107,
                ),
                trial(
                    "Fill in the middle",
                    "Continue training on code with gaps. Use both the prefix and suffix.",
                    8,
                    2,
                    99,
                ),
                trial(
                    "Patch history",
                    "Pair licensed bug reports with reviewed commits and changed tests.",
                    5,
                    6,
                    134,
                ),
            ],
            "A random file split can leak near-identical functions across sets. Start from a compatible language checkpoint and specialize it on code.",
        ),
        study(
            "How much repository context should it read?",
            Architecture,
            ML,
            [
                trial(
                    "",
                    "Learn local edits from a function plus its imports. Run a small unit suite.",
                    6,
                    4,
                    108,
                ),
                trial(
                    "",
                    "Share the attention cache across heads. Batch many small completions.",
                    8,
                    1,
                    85,
                ),
                trial(
                    "",
                    "Include callers and test files. Check edits across several modules.",
                    3,
                    8,
                    131,
                ),
            ],
            "A larger context can expose hidden dependencies, but unrelated files can distract a model. Evaluate on real edit boundaries.",
        ),
        study(
            "How do we judge a candidate patch?",
            Engineering,
            SYSTEMS,
            [
                trial(
                    "Sample and select",
                    "Try several drafts on practice tests and keep one that passes.",
                    8,
                    2,
                    115,
                ),
                trial(
                    "Hidden tests",
                    "Check unseen edge cases and the original test suite in isolation.",
                    2,
                    8,
                    101,
                ),
                trial(
                    "Human review",
                    "Run the suite and ask a maintainer to review the diff and its assumptions.",
                    5,
                    6,
                    140,
                ),
            ],
            "More samples improve the chance of finding one passing draft. They do not guarantee that any single suggestion is reliable.",
        ),
    ],
};

pub(super) const CAPTION: Program = Program {
    axes: ["Visual detail", "Factuality"],
    days: 13,
    transfer: 15,
    studies: &[
        study(
            "How should vision connect to language?",
            Engineering,
            ML,
            [
                trial(
                    "Patch projector",
                    "Map image patches into the decoder's input space. Keep the two towers fixed.",
                    6,
                    3,
                    85,
                ),
                trial(
                    "Query tokens",
                    "Pool regions with learned queries. Test which details survive compression.",
                    4,
                    6,
                    112,
                ),
                trial(
                    "Region alignment",
                    "Match phrases to object regions. Compare captions with and without the object.",
                    2,
                    8,
                    120,
                ),
            ],
            "A visual encoder and a language decoder can be connected by training a projection. Sparse expert routing is optional.",
        ),
        study(
            "How should the decoder use visual tokens?",
            Architecture,
            SYSTEMS,
            [
                trial(
                    "",
                    "Present a grid of visual tokens before each caption. Test nearby attributes.",
                    5,
                    5,
                    99,
                ),
                trial(
                    "",
                    "Share cached keys and values. Test short captions against object labels.",
                    2,
                    7,
                    82,
                ),
                trial(
                    "",
                    "Keep several high-resolution crops in context for fine-grained descriptions.",
                    8,
                    3,
                    131,
                ),
            ],
            "Extra image tokens compete with text for context space. More pixels only help if the encoder and connector preserve the signal.",
        ),
        study(
            "Does the caption describe what happened?",
            Evaluation,
            SAFETY,
            [
                trial(
                    "Dense captions",
                    "Commission descriptions of small objects and spatial relationships.",
                    8,
                    2,
                    112,
                ),
                trial(
                    "Absent objects",
                    "Ask about missing objects as well as visible ones. Check false positives.",
                    2,
                    8,
                    98,
                ),
                trial(
                    "Frame order",
                    "Reverse the clip. Does the caption change from arrival to departure?",
                    6,
                    5,
                    140,
                ),
            ],
            "A caption can name every object and still get the action backwards. Keep the prompt fixed and vary the scene or the order of the frames.",
        ),
    ],
};

pub(super) const IMAGE: Program = Program {
    axes: ["Prompt match", "Image fidelity"],
    days: 12,
    transfer: 15,
    studies: &[
        study(
            "What should the denoiser learn?",
            Data,
            DATA,
            [
                trial(
                    "Relabel captions",
                    "Describe counts, colours and object relations explicitly in each text pair.",
                    8,
                    2,
                    103,
                ),
                trial(
                    "Clean latents",
                    "Test reconstruction with a frozen autoencoder on sharp edges and texture.",
                    2,
                    8,
                    91,
                ),
                trial(
                    "Noise sweep",
                    "Vary noise strength across examples. Check both layout and local detail.",
                    5,
                    6,
                    135,
                ),
            ],
            "Training adds known noise to images or latents. Generation starts with noise and repeatedly estimates a cleaner sample.",
        ),
        study(
            "Which generation pipeline should we test?",
            Architecture,
            ML,
            [
                trial(
                    "",
                    "Denoise in a learned compressed space. Compare decoded surfaces to references.",
                    3,
                    7,
                    106,
                ),
                trial(
                    "",
                    "Try a shorter sampling schedule. Compare many fast previews for each brief.",
                    7,
                    1,
                    79,
                ),
                trial(
                    "",
                    "Provide an outline as an extra condition and verify object placement.",
                    8,
                    3,
                    130,
                ),
            ],
            "A sampler trades inference steps for speed. Extra spatial conditioning can change composition without changing the text encoder.",
        ),
        study(
            "How should we set the guidance strength?",
            Evaluation,
            SAFETY,
            [
                trial(
                    "Strong guidance",
                    "Push samples closer to the text description. Check for saturated colours.",
                    8,
                    1,
                    86,
                ),
                trial(
                    "Blind preference",
                    "Have reviewers compare texture and lighting without seeing the prompt.",
                    2,
                    8,
                    110,
                ),
                trial(
                    "Paired ratings",
                    "Score prompt following and visual quality separately over several seeds.",
                    5,
                    6,
                    132,
                ),
            ],
            "A stronger conditioning signal can help prompt following while reducing diversity. A single attractive sample can be misleading.",
        ),
    ],
};
