# Frontier Lab 0.4 design and play review

**Does the interface flow?** A new player can start a job from the right side of the [loft](loft.png). Picking a data plan, staffing a team and shopping for a GPU are decisions with different consequences. Putting them all on one screen made the first contract hard to read. The board now keeps one job in focus, with a launch action or the next unmet requirement. **Compare runs** and **Model size** are optional. The [reputation star](reputation.png) opens its own account of the lab's standing.

**Where is it still busy?** The most demanding screen is the [late project board](approval.png). It has to explain two starting scores, a review tree, the cash required, deadlines and hardware. Starting scores and their targets sit together. One line reports how many paths can work. **Ask the team for a hint** reveals a possible next step. Previewing an alternative never launches it. The [pilot](pilot.png) and [full run](compare-asi.png) have separate screens so the player can see which decision is on the table.

**What keeps a lab interesting?** Assigning an engineer to a paper could earn an early delivery premium. Moving that person to a pilot might instead lower production capacity enough to lose customers. Releasing a coding assistant lets the player buy back development time. That choice has a price, depends on the task and can reduce the time junior staff spend practising.

**What changed in progression?** The original late stages could be solved by repeating a successful early recipe. Adding days to a timer would preserve that problem. The campaign now asks the player to choose a research direction, run small experiments, commit to a design and defend the finished system. These choices involve different budgets and different evidence. A comparison on development data can help choose a model. The final evaluation still needs fresh examples. [How the lab got here](history.md) traces the real work behind these distinctions and marks the speculative ending.

## What the genre gets right and wrong

