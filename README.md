# Frontier Lab

**An isometric AI lab tycoon game for Windows, macOS and Linux** · Version 0.4 · Single player · Offline · Built in Rust

You have **$4,200, one founder and a desktop PC**. Postbird wants to catch spam without losing receipts. You can sell the finished filter for cash or run it as a service. Host it and the first customer starts competing with your next training run for time on the same graphics card.

That choice grows with the company. Build a team, write papers before a rival lab, fit GPUs into your office and decide which models are worth running for customers. The guided campaign takes you from a classifier to fictional frontier trials. After the last trial, the lab stays open for an ongoing service business.

![Day one in the loft. Pip offers a beginner tour beside the founder's desk, with the lab's cash and compute visible above.](docs/loft.png)

[Play](#play) · [First three clients](#your-first-three-clients) · [Project map](#project-map) · [Training](#training-a-model) · [Research](#research-and-experiments) · [Team](#people-and-parallel-work) · [Hardware](#hardware-and-memory) · [Releases](#releasing-a-model) · [Serving](#running-live-services) · [Setbacks](#money-and-setbacks) · [Endgame](#frontier-trials-and-endgame) · [Academy](#learn-as-you-play) · [Controls](#controls-and-saves) · [Build](#build-from-source)

## Play

**From a source checkout**, install [Rust and SDL2](#build-from-source), open a terminal in the directory containing `Cargo.toml` and run

```sh
cargo run --release --locked
```

**From a packaged desktop build**, extract the entire archive. Keep its library files alongside the game. GitHub's **Code → Download ZIP** gives you the source and finished artwork. For an executable, see [Desktop packages](#desktop-packages).

| Platform | Launch after extracting the matching build |
| --- | --- |
| Windows x64 | Open `windows/frontier-lab.exe` alongside `SDL2.dll`. |
| macOS, Intel or Apple silicon | Open `macos/Frontier Lab.app`. See [packaging notes](docs/distribution.md) for signing status. |
| Linux x86-64 | Run `./linux/frontier-lab`. The bundled build includes SDL2. The `-system` build uses the machine's SDL2 installation. |

On a fresh installation, the game opens in borderless fullscreen. Press **F11** for a resizable window. Use **Esc** for sound effects, reduced motion or the beginner tour. The interface uses a 1440 × 810 canvas. A display area of at least 1280 × 720 makes small labels easier to read.

Everything runs locally. You can play without an AI account, a cloud subscription, a training GPU or any customer data. The machines, rental charges, salaries and model releases in the simulation use game currency.

## Your first three clients

Choose **Start beginner tour** to meet Pip. Click the company name to customize the lab. To follow your own plan, choose **End tour**. You can pick up where you left off with **Esc → Resume beginner tour**. The clock stops while you inspect panels or deal with a decision.

1. **Filter Postbird's inbox.** Open **Projects → Inbox filter → Compare runs**. Try **Curated** data and **Standard** training. Start the job and use **Inspect training** to follow it. At review, a legitimate receipt lands in the spam folder. Choose **Retune threshold** to spend $90 on a better cutoff. License the passing filter to fund the second job.
2. **Forecast demand.** Choose **Demand forecast**. This time a holiday spike is the problem. Compare the score with the target before buying more sales history. To see why the date of each observation matters, open the demo and choose **Try sales forecast**. License the result if you want to keep the desktop free.
3. **Choose a direction.** In **Research**, write and publish **Decision policies** for Dispatch planner, or **Transfer learning** for Visual inspector. Hire a second person with Data skills. In **Compute → Fit GPUs**, the free socket can take a Studio 12. This gives the lab the three installed compute units needed for either job. Pick the matching project and check that the team qualifies. Try hosting it if the daily income leaves capacity for the next run.

### Why the most expensive plan can lose money

These are the four day-one quotes for the Inbox filter with the original PC, the founder working alone and a funded review. They assume no other purchases, jobs or incidents.

| Data | Training | Setup | Release | Score | License payment | Net gain |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Basic | Standard | $180 | Day 11 | 74 | $1,887 | $1,397 |
| Basic | Extended | $252 | Day 14 | 76 | $1,923 | $1,295 |
| Curated | Standard | $261 | Day 12 | 80 | $1,996 | **$1,403** |
| Curated | Extended | $333 | Day 15 | 81 | $2,014 | $1,283 |

The curated standard run costs $261 to start, $242 for eleven days of rent and power, and $90 at review. You need **$593 before the client pays**. After licensing, the lab has **$5,603**. The longer curated run earns just $18 more on the license while adding $138 of costs. On a harder brief, that extra score point might be the one that secures approval.

![The four plans compared with the same staff and hardware. The board lists delivery day, score, costs and earnings.](docs/compare.png)

### Reading the lab

| Readout | What it tells you | What to do with it |
| --- | --- | --- |
| Cash and daily balance | How much money you have and how quickly it changes. | Open **Finances** before a hire, move or long training job. Keep enough to cover reviews before payday. |
| Reputation | Customer confidence on a scale from 0 to 100. At 40, API customers pay the normal rate. | Click the [reputation star](docs/reputation.png) to see recent gains and losses. Reputation affects API income and community downloads. License fees are separate. |
| Compute units (CU) | The lab's processing capacity. The activity panel splits it into training, serving and free capacity. | Check the installed CU on a brief, then check what is left when your existing customers are busy. |
| Research points (RP) | The budget for your own methods papers. | Decide whether to write now or wait for a rival's free paper. |
| Day and speed | Business time, including payroll, release deadlines and rival discoveries. | Pause with **Space**. Speed up for a clear stretch, then check back at the next decision. |

## Project map

Open **Projects → Model map**, choose a destination and **Pin as goal**. The map suggests one route from what you already know. You can change direction, complete extra commissions or keep a second team on a different branch. There are 24 minimal portfolios through the campaign. The shortest uses ten different projects.

![The model map shows a suggested ten-project route to the pinned ASI candidate.](docs/map.png)

A new product can require a **previous result**, a **method** your lab has studied and a **pilot** showing the design works. These are different checks. For example, the Support copilot needs a text or retrieval project and the Transformers paper. It also needs experiments before the first full run.

The tables show the minimum people on the job, installed CU and client target. A target like **92 + 72** means score 92 **and** assurance 72. It is possible to have enough people and still need a specialist, more GPU memory or a prerequisite paper. The board identifies the next unmet requirement.

### Basics

| Brief | Project experience | Method | People | CU | Target |
| --- | --- | --- | ---: | ---: | ---: |
| Inbox filter | None | None | 1 | 1 | 70 |
| Demand forecast | None | None | 1 | 1 | 73 |
| Dispatch planner | Demand forecast | Decision policies | 2 | 3 | 75 |
| Visual inspector | None | Transfer learning | 2 | 3 | 76 |
| Document reader | None | Transfer learning | 2 | 4 | 77 |
| Speech captions | None | Transfer learning | 2 | 6 | 78 |

Forecasting predicts demand. Dispatch chooses an action that also affects the next pickup. The visual inspector classifies an image, while the document reader uses optical character recognition (OCR) to recover text and layout. Speech captions turn speech into text (STT).

### Applied

| Brief | Project experience | Method | People | CU | Target |
| --- | --- | --- | ---: | ---: | ---: |
| Voice studio | None | Transfer learning | 2 | 8 | 80 |
| Semantic search | Inbox filter or Document reader | Transformers | 2 | 8 | 79 |
| Support copilot | Inbox filter or Semantic search | Transformers | 3 | 10 | 80 |
| Code assistant | Support copilot | Transformers | 4 | 19 | 82 |
| Image studio | Visual inspector and either Support copilot or Semantic search | Transformers | 4 | 20 | 83 |
| Scene narrator | Visual inspector and Support copilot | Transformers | 5 | 34 | 85 |

Voice studio goes from text to speech (TTS). Search retrieves relevant passages. The copilot learns to answer customers, and the code assistant proposes changes you can test. Image studio generates pictures. Scene narrator must describe what actually happened, including the order of events.

### Frontier

| Brief | Project experience | Method | People | CU | Target |
| --- | --- | --- | ---: | ---: | ---: |
| Frontier model | Code assistant or Scene narrator | Expert routing | 6 | 64 | 90 |
| Adaptive hybrid | Semantic search, Support copilot or Speech captions | Mixed precision and Novel architectures | 6 | 90 | 91 |
| Research agent | One backbone and one of the routes below | Tool agents | 7 | 140 | 92 + 72 |
| RSI trial | Research agent | Red teaming and Bounded RSI | 7 | 220 | 94 + 84 |
| AGI candidate | RSI trial and the breadth checks below | Monitoring and AGI evaluation | 8 | 350 | 96 + 92 |
| ASI candidate | AGI candidate | ASI evaluation | 8 | 750 | 98 + 97 |

For **Research agent**, choose Frontier model or Adaptive hybrid as the language backbone. Then bring either a Code assistant, or both Dispatch planner and Semantic search. A lab specializing in dispatch and search can combine experience choosing actions with experience retrieving evidence.

For **AGI candidate**, the sponsor also wants a vision or OCR result, a speech or voice result, and one of Scene narrator, Image studio or Code assistant. The [field guide](docs/field-guide.md#how-do-pilots-work) lists the experiments and useful prior experience for each advanced project.

## Training a model

Open a brief and click **Watch demo**. The [Model lab](docs/model-lab.png) shows a worked example and an architecture diagram. Pause, scrub through the animation or try another design. **Use this design** applies a preview to your plan. You can inspect memory and shop for hardware before committing.

| Phase | What the team does | What to watch |
| --- | --- | --- |
| Prepare data | Check labels, remove duplicates and separate examples for training and testing. | Better labels cost money. Repeating noisy examples can reinforce mistakes. |
| Fit or pretrain | Fit a small predictor or learn reusable patterns from a large corpus. | GPU capacity, memory and overlap with other jobs matter most here. |
| Fine-tune | Adapt the model with examples of the client's task. Transfer projects can start from existing weights. | Compare full tuning with an adapter and the task-specific method. |
| Align | Use feedback on candidate outputs to shape behaviour. | Reviewer time, the quality of the feedback and the effect on assurance. |
| Evaluate | Check fresh examples, compare interventions and decide which result to keep. | A high average can hide a failure on the cases the client values most. |
| Release | Choose what to deliver, publish or operate. | Passing earns project experience. Future customers may care about a different measure. |

Only the relevant phases run. The filter fits a classifier directly. Voice studio adapts a model. The Support copilot goes through the longer language-model process.

**Data and time.** Use **Compare runs** whenever a deadline, team or machine changes. On some tasks an extended fit on basic examples lowers validation performance. At review, an earlier checkpoint can be useful. On Dispatch planner, more route replays can be worth more than manually checking the same labels.

**Methods.** [Training](docs/methods.png) compares recipes for the chosen brief. Low-rank adaptation (LoRA) trains a small update to an existing model. It can reduce tuning costs while leaving the base weights in memory for inference. Other approaches spend more effort on hard retrieval examples, code tests or ranked answers.

**Checkpoints.** At some [training decisions](docs/checkpoint.png) you can distil a smaller student. It takes extra work, loses three score points and roughly halves serving load. Check the projected approval paths before accepting it. The smaller version may still need substantial memory on each GPU.

## Research and experiments

### Write the paper or wait

The lab can learn 23 methods. In **Research**, choose a [paper](docs/paper.png), spend RP and assign one to three available authors. Extra authors can save days, but they leave client work until the draft is ready. **Publish the draft** to unlock the method.

Northline, a rival lab, publishes on a schedule. Set a reminder if you want to use the time elsewhere. Once its paper is public, you can read it for free if you know its prerequisite. Writing first can add **12% to a linked project's first passing delivery** through 45 days after the rival paper date. Multiple paper bonuses on one delivery do not stack.

Northline also competes to deliver working models. This is a separate race. A first verified result earns recognition. If Northline wins, reusing its tests cuts your review and audit costs for that project by 15%.

### Test an idea before the full run

Ten advanced projects contain **40 pilot studies**. If the board says **Prove the design in R&D**, select **Run experiments**.

1. Read the two measures on the left. The Support copilot needs both coverage of customer questions and answers grounded in the manuals.
2. Choose one of three tests. Hover for a preview and click to select. Check the price on the launch button. On a design study, check the estimated requirements of the eventual full model too.
3. Assign one or two people. Meeting the suggested specialist rank adds a point to each measure on a regular study. Use local compute or rent the pilot hardware. In either case the staff are busy.
4. Run the experiment. Each measured gain can differ by one point from the estimate. Read the notebook and use the result to choose the next study. The lab retains this evidence if a full run fails.
5. If either measure falls short, retest on fresh cases. Corrective gains are exact. A validated design adds three score points when you use it on the full run.

![A Research agent pilot. Read-only search is selected while the pointer previews the Sandbox suite. The launch button keeps the selected price.](docs/pilot-hover.png)

**Try two different scaling decisions.** On the second Support study, **Try a scaling budget** compares model sizes at fixed training work. On the first Frontier study, **Try dense baseline** opens the same exercise. Compare it with [expert routing](docs/expert-routing.png), where only a subset of a model's experts run on each token but all their weights need storage.

### Put your own models to work

After a passing Code assistant or Research agent, open [Lab tools](docs/lab-tools.png) on a project or experiment. The setting applies to future pilots and new training jobs. A running team keeps its original tool.

| Choice | Private inference fee | Useful for |
| --- | ---: | --- |
| Manual | None | Independent replication, short evaluations and practice |
| Code assistant | 6% | Data scripts, engineering and some post-training tasks |
| Research agent | 14% | Bounded comparisons, sandbox runs and some post-training tasks |

The percentage applies to the setup or pilot price. Compare days saved against both the fee and the practice a junior employee would earn. Generated tests need review. A short evaluation can even take longer. GPU fitting, final testing and independent audits keep their own schedules.

Watch the [research agent demo](docs/agent.png). When the library denies access to private logs, the agent has to find an allowed source, read the result and cite it. Different designs put different checks between a proposed action and the tool that performs it.

## People and parallel work

Open **Team**, pick a role and compare the [applicants](docs/roster.png). An apprentice keeps today's payroll small. A senior hire might make the next job possible immediately. Read the forecast balance **after hiring** and check how long the next payment is likely to take.

| Skill | Contribution |
| --- | --- |
| Leadership | The founder speeds each stage of their own project and contributes to score and assurance. |
| Data | Faster preparation and evaluation, better scores and protection against some label errors. |
| ML | Faster fitting and better model quality. |
| Safety | Faster alignment and evaluation, stronger assurance and earlier warning of incidents. |
| Systems | More effective local compute, protection against cooling faults and help with assurance. |

Each skill goes up to rank four. Requirements count the ranks on the **assigned team**. Two people with one ML rank each can satisfy a rank-two ML requirement. You still need all the people the brief calls for. Work builds experience for up to twelve days per assignment. A course takes someone out of the office on full pay for five days, or three with a study library.

**Try two jobs at once.** With two people available, plan an Inbox filter, choose **Assign team**, keep just the founder and launch. Open **Projects** again. Give the second person the forecast or a paper. Check [the schedule](docs/schedule.png) to see when each person returns. The lab can run up to four distinct models, three papers and one pilot at once if the people and hardware are available.

Concurrent fits split compute. Even if two jobs fit separately, their combined memory use can cause swapping. The board warns when adding work would make a current project late. If you combine the two forecasts by hand, count each day's shared overhead once.

<details>
<summary>Pay negotiations, founder travel and specialist assignments</summary>

- Hires can request raises after gaining 2, 5, 8 and 11 ranks. Match the request, sponsor a course plus half the raise, or let the person leave. At the first review a $450 course saves $6 a day compared with the full raise. Recovering that cost takes 75 days. A former employee can reapply after 30 days.
- After your first success, the founder can spend four days and $320 on a conference for nine reputation and one RP. After three different passes, a two-day interview can earn five reputation. Check who will keep the projects moving during the trip.
- After three different passes, send one specialist at a time on a side project. A label audit improves curated runs, kernel profiling speeds fitting, safety preflight improves oversight and a failover drill helps protect capacity. The benefits last 20 days. Sending your only Systems engineer away can cause an immediate service shortage.

</details>

## Hardware and memory

Your first desktop has two GPU sockets and a 350 W budget for cards. The original Pico 6 draws 110 W. Add a Studio 12 and the system uses 285 W, supplies 3 CU and has 18 GB across its cards. **The largest single card still holds 12 GB.** Adding a Pro 24 alongside the Pico would require 390 W. Replace a card or move to a tower with three sockets and 750 W.

Open [Model size](docs/memory.png) before buying. **CU** measures processing capacity in the simulation. **VRAM** is the GPU memory available for weights, working data and temporary results. Training also needs room for gradients and optimizer state. Serving can need a growing cache for each conversation.

**Example.** The standard Document reader has 110 million parameters. Full tuning needs 440 MB of weights, 1.32 GB for gradients and optimizer state, and 9.8 GB of workspace. The resulting **11.56 GB** fits on a Studio 12, but this customer also requires **4 installed CU**. The upgraded starter PC still needs more compute. Serving that model takes only 2.66 GB in this example.

| Office | People including founder | Machine slots | Rack power and cooling |
| --- | ---: | ---: | --- |
| Loft studio | 2 | 2 | Desktops and towers only |
| Research floor | 4 | 4 | 8, 16 or 24 kW |
| Frontier campus | 8 | 6 | 32, 64, 128 or 360 kW |

Use **Build** to move, add facilities and [arrange the office](docs/floor-plan.png). After the first move, **Tab** switches to the [server room](docs/server-room.png). A basic training rack holds four 24 GB GPUs and draws 2 kW. Leave headroom for the next machine.

- **Plan a purchase.** From Model size, choose **Shop hardware**. Hover over a machine or GPU to preview the result. A trade-in credits half the old unit's list price. The market changes every 12 days, with quotes between 78% and 132% of list.
- **Distribute the work.** Parallel training can split state within a machine. Fast interconnects help across machines. Each device still needs its workspace. System RAM can cover some overflow at a speed penalty. Larger jobs can exceed that limit.
- **Handle a temporary peak.** A seven-day cloud rental locks the daily rate. Return it early to stop future bills. It adds throughput while active. It cannot satisfy a client's installed-CU requirement or enlarge an individual GPU in the office.

## Releasing a model

At **Release**, inspect the score, any assurance requirement and the income from each available option. The lab remembers passing versions. Retrying a familiar job is a way to raise cash, although repeat fees decline and recent releases can compete with one another.

| Route | Immediate return | What happens next |
| --- | --- | --- |
| License | Full quoted license fee | Free the hardware for another job. |
| Host an API | 25% of the license fee | Earn usage income as customers send requests. Keep enough compute and memory available. |
| Publish results | 60% of the fee and two extra RP | Share a study while keeping the model private. Each distinct study cuts review and audit costs by three percentage points, up to 24%. |
| Open source | A grant worth 58% of the fee, three extra RP and six extra reputation | Release weights, code and supporting material permanently in the simulated community. |

Publishing results is available once per passing project except Inbox filter. A **methods paper** in Research unlocks a capability. A **project study** earns a discount. An [open-source release](docs/open-source.png) gives others the model itself.

For each distinct open model, its family gains five percentage points of fitting speed, up to 20%. Reaching 500 downloads earns an RP for that project. Customers can now self-host, cutting your API income on that brief by 15%. You can also open an approved version later through **Projects → Model library** for a fee. The game simulates the releases and downloads locally.

## Running live services

Inference means using a trained model to answer a request. The lab can host up to eight different models. Hosting a fresh version replaces that model's previous endpoint. In **Serving**, a model's quality, age, price and settings affect demand and revenue. Budget pricing attracts more requests. Premium pricing reduces demand and puts greater weight on response time.

**How a training job can break a service.** Suppose the lab has 8 CU and customers need 5. With one fitting job and the default reserve, all five customer units can be served and three go to training. Reserve half for training and only four of the five customer units fit. That earns 80% of potential API income and costs one reputation point for each day of shortage.

Select **Serving → Tune → Test combinations**. The blue dot represents the live setup. The gold square shows your proposed configuration. Further left means a shorter wait for the first response. Higher means more work completed per second. The clock stays paused. Use **Undo** or **Reset to live** while experimenting. Only **Apply setup** changes the service.

![Testing a proposed deployment against the live setup. The shaded goal combines a maximum response time with a minimum throughput.](docs/inference-trial.png)

| Optimization | What to compare |
| --- | --- |
| Quantization | An 8-bit deployment can halve load but reduces deployed score by four points. Check the contract before applying. |
| Fused kernels and graph compilation | Reduce repeated work and memory transfers. Look for workloads with consistent input shapes. |
| Dynamic batching | More work per second can mean a longer wait for the first reply. |
| KV cache and paging | Reuse earlier token computations, then allocate the growing cache in smaller blocks. Watch memory per GPU. |
| Speculative decoding | A small model drafts tokens for a larger model to check. Frequent rejections can waste the saved work. |
| Tensor parallelism and edge replicas | Split computation or serve closer to customers. Both can increase demand for hardware. |

For example, **Code assistant** on a standard full-size deployment starts at 9 CU, 38 tokens per second and 330 ms to first response. Dynamic batching changes that to 6 CU, 57 tokens per second and 412 ms. Would you accept a slower first reply to free three CU for another client?

Each product has an optional [benchmark award](docs/benchmarks.png). Meet its live requirements for five consecutive days. The deployed version matters, so check what compression or distillation did to its score.

## Money and setbacks

Check **Finances** before committing to a long run. The daily balance includes API income, rent, power, salaries, rentals and interest. A license payment arrives at release. **Cash needed** is the projected amount to get there under the displayed assumptions. **Net from now** at a checkpoint leaves out money already spent.

| Problem | First thing to check |
| --- | --- |
| Almost out of cash | Try a short repeat license, return rented GPUs or defer an upgrade. The loft's $4,000 bridge loan costs $40 per day until repaid. Running out again while in debt can close the lab. |
| A cooling fault is approaching | Four active Systems ranks can avert it. Otherwise weigh the repair against six days at half local capacity. Cloud capacity keeps working. |
| Labels got mixed up | Curated data and four Data ranks on the assigned team can catch this incident. Compare the revised score with the target before paying. |
| Customers are losing service | Check concurrent fits, the training reserve and older endpoints. A stale service can still tie up compute. Tune, refresh or retire it. |
| A brief is still locked | Check experience, prerequisite papers, pilot results, assigned skill ranks, headcount, installed CU and memory in that order. |
| The office looks idle | Return to the lab, finish any required decision, check the staff schedule and press **Space** if paused. |

Safety staff and Monitoring give earlier warning of incidents. The [field guide](docs/field-guide.md) has worked examples for tight budgets, service outages and competing training jobs.

## Frontier trials and endgame

A Research agent needs both **score**, how well the system does the job, and **assurance**, how much confidence the sponsor has in the testing and oversight. A review can raise one and lower the other. The final three projects also require an independent audit.

**Read the approval paths before committing.** One passing path out of eight means one sequence of choices can work with the projected starting scores. It is a decision tree. If none work, choose **Ask the team for a hint**, then [compare the alternatives](docs/compare-asi.png). **Needs audit** includes extra time and a fee. **Report only** means this setup falls short. On an unapproved assurance project, a private report recovers 90% of setup, funded reviews and audits. You absorb the operating costs and the next milestone stays locked.

<details>
<summary>What the three fictional sponsors ask you to prove</summary>

| Trial | Question | Example decision |
| --- | --- | --- |
| Recursive self-improvement (RSI) | Can a proposed change help the next research cycle under the same budget? | Choose [Critic pair](docs/linked-study.png), then remove a critic in [Ablation runs](docs/linked-result.png) to isolate its contribution. |
| Artificial general intelligence (AGI) | Does the candidate transfer to unfamiliar work across domains? | Trade breadth against evidence that the method adapts when the rules change. |
| Artificial superintelligence (ASI) | How would a council judge claims beyond one assessor's expertise? | Compare independent checks, shared blind spots and [the cost of searching for better answers](docs/council.png). |

These are invented contracts and game scores. The [research guide](docs/history.md#where-the-evidence-ends) explains where published evidence ends and the speculative storyline begins.

</details>

### After the campaign

The first approved ASI release opens rotating **60-day service contracts** for twelve clients. Earlier services can lose demand more quickly. Read the requested architecture, deployment format, quality, response time and throughput before starting a replacement. The [project board](docs/contract-plan.png) shows both the license date and the earliest qualifying service launch.

A qualifying day requires the requested service to be fresh and the lab to have enough capacity for **every active endpoint**. Freshness lasts 60 days after hosting. Paired orders need both services fresh together. Qualifying days accumulate, so an outage costs a day without erasing previous work. Use **Advance to next alert** when available to skip quiet periods. The daily simulation keeps running, including bills and equipment rentals.

Earn bronze, silver and gold at **12, 24 and 36 lifetime wins**. The lab stays playable after gold. Four [optional challenges](docs/challenges.png) reward different ways to play.

| Challenge | Goal |
| --- | --- |
| Frontier sprint | Pass the ASI trial by day 750. |
| Focused lab | Make ASI your tenth distinct passing project. Repeating a project is allowed. |
| Open science | Beat Northline to ten models, open all eighteen and clear your debt by day 1,100. |
| Launch week | Deliver three different passing models and publish two original methods papers within seven days. |

![The frontier campus has eight workstations and room for a full team.](docs/campus.png)

## Learn as you play

Press **7** to open the [Lab academy](docs/academy.md). Its **20 topics, 45 challenges and 60 field notes** are optional. Preview a later topic with **Try this now**. The clock stays paused, exercises cost nothing and completed badges carry across labs.

| Try this | What you can see |
| --- | --- |
| [Train the spam filter](docs/lesson.png) | Change the threshold after training. The probabilities stay the same while different messages get blocked. |
| [Compare sales forecasts](docs/backtest.png) | Fit two small trees on three weeks of sales. Test on week four, then try an [unavailable future input](docs/leakage.png) and see why its attractive score is misleading. |
| [Correct a caption](docs/captions.png) or [adjust a voice](docs/voice.png) | Compare transcripts, choose whether “Dr.” means Doctor or Drive, then watch the silent timing preview. |
| [Size a language model](docs/scaling.png) | Spend the same training compute on three different model sizes. See which one fits the available tokens and weight memory. |
| Test an agent in **Drafts & reruns** | Compare finding one success in several attempts with succeeding every time. Think about who can tell whether an attempt worked. |

**Academy → AI history** has [48 short entries](docs/origins.png) grouped by theme. Follow the links from a project, paper or pilot to the experiments behind it. [How the lab got here](docs/history.md) traces statistical learning, planning, neural networks, hardware, generative models and tool-using agents back to the original research. The project map represents experience a company can acquire in different orders. It compresses many parallel strands of history into one career.

The email, forecasting and reply-preference exercises fit tiny models locally using invented data. The campaign simulates the training curves, hardware, money, scores, customer traffic and downloads. Its timings and memory figures illustrate trade-offs and are specific to the game.

## Controls and saves

| Input | Action |
| --- | --- |
| Left click | Interact with a person, machine, trophy, panel or the company name. Hover over alternatives to inspect a preview. |
| Space | Pause or resume at 1× in the office. In a demo, pause or play the animation. One day takes two seconds at 1×. The clock also offers 3× and 8×. |
| Tab | Switch between the office and server room after the first move. |
| 1 · 2 · 3 · 4 | Projects · Team · Compute · Research |
| 5 · 6 · 7 · 8 | Serving · Finances · Academy · Build |
| Esc or right click | Go back or open the [menu](docs/menu.png). You can save, quit or change settings during a required decision. |
| F1 · F2 | Help · [Saved labs](docs/saves.png) |
| S · M · F11 | Save · Toggle sound effects · Switch fullscreen and windowed mode |

There are three save slots. Use **F2** to start a second company or branch a strategy. Switching saves the current lab. Autosaves also cover important decisions, checkpoints, every five days and exit. The game reopens paused. Finish a draft before quitting if you want to keep a particular unlaunched proposal. Settings and Academy badges are shared across slots.

| System | Default save directory |
| --- | --- |
| Linux | `$XDG_DATA_HOME/FrontierLab` or `~/.local/share/FrontierLab` |
| macOS | `~/Library/Application Support/FrontierLab` |
| Windows | `%APPDATA%\FrontierLab` |

The files are `lab.json`, `lab-2.json`, `lab-3.json` and `preferences.json`. Set `FRONTIER_LAB_HOME` to use another directory. Version 0.4 reads save formats 1 to 3 and writes format 4. Back up the folder before upgrading if you may want to return to an older game version.

<details>
<summary>Restore a save after a sync conflict</summary>

If another program replaces a save during play, the game preserves the incoming file and moves your session to a free slot. When all three are occupied it writes a separate `recovery-*.json`.

1. Close the game and back up the **whole save folder**.
2. Move `lab-3.json` somewhere safe. Copy the recovery file into its place with the name `lab-3.json`.
3. Start the game and open slot 3 with **F2**.

If a newer save blocks startup, back up the folder and move the file named in the startup message to a safe place. Restore the recovery copy under that exact filename to recover the active slot directly. See [save handling](docs/distribution.md#saves-and-conflict-recovery).

</details>

## Build from source

Install [stable Rust and Cargo](https://rustup.rs/), a native compiler toolchain and the SDL2 development files for the platform. Clone this repository or extract its source ZIP. Run the commands below in the folder containing `Cargo.toml`. The build embeds the artwork and font masks. Blender, Python and a running Steam client are optional for development.

<details open>
<summary>Linux</summary>

On Debian or Ubuntu, with Rust installed, run

```sh
sudo apt-get install build-essential libsdl2-dev
cargo run --release --locked
```

On other distributions use the equivalent SDL2 headers and linker library. The executable is `target/release/frontier-lab`.

</details>

<details>
<summary>macOS</summary>

Install the Xcode command line tools and Homebrew. Then run

```sh
brew install sdl2
export SDL2_LIB_DIR="$(brew --prefix sdl2)/lib"
cargo run --release --locked
```

A local Cargo build targets the current architecture. The desktop workflow also assembles a universal application bundle.

</details>

<details>
<summary>Windows x64</summary>

Use Rust's MSVC toolchain and the Visual Studio C++ build tools. Download the [SDL2 VC development package](https://github.com/libsdl-org/SDL/releases/tag/release-2.32.10) and extract it. In PowerShell set the path to the x64 directory containing `SDL2.lib` and `SDL2.dll`. Change the example path to match the extraction folder.

```powershell
$env:SDL2_LIB_DIR = 'C:\Libraries\SDL2-2.32.10\lib\x64'
$env:Path = "$env:SDL2_LIB_DIR;$env:Path"
cargo run --release --locked
```

To launch the resulting executable outside that terminal, keep `SDL2.dll` next to `target\release\frontier-lab.exe`.

</details>

### Desktop packages

The [Desktop builds workflow](.github/workflows/desktop.yml) can build the three native desktop packages. It runs on pull requests, version tags beginning with `v` and manual dispatch. In a repository with Actions enabled, open **Actions → Desktop builds → Run workflow**. A successful run provides platform archives and a source ZIP as workflow artifacts.

Linux x86-64 is the platform tested locally for this version. Windows and macOS require native validation. See [desktop builds and Steam staging](docs/distribution.md) for packaging, signing, runtime checks and local SteamPipe previews.

## Development

| Where to look | Responsibility |
| --- | --- |
| [catalog](src/catalog.rs), [campaign](src/campaign.rs), [routes](src/routes.rs) | Client briefs, methods, progression rules and alternative paths |
| [simulation](src/sim.rs), [work](src/work.rs), [careers](src/careers.rs), [papers](src/papers.rs) | The business clock, staffing, learning and research |
| [development](src/development), [training](src/training) | Pilot studies, private lab tools, approval decisions and forecasts |
| [infrastructure](src/infrastructure.rs), [memory](src/memory.rs), [serving](src/serving.rs) | Hardware, GPU fit, deployment and customer load |
| [scene](src/scene.rs), [UI](src/ui), [platform](src/platform.rs) | Isometric office, panels, native input, display and audio |
| [lessons](src/lesson), [history](src/ui/origins) | Offline experiments, historical entries and interactive examples |
| [tests](tests), [click-through campaign](src/playtest.rs) | Simulation, balance, migration and navigation checks |

Run the regular checks with Rust's rustfmt and Clippy components installed.

```sh
cargo fmt --all -- --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
```

On Linux with SDL2, use the following for the extended checks and a headless launch. The extended suite writes its screenshot gallery into the temporary directory.

```sh
SDL_VIDEODRIVER=dummy SDL_AUDIODRIVER=dummy cargo test --locked -- --include-ignored
SDL_VIDEODRIVER=dummy SDL_AUDIODRIVER=dummy cargo run --release --locked -- --smoke
```

To record a silent, scripted playthrough with FFmpeg and libx264, run the following command from a POSIX shell. The footage jumps between milestones and includes the ending. The screenshots in this guide use staged game states.

```sh
FRONTIER_RECORD=target/preview.mp4 cargo test --release --locked --bin frontier-lab playtest::showcase::record -- --ignored --nocapture
```

### Further reading

- [Field guide](docs/field-guide.md) covers budgets, hiring, training recipes, memory calculations, incident response and worked service contracts.
- [Lab academy](docs/academy.md) explains the experiments and the assumptions behind each one.
- [How the lab got here](docs/history.md) connects the gameplay to papers, systems and primary sources.
- [Design and balance review](docs/design-review.md) documents automated campaigns, UI checks, performance measurements and remaining playtest questions.
- [Art and animation](docs/art.md) shows how to reproduce the isometric assets and rebuild the sprite data. The game's text uses rasterized Adwaita Sans, with the [font license](assets/Adwaita-LICENSE.txt) included.
- [Distribution guide](docs/distribution.md) covers native builds, save compatibility and Steam staging.
