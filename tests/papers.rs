use frontier_lab::{
    catalog::{BRIEFS, ROLES, TECH},
    papers::{FIRST_BONUS, GRACE_DAYS, MAX_PAPERS, TOPICS},
    sim::{Game, Plan},
};

fn lab() -> Game {
    let mut g = Game {
        office: 2,
        cash: 120_000,
        science: 100,
        next_event: 1000,
        ..Game::default()
    };
    for role in 1..ROLES.len() {
        g.hire(role).unwrap();
    }
    g
}

fn ready(g: &mut Game, id: usize, authors: frontier_lab::work::Staff) {
    let before = g.science;
    let days = g.paper_days(id, authors);
    let due = g.day + days;
    g.begin_paper(id, authors).unwrap();
    assert_eq!(g.science, before - TECH[id].price);
    assert_eq!(g.paper_study(id).unwrap().left, days);
    assert!(g.publish_paper(id).is_err());
    for _ in 0..days {
        assert!(g.valid_papers());
        assert_eq!(g.papers.ready[id], 0);
        g.tick();
    }
    assert_eq!(g.papers.ready[id], due);
    assert_eq!(g.paper_study(id), None);
    assert!(!g.tech[id]);
    assert!(g.begin_paper(id, authors).is_err());
    assert!(g.valid_papers());
}

#[test]
fn each_method_has_a_research_and_a_public_route() {
    for (kind, brief) in BRIEFS.iter().enumerate() {
        for &method in brief.research {
            assert!(TOPICS[method].projects.contains(&kind), "{}", brief.title);
        }
    }
    for (id, topic) in TOPICS.iter().enumerate() {
        assert!((1..ROLES.len()).contains(&topic.role));
        assert!(!topic.title.is_empty() && !topic.description.is_empty());
        assert!(!topic.projects.is_empty());
        assert!(topic.projects.iter().all(|&kind| kind < BRIEFS.len()));
        let mut g = lab();
        let mut parent = TECH[id].parent;
        for _ in 0..TECH.len() {
            let Some(p) = parent else { break };
            assert!(TOPICS[p].rival < topic.rival, "{}", TECH[id].name);
            g.tech[p] = true;
            parent = TECH[p].parent;
        }
        assert!(parent.is_none(), "Research cycle at {}", TECH[id].name);
        let mut public = g.clone();
        let owner = g.team.iter().find(|p| p.role == topic.role).unwrap().name;
        ready(&mut g, id, 1 << owner);
        assert!(g.day < topic.rival);
        g.publish_paper(id).unwrap();
        assert!(g.tech[id] && g.paper_first(id) && g.valid_papers());
        assert!(g.publish_paper(id).is_err());
        assert_eq!(g.papers.published[id], g.day);
        for &kind in topic.projects {
            assert_eq!(g.paper_bonus(kind), FIRST_BONUS);
        }
        public.science = 0;
        public.day = topic.rival - 1;
        assert!(public.read_paper(id).is_err());
        assert!(public.begin_paper(id, 1).is_err());
        public.day += 1;
        public.read_paper(id).unwrap();
        assert_eq!(public.science, 0);
        assert_eq!(public.papers.read[id], public.day);
        assert!(public.tech[id] && !public.paper_first(id) && public.valid_papers());
        assert!(public.publish_paper(id).is_err());
        assert!(public.read_paper(id).is_err());
        assert_eq!(public.paper_bonus(topic.projects[0]), 0);
    }
}

#[test]
fn models_and_papers_advance_on_the_same_day_with_separate_teams() {
    let mut g = lab();
    g.selection = Some(1);
    g.start(Plan::default()).unwrap();
    assert!(g.begin_paper(0, 1).is_err());
    g.begin_paper(0, 2).unwrap();
    g.begin_paper(9, 4).unwrap();
    assert!(g.reassign(0, 3).is_err());
    g.selection = Some(8);
    g.start(Plan {
        kind: 1,
        ..Plan::default()
    })
    .unwrap();
    assert!(g.begin_paper(6, 8).is_err());
    assert_eq!(g.jobs().count(), 2);
    assert_eq!(g.idle_staff(), 16);
    assert!(g.valid_rosters() && g.valid_papers());
    g.tick();
    assert_eq!(g.day, 2);
    assert!(g.jobs().all(|r| r.done > 0. || r.stage > 0));
    assert!(g.papers.active.iter().all(|s| s.left == s.days - 1));
    let mut invalid = g.clone();
    invalid.papers.active[0].staff = 1;
    assert!(!invalid.valid_papers() && !invalid.valid_rosters());
}