- The [Destructoid review of Game Dev Tycoon](https://www.destructoid.com/reviews/review-game-dev-tycoon/) and [a player's retrospective](https://www.reddit.com/r/patientgamers/comments/mmu96x/) describe how hard it can be to tell why a score changed. In Frontier Lab, **Compare runs** holds the team and hardware fixed and shows four choices side by side. The review shows the price and the likely outcome of each intervention. Try switching the first job from curated standard to curated extended. One more point costs three extra days and $120 of net income.
- [PC Gamer's Two Point Hospital review](https://www.pcgamer.com/two-point-hospital-review/) describes how many people, rooms and resources go into a single treatment. [Nintendo Life](https://www.nintendolife.com/reviews/nintendo-switch/two_point_hospital) discusses choosing a route and coming back for more stars. Here, one request can depend on a service's age, staffing, GPU placement, pricing and a competing run. You can come back for a five-day benchmark once you've learned the relevant methods.
- [PC Gamer's Prison Architect review](https://www.pcgamer.com/prison-architect-review/) describes building utilities and discovering problems through the behavior of the people who use them. Here, power and cooling govern the room, while card sockets and wattage govern the PC. Hover on a purchase to preview the effects. The server room, station arrangements and charts show the consequences of those choices.

## Problems found in play

The examples below come from simulations, scripted playthroughs, visual checks and reviews of the rules. No human usability study has been run.

| Observation | What changed |
| --- | --- |
| Hovering over one study changed the bars while the launch price still referred to another. | A [preview](pilot-hover.png) names the option under the pointer. Clicking it changes the order. |
| History explained the forecast but offered no way to test it. | [Predict a week of shop sales](backtest.png) from the Demand forecast demo. Comparing three working methods reveals how future information makes a forecast look better. |
| A research agent could appear to answer from a document it could never read. | In the [new example](agent.png), a library denies access. The agent requests an allowed source, receives a result and cites it. The gate stays outside the model. |
| A team was four thousand dollars short of completing a ten-day audit while its cash still covered five days. | Bridge credit now takes the remaining approval costs into account. The review shows what a report alone would earn. |
| Publishing a study while a second job was in progress left the other team paying the old review fee. | Unpaid checks use the new discount as soon as the paper comes out. |
| A cheap repeat could leave basic data selected for a stricter client. | Pip now rechecks the score margin on the next job. A cheap suggestion must tolerate one label error. |
| A lab could afford a pilot and run out of cash before seeing its results. | The pilot quotes the lowest expected cash balance through the next result or decision. It includes payroll, current work and expiring rentals. An optional rental still takes the selected people away. |
| A tool's percentage looked like a speed bonus. | [Lab tools](lab-tools.png) compares projected days, practice, the fee and a manual baseline on the actual job. |
| A route could require a code product even when other projects supplied the right experience. | Dispatch plus search can cover action selection and a useful tool. Either sparse or hybrid language research can provide the backbone. |
| Different claims at the end used the same diagram. | The player can compare a tool boundary, a [replayed revision](revision.png), a transfer test and a [search budget](council.png) in the Model lab. |
| An expensive hire and a tower could leave enough cash for setup but too little to finish the third job. | Pip can offer a cheaper plan or a repeat license. The decision stays with the player. The preview includes bills, a paid review and a suggested reserve for a setback plus two days of expenses. |
| Menus could send the player back to a different model or silently discard a crew selection. | Goal pins, open plans and live work have separate state. Hardware shopping and Academy detours take the player back to the same plan or lesson. |
| Choosing more data and longer training every time was too easy. | Labels and training time interact with the task and the recipe. An extended fit on noisy examples can worsen validation. The review can recover an earlier checkpoint. |
| A simple three-day paper had little cost in a big lab. | Authors come off client work. Credit, skills and pay are attached to people. A free rival paper can save a hire's time but cost a 12% first-delivery premium. |
| Late pay raises were an easy yes. | A lab can sponsor training plus half the raise. At the first review, a $450 course takes 75 days of salary savings to repay. The staff member leaves the office to study. |
| A second job could delay a client who was still preparing data. | The forecast follows both jobs through fitting. In one replay, adding the Line reader delayed Visual inspector from day 60 to day 66, past day 63, even without swapping. A larger reader delayed it to day 68. |
| An appealing smaller model could make a trial impossible. | The checkpoint tests all remaining paths through reviews and audit. In a replay, the full candidate needed five GPUs at 119 GB each. The student needed two at 140.5 GB each and could no longer meet both targets. |
| A mature service could look profitable even when customers would leave first. | The hosting preview compares both portfolios over the new service's paying life. A day-186 estimate rose from 27 to 34 days to break even. On day 961 a projected 57-day payback became a $309,104 loss against licensing. |
| Clicking reputation opened finances. | The reputation star opens a history of gains, losses and changes to customer spending. Transactions record actual changes, including the 0 and 100 limits. |
| A mandatory choice in fullscreen could make the player feel trapped. | Esc and the menu button allow saving, quitting or changing settings while a decision stays paused. F11 keeps the lab name editor focused. |

## How forgiving are the first three jobs?

The [tour stress test](../tests/opening.rs) plays 864 opening sequences on each of 128 incident seeds. It varies release channel, hire seniority, the first research paper, the hardware purchase, training duration, trying a cheap first review and leaving the clock running for zero, four or ten days between decisions. It stops at the first funding gap, cash emergency or missed follow-up target. An emergency can still be rescued by a loan in the game.

| Result through three clients | Stay with original plan | Follow budget suggestions |
| --- | ---: | ---: |
| Completed without credit | 93,928 | 105,858 |
| Stopped before starting an underfunded run | 15,490 | 4,306 |
| Ran out of cash | 1,174 | 428 |
| Missed a score after a change of plan | 0 | 0 |

The sample deliberately includes poor decisions. All 1,536 variations of the recommended two licenses, standard training, apprentice and extra Studio 12 cleared the tour. An earlier version of the advice led to 101 missed scores in this sweep. Checking basic data against a four-point setback reduced that to eight. Rechecking the next brief after a repeat eliminated the remaining eight misses. The cash stops still include expensive hires and upgrades. Players can borrow or change plans. A scripted stop is not a permanent loss.

## Campaign and career paths

The [prerequisite tests](../src/routes.rs) enumerate 24 minimal portfolios. Removing any one project breaks the route. Twelve use ten briefs, four use twelve and eight use thirteen. Only the Research agent and the three final trials appear in every set. Every project contributes to at least one set.

### How much longer is the climb?

The [campaign sweep](../tests/simulation.rs) starts with $4,200, one founder and a desktop. Each policy pays for staff, courses, hardware, experiments and reviews. It reacts to incidents. The hardware price calendar stays the same across seeds. The scripts know how to staff every specialist role. They can compare every available design and review branch. All 80,000 runs below finished debt-free.

| Strategy | Campaigns | Median ASI day | Range of days | Final cash range |
| --- | ---: | ---: | ---: | ---: |
| Commercial, Data then ML then Safety | 10,000 | 1,139 | 1,087–1,227 | $1.56M–$2.18M |
| Commercial, ML then Data then Safety | 10,000 | 1,147 | 1,095–1,226 | $1.55M–$2.19M |
| Commercial, Safety then ML then Data | 10,000 | 1,120 | 1,073–1,201 | $1.50M–$2.21M |
| Applications, host search and images early | 10,000 | 1,104 | 1,051–1,195 | $1.56M–$2.31M |
| Publish all eligible project studies | 10,000 | 1,258 | 1,212–1,343 | $1.18M–$1.94M |
| Open all 18 models | 10,000 | 1,237 | 1,188–1,326 | $0.67M–$1.35M |
| Ten briefs, write available methods | 10,000 | 1,330 | 1,272–1,447 | $0.90M–$2.30M |
| Ten briefs, wait for public papers | 10,000 | 1,423 | 1,361–1,519 | $0.98M–$2.23M |

The earlier 0.3 sweep finished on days 411–516. Its clients, schedules and player policies differed. A focused portfolio can now be slower because it needs repeat sales. Waiting for papers costs time. The faster [challenge run](../tests/grand_tour.rs) uses parallel projects, a mix of hardware and short rentals. It reached the council on days 748, 730 and 741 in three runs. The same labs held all four optional medals on days 791, 773 and 784.

**Can a player learn to experiment?** A [controlled comparison](../tests/development.rs) gives two labs the same experienced crew, funding, second design and 10,000 sets of tasks per trial. One lab always selects the first option for every other study. The other uses [the visible estimates](../tests/pilots/mod.rs) to reduce the larger gap, then the total gap. In a tie on the last study it prefers a one-point margin on both targets. An observation can come in a point low. This measures readiness for a full run, before the client's reviews or audit. There are no surprise incidents.

| Trial | First option, ready without a retest | Using measurements, ready without a retest |
| --- | ---: | ---: |
| RSI trial | 1,674 | 9,983 |
| AGI candidate | 2,313 | 7,494 |
| ASI candidate | 1,003 | 5,436 |

An experienced team can make the first trial almost routine by using the evidence. That gives players a chance to learn how [the last experiment](linked-study.png) can make a [follow-up](linked-result.png) more informative. Nearly half of prepared labs still needed a correction at ASI with this strategy. These are game rules for fictional trials.

**How costly are mistakes across a career?** In a separate exploratory simulation, each policy ran the same 250 seeds. It stopped when it could no longer finance or approve the next project. Choosing the first option finished 109 runs. Random experiment choices finished 65. Matching studies to the client's needs and using specialist preparation finished 167. Adding monitoring and managing service income raised that to 250. Later decisions and the timing of incidents also changed. These counts illustrate failure modes. They cannot predict human success rates.

**Are the assistants worth their fees?** In three variants of the exploratory policy, manual work finished 119 of 250 campaigns with a median successful finish on day 1,222. Using the coding assistant finished 149, median day 1,133. Switching to a research agent when available finished 167, median day 1,080. The fastest choice *on a particular pilot* can still be Manual. The [development tests](../tests/development.rs) isolate the unchanged GPU work, per-job tool choice, time spent practising and private inference fee.

The first 25 companies in each of the six broad groups continued for 36 terms. The 150 companies fulfilled 5,400 service contracts across 324,000 more simulated days. A separate run reached gold on day 3,291 and collected all eight trophies and 18 benchmark awards by day 3,592.

**What the tests leave open.** Successful labs still accumulate substantial cash. The limiting factors then shift towards staff time, evidence, memory, service quality and dates. A [click-through campaign](../src/playtest.rs) exercises the on-screen controls from the tour through a service contract. The large sweeps skip drawing and wall-clock time. Neither measures how long a new player will want to spend thinking about an experiment.

### After the campaign

Replaying a single Research agent license on every possible day once earned $21.2M while missing all 36 service terms in a test company. After the third delivery of a model, a fresh edition now competes with the last approved version for 60 days. The board prices the projected delivery day. Frontier clients use this rule from the start. Other clients join them after ASI. Buying cycles are independent. Testing the same single-product strategy before ASI found a $20.04M gain under the old rules. The revised lab needed a different strategy by day 695. A varied nine-project rotation stayed profitable.

The opposite problem was waiting. One lab spent 1,857 of 2,160 days without a training run. **Advance to next alert** runs the same daily simulation while a service qualifies or a contract is secure. It stops for a decision, a new incident forecast, service trouble, an expiring rental, low cash or settlement. A test compares the entire saved company with 60 ordinary days. Skipping directly to the payout would also skip expenses and service ageing. In a longer comparison, 508 advances covered 7,588 days and preserved all 158 incident decisions. Saved states at each stop were identical to daily play.

Two clients ask for latency and throughput together after bronze. In 36 terms, a fixed deployment recipe that previously won every term earned 32 wins. Switching on every compatible method won 33. Tuning individual services won all 36. The [trial chart](inference-trial.png) shows how a combination of pricing, precision and optimization choices affects an endpoint. A warning at the [training checkpoint](contract-choice.png) catches designs that will fall short even with every relevant method unlocked. In the Small devices example a student + 8-bit deployment moves output from 42 to 50 tokens/s. Batching and tensor parallelism [lift it to 102](contract-tune.png) and cut the wait below 315 ms.

The project board separates the ordinary license date from the [estimated service launch](contract-plan.png). In one run, both standard and extended training quoted 14 days for a full-model license. With a student, the extended run took 16 days to reach the required score. The standard run needed an extra audit and took 21 days. With 32 qualifying days needed and 48 left, only the extended run could deliver on time.

A [comparison with the daily simulation](../src/tests/service.rs) covered 4,608 plans across 144 contract periods. The earliest launch dates, 4,032 model size decisions and 10,612 review checks agreed with the possible outcomes. The fixture fixes staffing, suppresses incidents and assumes the lab can pay for any review. The dates cover training and approval. To earn a qualifying day, a player still has to configure the endpoint and serve the other live models.

## Visual checks and performance

The [art pipeline](art.md) renders people, desks, machines and rooms from original Blender scenes. A reference check compared all 1,515 desk frames against the original rendered poses at three display sizes. Maximum channel error after compression was 2 out of 255, with all object-picking thresholds preserved. Placement tests cover all 256 combinations of desk orientations in the full campus.

Measured on the Linux development host using a release build. Each of seven runs draws 255 frames per scene. The warm sample starts after the first 85. The table gives the median of the seven measurements, in milliseconds. It covers CPU drawing on one thread. It excludes SDL texture upload, window scaling, presentation and display sync. The first draw can include decoding images or preparing the background.

| View | First draw | Warm median | Warm 95th percentile |
| --- | ---: | ---: | ---: |
| Starter loft | 14.27 | 0.60 | 0.86 |
| Eight working staff | 12.54 | 0.98 | 1.32 |
| Six server racks | 12.94 | 0.80 | 1.11 |
| Project board, full redraw | 5.18 | 0.64 | 0.81 |
| Project board, preview only | 0.63 | 0.01 | 0.01 |
| Experiment with forecast | 9.55 | 0.71 | 0.88 |
| Assistant comparison for training | 2.54 | 0.62 | 0.79 |
| Trial with advice | 7.92 | 0.73 | 0.91 |
| Four-plan comparison | 2.84 | 0.77 | 0.94 |
| Serving | 3.13 | 0.67 | 0.82 |

The board refreshes just the movie when the preview is the only moving element. A regression test compares the changed rectangle against a full redraw and checks that the buttons still match. Static panels wait for input. The cost of their first draw matters more than the cost of repeating an unchanged view.

## Reproduce the checks

The commands below assume Rust, SDL2 and a native linker. The last two also need an extracted Linux build.

```sh
cargo test --locked
FRONTIER_OPENINGS=128 cargo test --locked --test opening compare_opening_advice -- --ignored --nocapture
FRONTIER_BALANCE=10000 cargo test --locked --test simulation campaign_balance -- --ignored --nocapture
cargo test --locked --test simulation one_lab_can -- --nocapture
cargo test --locked --test grand_tour -- --nocapture
FRONTIER_COHORTS=10000 cargo test --locked --test development -- --nocapture
cargo test --release --locked --bin frontier-lab profile_drawing -- --ignored --nocapture --test-threads=1
cargo test --locked --bin frontier-lab service_forecasts -- --nocapture
SDL_VIDEODRIVER=dummy SDL_AUDIODRIVER=dummy cargo test --locked -- --include-ignored
python3 tools/test_linux.py dist/linux/frontier-lab
python3 tools/test_linux.py dist/linux/frontier-lab --driver offscreen
```

Upgrade checks replayed 293 snapshots of the original eight-brief game, 3,327 from version 0.2 and 6,360 from version 0.3. Some snapshots of adjacent days contain the same state. The check loads the game, compares day and cash, writes the new format, reloads, and advances ongoing projects past their decisions. Ten examples ship in [tests/data](../tests/data), including an RSI revision, a council audit, a service term and a lab running three projects alongside two papers.

## Remaining playtest questions

- Can the player tell which study measures are still short and why a pilot can succeed on a smaller computer than its full run?
- Will someone voluntarily leave the agent off for an independent replication or switch it off to avoid a review delay?
- Can a first-time player explain why a filter blocked a receipt and what an API costs the next training run? Watch a beginner reach three sales without coaching.
- Can a player identify the cheapest way to host an OCR service and still train a vision model? Ask them to interpret the memory chart before opening the guide.
- Do the career choices hold up when the lab has a large cash reserve? Observe whether a player sponsors a course when the timing could hurt a deadline.
- Test physical keyboards, audio, small laptops, high-DPI monitors, fullscreen changes and multi-display focus on each desktop platform. Linux automation uses headless drivers. Windows and macOS need native runs. See [distribution](distribution.md).
- This build uses a fixed isometric camera, predefined furniture footprints, English labels and basic Latin lab names. Detailed choices use a pointer. The [Academy](academy.md) separates tiny local experiments, simulated business rules and speculative trials.
