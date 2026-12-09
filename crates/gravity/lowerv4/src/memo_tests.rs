use gravity_abi::breaker::{Breaker, BreakerKind};
use gravity_decompose::catalog::NoFacts;
use gravity_decompose::ops::shared::append::AppendDesc;
use gravity_decompose::{Op, PipelineGraph, PipelineNode, Source};
use gravity_program::{Arena, ArenaVec, End, Pipeline, Reason};

use crate::graph::Gx;

/// A graph of `n` pipelines, each ending in a breaker over one of 3 slots and 3 kinds (in runs, as an Append's arms
/// into one breaker) or in the sink, each reading a slot's breaker or nothing, some with a MergeAppend's op over a slot.
fn graph(a: gravity_program::ArenaRef, n: usize, seed: u64) -> PipelineGraph<'static> {
    let mut g = PipelineGraph::new(a);
    let mut x = seed | 1;
    let mut next = move || {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        x
    };
    let kinds = [
        BreakerKind::Sort,
        BreakerKind::HashAgg,
        BreakerKind::Distinct,
    ];
    let (mut slot, mut kind) = (0u8, BreakerKind::Sort);
    for k in 0..n {
        let r = next();
        if r % 5 == 0 {
            (slot, kind) = ((r >> 8) as u8 % 3, kinds[(r >> 16) as usize % 3]);
        }
        let end = if r >> 24 & 7 == 0 {
            End::Sink
        } else {
            End::Breaker(Breaker::sized(kind, 64).in_slot(slot))
        };
        let source = if r >> 28 & 3 == 0 {
            Source::Breaker {
                slot: (r >> 32) as u8 % 3,
            }
        } else {
            Source::Const
        };
        let mut p = PipelineNode::new(
            a,
            k as i32,
            source,
            Pipeline::serial(-1, end, Reason::NoDrivingSite),
        );
        if r >> 36 & 7 == 0 {
            p.push(Op::Append(AppendDesc::Merge {
                slot: (r >> 40) as u8 % 3,
                children: 2,
                keys: ArenaVec::new_in(a),
                prune: None,
            }));
        }
        // D3681: arms of a union, some of them (`Gx::reads_product` counts the pipelines that are no arm)
        if r >> 44 & 3 != 0 {
            p.push(Op::Append(AppendDesc::Arm {
                i: k as u16,
                n: n as u16,
                ordered: false,
                prune: None,
            }));
        }
        g.pipelines.push(p); // alloc: Cold
    }
    g
}

/// D3585: the kept answers equal the walks: `merged`, `term_arm`, `group_at` (with its group's `drainers`),
/// `sorted_right`, `inners`, D3681's `reads_product` for every pipeline, read twice
/// in the lowering's scope (the first read keeps, the second reads what was kept) and once outside it.
#[test]
fn kept_answers_equal_the_walks() {
    let rig = mcx::MemoryContext::new("GravityPlanRig");
    for seed in 1..=24u64 {
        // a pipeline node is about 1 KiB and the graph's list doubles: 300 of them take more than 1 MiB
        let arena = Arena::new(1 << 24);
        let g = graph(
            arena.handle(),
            1 + (seed as usize * 37) % 300,
            seed << 24 ^ seed,
        );
        let gx = Gx {
            graph: &g,
            facts: &NoFacts,
            catalog: &gravity_expr::PgCatalog,
            over: None,
            mcx: rig.mcx(),
        };
        let ask = || {
            (0..g.pipelines.len())
                .map(|k| {
                    (
                        gx.merged(k),
                        gx.term_arm(k),
                        gx.group_at(k).map(|g| gx.drainers(g)),
                        gx.sorted_right(gravity_program::LifeId(k as u16)),
                        gx.pipelines().inners().len(),
                        gx.reads_product(k),
                    )
                })
                .collect::<Vec<_>>()
        }; // alloc: Cold
        let walked = ask();
        let (first, kept) = crate::memo::scoped(&g, || (ask(), ask()));
        assert_eq!(first, walked, "seed {seed}: the first answers in the scope");
        assert_eq!(kept, walked, "seed {seed}: the kept answers");
        assert!(
            crate::memo::read(crate::memo::key_of(&g.pipelines), |_| ()).is_none(),
            "the scope's answers are dropped at its end"
        );
    }
}