#[test]
fn a_first_paper_pays_only_on_the_first_passing_delivery() {
    let mut g = lab();
    g.rigs = vec![1];
    ready(&mut g, 0, 2);
    g.publish_paper(0).unwrap();
    g.start(Plan {
        kind: 2,
        curated: true,
        ..Plan::default()
    })
    .unwrap();
    for _ in 0..60 {
        let run = g.run.as_ref().unwrap();
        if run.decision {
            g.review(true).unwrap();
        } else if run.phase() == 6 {
            break;
        } else {
            g.tick();
        }
    }
    let run = g.run.as_ref().unwrap();
    assert!(run.passed());
    let mut ordinary = g.clone();
    ordinary.papers = Default::default();
    let baseline = ordinary.payout(run);
    let expected = baseline + baseline * FIRST_BONUS / 100;
    assert_eq!(g.payout(run), expected);
    let mut failed = run.clone();
    failed.quality = 1;
    assert_eq!(g.payout(&failed), ordinary.payout(&failed));
    let before = g.cash;
    g.release(false).unwrap();
    assert_eq!(g.cash, before + expected);
    assert_eq!(g.paper_bonus(2), 0);
}

#[test]
fn authors_rejoin_after_drafting_and_priority_depends_on_publication_day() {
    let mut g = lab();
    ready(&mut g, 0, 2);
    assert_eq!(g.paper_assignment(1), None);
    g.teach(1).unwrap();
    g.day = TOPICS[0].rival - 1;
    let mut late = g.clone();
    g.publish_paper(0).unwrap();
    assert!(g.paper_first(0));
    assert_eq!(g.paper_end(0), TOPICS[0].rival + GRACE_DAYS);
    late.day += 1;
    assert!(late.read_paper(0).is_err());
    late.publish_paper(0).unwrap();
    assert!(late.tech[0] && !late.paper_first(0));
    assert_eq!(late.paper_bonus(2), 0);
    assert_eq!(g.paper_bonus(2), FIRST_BONUS);
    assert_eq!(g.paper_bonus(8), 0);
    g.day = g.paper_end(0);
    assert_eq!(g.paper_bonus(2), FIRST_BONUS);
    g.best[2] = BRIEFS[2].target;
    assert_eq!(g.paper_bonus(2), 0);
    assert_eq!(g.paper_bonus(3), FIRST_BONUS);
    g.day += 1;
    assert_eq!(g.paper_bonus(3), 0);
}

#[test]
fn multiple_related_papers_never_multiply_the_bonus() {
    let mut g = lab();
    for id in [0, 6] {
        ready(&mut g, id, 1);
        g.publish_paper(id).unwrap();
        assert!(g.paper_first(id));
    }
    assert_eq!(g.paper_bonus(3), FIRST_BONUS);
    g.day = g.paper_end(0) + 1;
    assert_eq!(g.paper_bonus(3), FIRST_BONUS);
    g.day = g.paper_end(6) + 1;
    assert_eq!(g.paper_bonus(3), 0);
}

#[test]
fn specialization_training_and_collaboration_reduce_elapsed_days() {
    let mut g = lab();
    let id = 14;
    let base = g.paper_days(id, 1);
    let specialist = g.paper_days(id, 1 << 3);
    assert!(specialist < base);
    g.team[3].level = 4;
    assert!(g.paper_days(id, 1 << 3) < specialist);
    let pair = g.paper_days(id, 0b11);
    let trio = g.paper_days(id, 0b111);
    assert!(3 <= trio && trio < pair && pair < base && base <= 12);
}

