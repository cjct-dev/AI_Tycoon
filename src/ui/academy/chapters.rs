//! Academy chapter text, field notes and lab-specific examples.
use super::{Game, Topic, grouped};

pub(super) struct Chapter {
    pub(super) name: &'static str,
    pub(super) title: &'static str,
    pub(super) task: &'static str,
    pub(super) unlock: &'static str,
    pub(super) notes: [(&'static str, &'static str); 3],
}
pub(super) fn chapter(topic: Topic) -> &'static Chapter {
    match topic {
        Topic::Spam => &Chapter {
            name: "Spam filter",
            title: "Can you save the receipt?",
            task: "Train once on 16 example emails. Then change the cutoff to catch two spam messages while letting all three genuine emails through.",
            unlock: "Open from day one.",
            notes: [
                (
                    "How can a computer spot spam?",
                    "Each example has a label, spam or genuine. Our two clues are counts of links and suspicious words. We call these features. The model learns how much weight to give each one when scoring new mail.",
                ),
                (
                    "Train, then predict",
                    "We fit logistic regression by gradient descent. Each pass adjusts the weights to reduce log loss, a penalty that grows with confident mistakes. Scoring new mail with those weights is called inference.",
                ),
                (
                    "Choose a cutoff",
                    "A false positive hides a real message. A false negative lets spam through. Raising the cutoff blocks fewer emails while leaving weights alone. Two messages can have the same clues but different labels.",
                ),
            ],
        },
        Topic::Validation => &Chapter {
            name: "Overfitting",
            title: "When should training stop?",
            task: "A new filter trains for 20 passes. Click a saved version on the chart. Find the lowest loss on the six validation emails kept out of training.",
            unlock: "Start your first training run.",
            notes: [
                (
                    "Three different jobs",
                    "Use training data to learn the weights. Use validation data to compare saved versions, called checkpoints. Keep a final test set separate for an independent check once you have chosen a model.",
                ),
                (
                    "Spot overfitting",
                    "A model can become more confident about patterns that only hold in its training set. A widening gap where validation loss rises while training loss falls is a warning. More compute alone may deepen that gap.",
                ),
                (
                    "What this small sample can tell you",
                    "Both curves come from actual training on the same tiny email example. The validation set has six messages. Tomorrow's incoming mail could behave differently, and repeatedly tuning to those six examples can bias your choice.",
                ),
            ],
        },
        Topic::Memory => &Chapter {
            name: "GPU memory",
            title: "Fit eight chats on one GPU",
            task: "Fit eight chats on a 24 GB graphics card. Keep 16k tokens per chat. A token is a piece of text, often a word or part of a word.",
            unlock: "Deliver a model or install more hardware.",
            notes: [
                (
                    "Storage and speed",
                    "A graphics processing unit (GPU) can do many calculations at once. Serving needs memory for the model and active chats. Training can use much more space to track how to adjust the weights.",
                ),
                (
                    "Count the weights",
                    "Eight bits make a byte. Eight billion weights at 16 bits take 16 billion bytes, or 16 decimal GB. Quantization stores each weight in fewer bits on average. Actual formats can add metadata and change output quality.",
                ),
                (
                    "Leave room for context",
                    "A transformer can reuse earlier calculations by storing them in a key-value cache. This example allows 128,000 bytes per token per chat plus 2 GB for other memory. Real costs depend on the model and software.",
                ),
            ],
        },
        Topic::Queues => &Chapter {
            name: "Serving queues",
            title: "Keep the slowest reply fast",
            task: "One server must answer eight requests. A batch runs several together. Meet the reply target for both steady traffic and bursts.",
            unlock: "Deliver a model or start hosting an API.",
            notes: [
                (
                    "What happens after a request?",
                    "An API lets other software call your model. The server queues the request, runs the model and returns a response. Latency measures time to a reply. Throughput measures how many requests finish per unit of time.",
                ),
                (
                    "Share the setup cost",
                    "One batch in this example takes 8 milliseconds plus 2 per request. Running four together takes 16 ms. Four separate runs take 40 ms. Waiting too long to fill the batch can still disappoint an early caller.",
                ),
                (
                    "One worker, one queue",
                    "The oldest waiting request sets the batching deadline. A full batch starts sooner if the worker is free. Existing work can push the actual wait past that limit. These invented timings exclude network delays.",
                ),
            ],
        },
        Topic::Stock => &Chapter {
            name: "Decision models",
            title: "Stock the market stall",
            task: "Each box costs $3 and sells for $5. Leftovers spoil. Pick the order with the highest average profit for each of the three markets.",
            unlock: "Start Demand forecast or Dispatch planner, or deliver two different models.",
            notes: [
                (
                    "Predicting and deciding",
                    "A forecast estimates how many boxes customers will want. A decision model combines those chances with costs and rewards. A policy is a rule that maps each market to an order.",
                ),
                (
                    "Compute an expectation",
                    "For each possible demand, sell the smaller of stock and demand. Subtract the cost of every box purchased. Multiply each resulting profit by its probability and add the three numbers.",
                ),
                (
                    "Question the goal",
                    "Maximizing average profit may leave some customers empty-handed or create waste. A different objective can change the best policy even when the forecasts are identical. Longer decisions also need to account for future consequences.",
                ),
            ],
        },
        Topic::Vision => &Chapter {
            name: "Image filters",
            title: "Find the edge of the package",
            task: "Click any of the nine inner squares to move a 3 by 3 filter. Find a contrast of at least 80 in both photos. Try switching the direction of the filter.",
            unlock: "Reach the Visual inspector project.",
            notes: [
                (
                    "See a picture as numbers",
                    "A camera records brightness at many points. Our tiny sample uses 0 for black and 100 for white. A sudden change can mark the edge of a package. Shadows and reflections can cause false alarms too.",
                ),
                (
                    "Look for a local pattern",
                    "This Sobel filter compares opposite sides of a square, giving the middle pair twice the weight. Multiply the nine samples by their filter weights, add them, ignore the sign and divide by four for a score out of 100.",
                ),
                (
                    "Reuse what another model learned",
                    "We set these weights by hand. Convolutional networks can learn filters from examples. Transfer learning can reuse a trained image model and adapt it to a new task, such as spotting flaws on the factory line.",
                ),
            ],
        },
        Topic::Ocr => &Chapter {
            name: "OCR labels",
            title: "Can the scanner read the parcel?",
            task: "The packing slip tells you the expected code. Change the brightness cutoff until the reader gets all three digits right on both parcel labels.",
            unlock: "Reach the Document reader project.",
            notes: [
                (
                    "From a picture to editable text",
                    "Optical character recognition (OCR) reads text from pictures. A document reader may need to straighten a page, find text regions and work out which lines belong together before returning the words.",
                ),
                (
                    "Turn shades of gray into ink",
                    "Here 0 means black and 255 means white. The scanner keeps marks darker than a cutoff. Too low and faint strokes vanish. Too high and ghost marks appear. Uneven lighting can call for different cutoffs across a page.",
                ),
                (
                    "When a wrong answer looks right",
                    "We know where each digit sits and match seven bars to ten patterns. A missing stroke can turn one digit into another. Real systems can learn shapes from examples and flag uncertain readings for review.",
                ),
            ],
        },
        Topic::Speech => &Chapter {
            name: "Captions (STT)",
            title: "Which caption should go live?",
            task: "Two speech models heard the same recording. Compare their words with the human transcript. Pick the caption that preserves the instructions for each clip.",
            unlock: "Reach the Speech captions project.",
            notes: [
                (
                    "From sound to text",
                    "Speech-to-text (STT) models learn to connect patterns in audio with text. Noise, unfamiliar voices and names can all matter. This exercise compares invented transcripts from two models.",
                ),
                (
                    "Measure word error rate",
                    "Count the fewest word replacements, insertions and deletions needed to match the transcript. Divide by the number of words in the human reference. Extra words can push the error rate above 100%.",
                ),
                (
                    "Check the cost of a mistake",
                    "An average error rate can hide mistakes in times, numbers or negations. Compare results across speakers and recording conditions. Review critical details separately before relying on automatic captions.",
                ),
            ],
        },
        Topic::Voice => &Chapter {
            name: "Speech (TTS)",
            title: "Fit the announcement into its slot",
            task: "Plan two text-to-speech announcements. Read 'Dr.' correctly, leave at least 200 ms at the comma and finish each line within 2,400 ms.",
            unlock: "Reach the Voice studio project.",
            notes: [
                (
                    "Choose the words before the sounds",
                    "A text-to-speech (TTS) system may expand abbreviations and turn words into speech sounds. The same letters can have different readings. A street address gives the system a clue about how to say 'Dr.'",
                ),
                (
                    "Give the sentence a rhythm",
                    "Speech synthesis models can predict duration, pitch and energy to shape the delivery. This silent timeline uses invented word lengths. Speeding up the words leaves the separate comma pause unchanged.",
                ),
                (
                    "Listen before release",
                    "A line can fit its slot and still be hard to understand. Test names, pauses and emphasis with listeners. Confirm that the speaker approved the intended use of the voice and tell the audience when speech is synthetic.",
                ),
            ],
        },
        Topic::Retrieval => &Chapter {
            name: "Semantic search",
            title: "Can you back up that reply?",
            task: "Your support bot has three questions. For each one, cite a current passage that supports the answer or choose No evidence if none does.",
            unlock: "Reach the Semantic search project.",
            notes: [
                (
                    "Search by meaning",
                    "An embedding represents a piece of text with a list of numbers. A model can learn to put related ideas close together. That lets a search for a parcel find a note about delivery even if the words differ.",
                ),
                (
                    "Measure the angle",
                    "Here each passage and question has two numbers set by hand. Picture each pair as an arrow from the origin. Cosine similarity is 1 for arrows pointing the same way. The answer can still be wrong.",
                ),
                (
                    "Give the model evidence",
                    "Retrieval-augmented generation (RAG) supplies retrieved passages to a model when it writes a reply. Check whether the passages are current, relevant and actually support the answer. Sometimes a better source is needed.",
                ),
            ],
        },
        Topic::Tokens => &Chapter {
            name: "LLM attention",
            title: "What comes after the prompt?",
            task: "What follows 'A baker cut the ...'? Change the job and temperature to make cloth at least 95% likely. Then try hiding the job.",
            unlock: "Reach the language model projects.",
            notes: [
                (
                    "A token at a time",
                    "A large language model (LLM) can predict the next token in a sentence. A token might be a word, part of one or punctuation. After each choice the model sees the longer sentence and can predict again.",
                ),
                (
                    "Two sets of percentages",
                    "An attention head is part of a model that mixes information from different positions in the text. The left percentages control that mix. A separate calculation gives the chances of the next word on the right.",
                ),
                (
                    "A tiny illustration",
                    "Here the weights are set by hand. Real models learn many heads across many layers. Sampling picks a token by chance. Lower temperature favors the leading candidate. It cannot establish whether an answer is true.",
                ),
            ],
        },
        Topic::Training => &Chapter {
            name: "Training phases",
            title: "Choose the right training phase",
            task: "Four teams have sent requests. Decide which stage of a language model's development addresses each one. Try each case at your own pace.",
            unlock: "Start a language model project.",
            notes: [
                (
                    "Learn broad patterns",
                    "In one common recipe, a model first learns to predict the next token from a large collection of text. This is pretraining. The text supplies targets without a person writing a separate label for every token.",
                ),
                (
                    "Shape the responses",
                    "Supervised fine-tuning can use demonstrations of desired answers. Preference training can use comparisons between answers. Reviewers may disagree, and rewarding a polished style does not guarantee accurate content.",
                ),
                (
                    "Test before serving",
                    "Evaluate on fresh cases. Look for rare failures that an average can hide. An independent test should stay separate from examples used to choose settings. Recipes differ across model families and tasks.",
                ),
            ],
        },
        Topic::Diffusion => &Chapter {
            name: "Image diffusion",
            title: "Recover the product designs",
            task: "Two designs were mixed with noise. Choose how much of the known noise pattern to subtract. Get the residual noise down to zero on both images.",
            unlock: "Reach the Image studio project.",
            notes: [
                (
                    "Learn from pictures with added noise",
                    "In one diffusion training recipe we take a clean image and mix it with random noise. We know what we added, so we can teach a model to predict the noise in images at many levels of corruption.",
                ),
                (
                    "Reverse a single step",
                    "The game shrinks the clean signal and adds a fixed noise pattern. You choose how much of that pattern to subtract. We undo the scaling automatically. The residual shows how much of the noise is still present.",
                ),
                (
                    "From noise to a new design",
                    "A generator can start with noise and repeatedly refine an image, guided by a prompt. It has to estimate each change. Our exercise reconstructs a known drawing in one step and has no trained image generator.",
                ),
            ],
        },
        Topic::Decoding => &Chapter {
            name: "Faster inference",
            title: "Which draft is worth the time?",
            task: "A small model can suggest several words for the main model to check together. Find the fastest setting for each draft model. The final reply must stay the same.",
            unlock: "Start a language project or research speculative decoding.",
            notes: [
                (
                    "Why draft ahead?",
                    "A language model can generate a reply one token at a time. In speculative decoding, a smaller model first proposes a few tokens. The main model can then check several proposals in one pass.",
                ),
                (
                    "Check the guesses in order",
                    "Our main model always picks its most likely token. Keep matching guesses up to the first mistake, correct it and discard later guesses. If all match, the main model can add a bonus token when the reply continues.",
                ),
                (
                    "Time the whole reply",
                    "This example charges 2 ms per guess and 12 ms per main model call. A bad guess wastes later work. Real timing varies. Systems that sample tokens by chance need a different rule to preserve their output probabilities.",
                ),
            ],
        },
        Topic::Openness => &Chapter {
            name: "Open source",
            title: "What will your partners receive?",
            task: "Assemble four release packages. Click a card to include it and click again to remove it. Each partner needs a different set of materials.",
            unlock: "Reach your first release decision.",
            notes: [
                (
                    "What can your partner do?",
                    "A study reports methods and results. An API lets customers send requests to your lab. Sharing weights gives others the learned numbers. To run a copy they also need suitable software, hardware and permission.",
                ),
                (
                    "What counts as open source?",
                    "We simplify the Open Source AI Definition 1.0. People can use, study, modify and share the system for any purpose. They need training and inference code, parameters and detailed information about the data.",
                ),
                (
                    "Check what can be shared",
                    "The data description should let a skilled team build an equivalent system. Some training records may be private. The game assumes appropriate permissions. A real release needs a detailed review of rights and risks.",
                ),
            ],
        },
        Topic::Structure => &Chapter {
            name: "Architectures",
            title: "What scales with context?",
            task: "Try a long prompt of 8,192 tokens. Keep at least one layer of attention while scoring fewer than 34 million token pairs.",
            unlock: "Reach the frontier model projects.",
            notes: [
                (
                    "Look back across a sequence",
                    "In full causal attention, each token can attend to itself and earlier tokens. One head scores 1 + 2 + ... + N pairs over N input tokens. The count grows roughly fourfold when length doubles.",
                ),
                (
                    "Carry a state forward",
                    "A recurrent layer can update a fixed-size state at each token. Selective state-space models can vary what they retain based on input. A hybrid can mix these layers with attention for direct access to earlier positions.",
                ),
                (
                    "Measure more than operation counts",
                    "The two counts in this exercise represent different operations. They cannot be summed to predict wall-clock speed. Hardware, memory traffic, implementation and the quality needed on the actual task all matter.",
                ),
            ],
        },
        Topic::Agents => &Chapter {
            name: "Agent reliability",
            title: "How often does the whole job work?",
            task: "Your assistant must get ten steps right. Each step succeeds 95% of the time. Add review to raise the whole job's chance to at least 85%.",
            unlock: "Reach the tool-using agent projects.",
            notes: [
                (
                    "A chain of actions",
                    "An agent may have to interpret a request, check a calendar and propose an appointment. An early error can spoil the rest of the task, even when the later steps are carried out correctly.",
                ),
                (
                    "Multiply the chances",
                    "If every step independently succeeds 95% of the time, the chance that ten all succeed is 0.95 to the tenth power, about 60%. Here a review corrects three quarters of errors at the reviewed step only.",
                ),
                (
                    "Why this is only a model",
                    "In practice errors may be linked and reviewers can also make mistakes. Review takes time and access to tools carries consequences. Test complete workflows and keep consequential actions subject to approval.",
                ),
            ],
        },
        Topic::Reliability => &Chapter {
            name: "Drafts & reruns",
            title: "One good draft or every run?",
            task: "Compare the chances on the chart. For each job, choose how many runs must succeed. Then judge the example against its rule and the timing of any approval.",
            unlock: "Reach Code assistant or Research agent.",
            notes: [
                (
                    "One good draft    /    pass@k",
                    "A developer can test k drafts and keep one that works. With independent runs at 80% success, all three drafts fail just 0.2 x 0.2 x 0.2 = 0.8% of the time. At least one works 99.2% of the time.",
                ),
                (
                    "Every run    /    pass^k",
                    "When an agent takes action, one success cannot repair another failure. At 80% per independent run, all three work 0.8 x 0.8 x 0.8 = 51.2% of the time. Check the final result and who approved each change.",
                ),
                (
                    "When attempts share a mistake",
                    "These calculations assume a fixed chance on one task. Real attempts can repeat a bad assumption. In Copies, every run repeats the first result. Test new cases and keep consequential actions under human control.",
                ),
            ],
        },
        Topic::Feedback => &Chapter {
            name: "Reply preferences",
            title: "Whose answer does the model learn?",
            task: "A helpful reply makes a claim when a source confirms it and offers to check otherwise. Edit the training examples and watch three new cases.",
            unlock: "Reach a language project.",
            notes: [
                (
                    "Learn from demonstrations",
                    "Supervised fine-tuning (SFT) learns from example replies. This tiny model learns two rates, one with a source and one without. If three of four demos give an answer, it answers 75% of the time.",
                ),
                (
                    "Learn from ranked pairs",
                    "Direct preference optimization (DPO) changes reply odds relative to the demos. Reward + RL fits scores from votes and uses reinforcement learning to balance reward against staying close to the demos. Here both have the same exact solution.",
                ),
                (
                    "Check the aim of the training",
                    "A panel may like confident promises. Panel match measures agreement with its winners. The other score tracks replies that answer with evidence or defer without it. Looking up a source changes the input without retraining.",
                ),
            ],
        },
        Topic::Evidence => &Chapter {
            name: "RSI, AGI & ASI",
            title: "How strong is the evidence?",
            task: "Three fictional teams have submitted bold claims. Act as an independent reviewer. Pick the strongest conclusion supported by each set of scores.",
            unlock: "Reach the speculative research projects.",
            notes: [
                (
                    "Recursive self-improvement (RSI)",
                    "The hypothesis is that a system could help improve its own capacity to make further improvements. A better score on a familiar test does not demonstrate a sustained cycle of progress.",
                ),
                (
                    "Artificial general intelligence (AGI)",
                    "Definitions vary. Some proposals assess both the range of tasks and the level of performance. A high average can conceal failures on entire groups of tasks. Generality and permission to act are separate questions.",
                ),
                (
                    "Artificial superintelligence (ASI)",
                    "A hypothetical system might far exceed people across many cognitive tasks. Superhuman skill at a single game supplies little evidence for this. The game's milestones are fictional and have no agreed real-world test.",
                ),
            ],
        },
    }
}

