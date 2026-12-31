# Lab academy

Select **Academy** in the bottom toolbar or press **7**. Pick a topic and try the experiment. Open **Field notes** to see how the idea applies to your company. The lab clock pauses, and every experiment runs offline without spending cash or research points.

You can jump directly from a project demo, a checkpoint, a training method, a memory breakdown, a benchmark or the open-source panel to a related lesson. Press Esc to return. Your draft and paused demo stay intact.

Checkmarks show solved cases. The game keeps these badges in your local preferences across play sessions and new labs. You can revisit a solved case and experiment with different settings without losing its badge. The settings themselves reset when you restart the game. Academy progress leaves your company save unchanged.

**Ready** counts topics you have reached in the campaign. You can preview any later topic with **Try this now**. The **01 - 10** and **11 - 20** buttons each remember the last topic you opened on that page. For a first visit, train the spam filter once, adjust the cutoff, then compare its training and validation curves in **Overfitting**.

## Trace an idea through time

Choose **AI history** at the top of the Academy for eight themes and 48 entries. Early threshold circuits, search, text generation and hardware each have a different history. Use **Next milestone**, jump by theme, or follow a link from a model, paper, pilot, serving or power screen. The last entry clearly marks the switch to fiction. The [history guide](history.md) links to the original research.

- **Trees & nets → Boosting → Try a sales forecast** lets you [plan stock for a shop](history.md#thresholds-learning-and-tests). Check when each input becomes available. Can the most accurate model help you on Sunday night?
- **Scale → Scaling laws → Try a scaling budget** fixes the training compute. Which model sizes exceed the token supply or the weight memory? [Work through the arithmetic](history.md#what-to-scale) before choosing a pilot for the lab.

The 20 Academy topics below have 45 challenges and 60 field notes. The two history exercises are free practice. Neither awards a badge or unlocks a contract.

## Topics 1 to 10

| Topic | What to try and what to watch for |
| --- | --- |
| Spam filter | The game fits a real logistic regression to 16 invented emails. Moving the [cutoff](https://developers.google.com/machine-learning/crash-course/classification/thresholding) changes decisions while the learned weights stay fixed. |
| Overfitting | Compare [log loss](https://developers.google.com/machine-learning/crash-course/logistic-regression/loss-regularization) on training mail and six separate examples. Choosing a checkpoint on those six makes them validation data. A final test needs fresh mail. [More on overfitting](https://developers.google.com/machine-learning/crash-course/overfitting/overfitting). |
| GPU memory | Change the weight precision and number of chats. The estimate assumes eight billion weights, 128,000 bytes of [cached context](https://huggingface.co/docs/transformers/v4.50.0/en/kv_cache) per token per chat, and 2 GB of overhead. Actual memory use and speed vary. |
| Serving queues | Follow one request from arrival to reply. The single worker takes 8 ms per batch plus 2 ms per request, with no network delay. Real [batching](https://docs.nvidia.com/deeplearning/triton-inference-server/user-guide/docs/tutorials/Conceptual_Guide/Part_2-improving_resource_utilization/README.html) depends on hardware and workload. |
| Decision models | Order stock for three different forecasts. This [policy](https://inst.eecs.berkeley.edu/~cs188/textbook/mdp/markov-decision-processes.html) maximizes average profit for one day. Waste, shortages and tomorrow's demand could change the goal. |
| Image filters | Move a [Sobel filter](https://docs.opencv.org/4.x/d2/d2c/tutorial_sobel_derivatives.html) over invented brightness samples. Its weights are fixed. A trained detector can learn many filters and reuse them through [transfer learning](https://www.tensorflow.org/tutorials/images/transfer_learning). |
| OCR labels | Change the [brightness cutoff](https://docs.opencv.org/4.x/d7/d4d/tutorial_py_thresholding.html) on two parcel labels. The reader compares seven bars at known positions with digit templates. A real [optical character recognition pipeline](https://tesseract-ocr.github.io/tessdoc/ImproveQuality.html) may also need to locate text and straighten pages. |
| Captions (STT) | Compare invented speech-to-text transcripts using [word error rate](https://huggingface.co/learn/audio-course/en/chapter5/evaluation). Choose a caption to see words added, omitted or replaced. Check the instructions again. A single missing word can reverse a request even when the overall error rate is low. No audio is processed. |
| Speech (TTS) | Prepare a licensed text-to-speech announcement. Choose how to read an abbreviation, then fit the line into a 2.4-second slot. Start the silent preview and watch which words run past the limit. Changing the speaking rate leaves the pause at the comma alone. The timeline uses invented timings and separate [rate and pause controls](https://www.w3.org/TR/speech-synthesis11/). Models such as [FastSpeech 2](https://arxiv.org/abs/2006.04558) can also use pitch and energy. |
| Open source | Pack a study, hosted service, offline copy and open release for four partners. The game simplifies the [Open Source AI Definition 1.0](https://opensource.org/ai/open-source-ai-definition). The open case assumes suitable terms, parameters, code and enough information about the data to build an equivalent system. The checklist cannot establish legal compliance. |

## Topics 11 to 20

| Topic | What to try and what to watch for |
| --- | --- |
| Semantic search | Choose current evidence or decline to cite a passage. We compute [cosine similarity](https://arxiv.org/abs/1908.10084) using two numbers assigned by hand to each text. This shows the retrieval step of [retrieval-augmented generation](https://arxiv.org/abs/2005.11401). A high score can still return an outdated policy. |
| LLM attention | Change a job title and watch the next-word probabilities. This tiny [attention](https://arxiv.org/abs/1706.03762) example uses hand-set weights and three possible outputs. |
| Training phases | Match team requests to stages of a language project. Learning from [human preferences](https://arxiv.org/abs/2203.02155) is one approach. Model families use different training recipes. |
| Image diffusion | Recover two product drawings by subtracting a known noise pattern. The game automatically restores the original signal scale. It performs one reversible calculation before displaying the pixels. A [diffusion model](https://arxiv.org/abs/2006.11239) can learn to estimate unknown noise and refine an image over many steps. |
| Faster inference | Compare [speculative decoding](https://arxiv.org/abs/2211.17192) with ordinary generation. The main model always picks its highest-scoring word. Checking a group costs 12 ms plus 2 ms per draft word. Real times depend on hardware and workload. Random sampling needs a different acceptance rule. |
| Architectures | Compare attention pairs and recurrent updates for four layers. They count different operations. Timing requires measurements on hardware. [Selective state spaces](https://arxiv.org/abs/2312.00752) illustrate one alternative. |
| Agent reliability | Try reviewing one step or all steps. This [probability model](https://www.itl.nist.gov/div898/handbook/apr/section1/apr182.htm) assumes independent errors. Review fixes 75% of mistakes at the checked step. Real errors can be linked. |
| RSI, AGI & ASI | Review fictional claims about recursive self-improvement, artificial general intelligence and artificial superintelligence. The game's targets are invented. Researchers have proposed [different ways to assess generality](https://arxiv.org/abs/2311.02462). |
| Drafts & reruns | Adjust the chance of success and the number of attempts. [HumanEval](https://arxiv.org/abs/2107.03374) counts a task solved if at least one of k drafts works (pass@k). [τ-bench](https://arxiv.org/abs/2406.12045) also measures whether every run works (pass^k). Judge a code draft, a refund and a visit. Inspect when the customer gave permission. |
| Reply preferences | [Fit two reply probabilities](#how-reply-preferences-work), choose which answers win a vote, then test a fresh warranty question with and without a source. |

With three independent trials at 80% success, the chance of at least one success is 99.2%. The chance of three successes is 51.2%. Click **Copies** to reuse the same outcome each time. Both chances become 80%. Real errors can also be partly linked. The three example logs stay fixed when you change the chart. **Reset** clears your choices and keeps earned badges.

## How reply preferences work

Run the help desk with two possible replies. State the claim or offer to check. The model sees one feature, whether a source confirms the claim. It fits an answer probability for each of the two conditions. The wording helps you judge the examples. The model itself cannot read text.

1. **Teach.** In **Demos** the highlighted reply appears in three of four examples for each condition. Click the other reply to swap the counts. Supervised fine-tuning fits the observed answer rates. Switch to **DPO** and choose how four reviewers rank each pair. The highlighted winner gets three votes. Switching methods keeps your demo choices and rankings separate.
2. **Bias.** Try a review panel that always prefers a definite answer. Use **Reward + RL** and keep lookup off. Going from **Mild** to **Strong** raises agreement with this panel from 70.0% to 85.7%. Good choices on the three new cases drop from 63.3% to 48.8%. A score that is easy to measure can diverge from what the user needs. [Gao and colleagues studied this problem with learned rewards](https://arxiv.org/abs/2210.10760).
3. **Lookup.** Prefer an answer when a source confirms it and offer to check otherwise. Turn on **Look up warranty**. The new passage supports the warranty claim. The free delivery claim still has no source. This simplified [retrieval](https://arxiv.org/abs/2005.11401) changes the input at answer time. Neither of the two learned rates changes.

**Panel match** is the expected chance of following the majority on the two training questions, weighted equally. **Demo match** uses the most frequent demonstration instead. **Good choices** averages the probability of making a supported claim or deferring an unsupported one over three new questions. The differences in points compare each score with the supervised model under the same votes and lookup setting. These questions become validation examples once you tune against them. Reserve fresh questions for a final test. Each challenge keeps its own controls. **Reset** restores the current challenge and keeps your badges.

### Check the numbers

[InstructGPT](https://arxiv.org/abs/2203.02155) used demonstrations, a reward model trained on comparisons and reinforcement learning (RL). [Direct preference optimization (DPO)](https://arxiv.org/abs/2305.18290) changes the reply probabilities directly using comparisons and a reference model. The academy uses the demonstration fit as that reference.

- **DPO** multiplies the winning reply's odds relative to the demos by 3 on Mild and 9 on Strong. Odds of 3 to 1 become 9 to 1 on Mild, a 90% probability.
- **Reward + RL** fits a score difference from the votes. Three wins to one loss give the winner a lead of `ln(3)`, about 1.10. The model maximizes expected reward with a penalty for moving away from the demo probabilities. Halving the penalty from Mild to Strong makes votes count more.

In this two-reply example both methods have an exact solution. If the demo odds of answering are `a` and the ratio of answer votes to check votes is `v`, the fitted answer odds are `a × v^(1/β)`. The penalty weight β is 1 on Mild and 0.5 on Strong. Convert odds `o` to probability with `o / (1 + o)`. This exercise solves a single decision exactly. Real models share parameters across prompts, can generate many replies and use approximate training procedures. The two methods can produce different results in practice.

The email and reply experiments fit small models. The company simulation uses game rules for project scores, hardware prices and service income. The optional links above open external reading.