#[test]
fn three_teams_can_write_together_without_double_booking_authors() {
    let mut g = lab();
    let roots: Vec<_> = TECH
        .iter()
        .enumerate()
        .filter(|(_, t)| t.parent.is_none())
        .map(|(id, _)| id)
        .take(MAX_PAPERS + 1)
        .collect();
    assert_eq!(roots.len(), MAX_PAPERS + 1);
    for (name, &id) in roots.iter().take(MAX_PAPERS).enumerate() {
        g.begin_paper(id, 1 << name).unwrap();
        assert_eq!(g.paper_assignment(name), Some(id));
        assert!(g.begin_paper(roots[MAX_PAPERS], 1 << name).is_err());
        assert!(g.begin_paper(id, 1 << 4).is_err());
    }
    assert!(g.begin_paper(roots[MAX_PAPERS], 1 << 4).is_err());
    assert!(g.dismiss(1).is_err());
    assert!(g.teach(1).is_err());
    g.tick();
    for s in &g.papers.active {
        assert_eq!(s.left, s.days - 1);
    }
    let mut g: Game = serde_json::from_slice(&serde_json::to_vec(&g).unwrap()).unwrap();
    assert!(g.valid_papers());
    let rp = g.science;
    g.cancel_paper(roots[1]).unwrap();
    assert_eq!(g.science, rp);
    assert!(g.cancel_paper(roots[1]).is_err());
    g.dismiss(1).unwrap();
    assert_eq!(g.team[1].name, 2);
    assert_eq!(g.paper_assignment(g.team[1].name), Some(roots[2]));
    assert!(g.valid_papers());
    for _ in 0..12 {
        g.tick();
    }
    assert!(g.papers.active.is_empty());
    assert_eq!(g.papers.ready[roots[1]], 0);
    for id in [roots[0], roots[2]] {
        assert!(g.papers.ready[id] > 0);
    }
    assert!(g.valid_papers());
}

#[test]
fn competing_assignments_and_invalid_teams_cannot_spend_rp() {
    let mut g = lab();
    for i in [0, 1, 8] {
        g.best[i] = BRIEFS[i].target;
    }
    g.assign(1).unwrap();
    g.teach(2).unwrap();
    let rp = g.science;
    for authors in [0, 1 << 1, 1 << 2, 1 << 7, 0b1111] {
        assert!(g.begin_paper(0, authors).is_err());
    }
    let invalid = TECH.len();
    assert!(g.begin_paper(invalid, 1).is_err());
    assert!(g.publish_paper(invalid).is_err());
    assert!(g.read_paper(invalid).is_err());
    assert!(g.cancel_paper(invalid).is_err());
    assert_eq!(g.science, rp);
    g.day = 500;
    let child = TECH.iter().position(|t| t.parent.is_some()).unwrap();
    assert!(g.begin_paper(child, 1).is_err());
    assert!(g.read_paper(child).is_err());
}

#[test]
fn older_unlocks_survive_but_impossible_authorship_and_dates_are_rejected() {
    let mut old = lab();
    old.tech[0] = true;
    let mut doc = serde_json::to_value(&old).unwrap();
    doc.as_object_mut().unwrap().remove("papers");
    let old: Game = serde_json::from_value(doc).unwrap();
    assert!(old.tech[0] && old.valid_papers());
    assert!(!old.paper_first(0));
    assert!(old.paper_lock(0, 1).is_some());

    let mut g = lab();
    g.begin_paper(0, 2).unwrap();
    for authors in [0, 0b1111, 1 << 7] {
        let mut invalid = g.clone();
        invalid.papers.active[0].staff = authors;
        assert!(!invalid.valid_papers());
    }
    let mut copy = g.clone();
    copy.papers.active[0].tech = TECH.len();
    assert!(!copy.valid_papers());
    let mut copy = g.clone();
    copy.papers.active[0].left = 0;
    assert!(!copy.valid_papers());
    let mut copy = g.clone();
    copy.team[1].course = 1;
    assert!(!copy.valid_papers());
    let mut copy = g.clone();
    copy.papers.active.push(copy.papers.active[0]);
    assert!(!copy.valid_papers());
    let mut copy = old.clone();
    copy.papers.read[0] = copy.day;
    assert!(!copy.valid_papers());
    copy.papers.read[0] = 0;
    copy.papers.published[0] = copy.day + 1;
    assert!(!copy.valid_papers());
}