pub(super) fn application(g: &Game, topic: Topic) -> String {
    match topic {
        Topic::Spam if g.best[0] > 0 => format!(
            "Your best Inbox filter scored {}. This small exercise uses a separate set of emails.",
            g.best[0]
        ),
        Topic::Spam => {
            "The Inbox filter learns from labeled emails. Its score in your lab is simulated."
                .into()
        }
        Topic::Validation => {
            "Compare the training and validation curves in a project's progress report.".into()
        }
        Topic::Memory if g.raw() == 1 => {
            "Your PC supplies one compute unit. A bigger GPU can raise that capacity.".into()
        }
        Topic::Memory => format!(
            "Your hardware provides {} compute units before staff, outages and cloud rentals.",
            g.raw()
        ),
        Topic::Queues if !g.apis.is_empty() => format!(
            "Your services request {} CU. Today your lab can supply {} CU of that demand.",
            g.load(),
            g.served()
        ),
        Topic::Queues => {
            "Hosting an API brings daily income and competes with training for compute.".into()
        }
        Topic::Stock => {
            "Demand forecast predicts what people need. Dispatch planner chooses an action.".into()
        }
        Topic::Vision => {
            "Visual inspector adapts an existing image model to a new job on the factory line."
                .into()
        }
        Topic::Ocr => {
            "Document reader must preserve the digits that connect each order to a customer.".into()
        }
        Topic::Speech => {
            "The Speech captions project adapts an audio model. Watch for errors in names.".into()
        }
        Topic::Voice => {
            "Voice studio uses licensed voices. Include names and numbers in listening tests."
                .into()
        }
        Topic::Retrieval => {
            "Semantic search can find references for replies from your Support copilot.".into()
        }
        Topic::Tokens => {
            "The Support copilot learns to predict text. A likely reply can still be wrong.".into()
        }
        Topic::Training => {
            "Distilling a smaller copy can lower serving costs but lose useful abilities.".into()
        }
        Topic::Diffusion => {
            "For Image studio mockups, check the product design against the client's brief.".into()
        }
        Topic::Decoding => {
            "Research speculative decoding to speed up compatible text services.".into()
        }
        Topic::Openness if !g.library.repositories.is_empty() => format!(
            "Open releases    {}    /    Total downloads    {}",
            g.library.repositories.len(),
            grouped(g.library.downloads() as u64),
        ),
        Topic::Openness => {
            "Before a release, check who can run the model and who pays for serving.".into()
        }
        Topic::Structure => {
            "Adaptive hybrid offers several designs. Compare serving load and score.".into()
        }
        Topic::Agents => {
            "The Research agent needs checks on the actions it takes, as well as its replies."
                .into()
        }
        Topic::Feedback => {
            "Check whether your Support copilot gives the right advice on new questions.".into()
        }
        Topic::Reliability => {
            "Test code drafts before choosing one. Inspect each action an agent takes.".into()
        }
        Topic::Evidence => {
            "Later projects require both a high score and evidence for independent review.".into()
        }
    }
}
