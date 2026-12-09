//! D3585: lowering's graph-wide answers, each worked out once per lowering. Several questions the lowering asks per
//! pipeline or per op walk every pipeline of the graph (`Pipes::inners`, `Gx::merged`, `Gx::group_at`, `Gx::term_arm`,
//! epq `wco_skipped`, hashjoin `quiet_statement`): over an Append whose N arms are N pipelines they made the lowering
//! quadratic in N (4000 partitions: 6.3 s to lower and compile `count(*) .. WHERE v > 3`, which PostgreSQL plans in
//! 0.06 s). `scoped` keeps the answers for the lowering of one graph (lib.rs `lower_scoped`); a reader takes them only
//! for that graph's own pipelines (matched by address and count: the graph is borrowed, never changed, while it lowers),
//! and walks as before anywhere else (a test's graph, a graph lowered inside another's lowering, outside any lowering).
use std::cell::RefCell;
use std::rc::Rc;

use gravity_decompose::PipelineGraph;

leader_tls::leader_tls! {
    thread_local! {
        /// The lowerings in progress on this thread, innermost last.
        static MEMO: RefCell<Vec<Memo>> = const { RefCell::new(Vec::new()) };
    }
}

/// One lowering's answers so far, `None` until first asked.
#[derive(Default)]
pub struct Memo {
    /// The lowered graph's pipelines: their address and count.
    pipes: (usize, usize),
    /// `Pipes::inners`: each embedded inner's outer `(pipeline, op)`, in index order.
    pub inners: Option<Rc<[(usize, usize)]>>,
    /// `Gx::merged`: every (slot, graph pipeline reading it, whether the read is a `MergeAppend`'s), by slot then pipeline.
    pub readers: Option<Rc<[(u8, u32, bool)]>>,
    /// `Gx::group_at`, under the overlay at the address `.0`: per graph pipeline, the first pipeline of its breaker run
    /// from it that declares a group (`u32::MAX`: none).
    pub group_next: Option<(usize, Rc<[u32]>)>,
    /// `Gx::term_arm`: some graph pipeline holds a recursive union's `SetOp::Iter`.
    pub iters: Option<bool>,
    /// epq `wco_skipped`: each graph pipeline whose write's check options read builds (`wco_sets`), with those builds.
    pub wco: Option<Rc<[(u32, Box<[u32]>)]>>,
    /// `sort_raise` `wrap_feeder`: every (slot, graph pipeline) whose source is that slot's breaker and whose ops hold a
    /// Sort, by slot then pipeline (decompose `sort_over_feeder`'s candidates).
    pub sort_readers: Option<Rc<[(u8, u32)]>>,
    /// gate `limit_feeder`: every graph op that may make a feeder's check (a Limit's, a gate's), as (pipeline, op), in
    /// order.
    pub check_ops: Option<Rc<[(u32, u32)]>>,
    /// gate `masks`, under the overlay at the address `.0`: every `run_empty` mask as (bits, pipeline, op), in order.
    pub masks: Option<(usize, Rc<[(u64, u32, u32)]>)>,
    /// px `ahead_of_rows`: the first graph pipeline that hands rows to the statement (`None`: none), and the sets
    /// (`InitPlans`' pipelines, hashed `SubPlans`' producers) whose feeders it asks about.
    pub first_emit: Option<Option<u32>>,
    pub ahead_sets: Option<Rc<[u32]>>,
    /// epq `hashed_skipped`: the last graph pipeline that locks rows and writes none, or holds a write the runner
    /// rechecks (`None`: none).
    pub last_lock: Option<Option<u32>>,
    /// `Gx::merge_inner`: the lives a merge join's op reads (`life_of` of its slot, in any pipeline or inner), sorted.
    pub merge_lives: Option<Rc<[u16]>>,
    /// `Gx::set_role`: some graph pipeline holds a set operation's op.
    pub setops: Option<bool>,
    /// hashjoin `quiet_statement`, for the `Gx` whose overlay, facts and catalog are at the addresses `.0`.
    pub quiet: Option<((usize, usize, usize), bool)>,
    /// `Gx::drainers`, under the overlay at the address `.0`: every pipeline (inners included) that drains a group, as
    /// (the group's address, pipeline), sorted.
    pub drains: Option<(usize, Rc<[(usize, u32)]>)>,
    /// `Gx::sorted_right`, under the overlay at the address `.0`: the lives a sorted set operation reads as its right
    /// input (`life_of` of the op's `right` slot), sorted.
    pub sorted_rights: Option<(usize, Rc<[u16]>)>,
    /// effects `statement_user_code`, under the facts at the address `.0`.
    pub user_code: Option<(usize, bool)>,
    /// D3681: `Gx::reads_product`: how many graph pipelines produce a slot or hold no Append arm.
    pub products: Option<usize>,
    /// D3681: each several-target write whose target-wide checks passed in update.rs / delete.rs `admit` (every target's
    /// indexes maintained, the checks road's plan the host's), by its targets' address, with whether any target or the plan
    /// has an index. A refusal keeps nothing.
    pub targets_ok: Vec<(usize, bool)>,
    /// D3681: each several-target UPDATE whose targets' SET columns `update_cells.rs` `set_cells` found the root's, in the
    /// root's order, for every target, by its targets' address.
    pub set_roots_ok: Vec<usize>,
    /// D3703: `Gx::graph_group`: per graph pipeline, the index in `graph.groups` of the first group it produces (`u32::MAX`:
    /// none).
    pub group_ix: Option<Rc<[u32]>>,
    /// D3703: `cell::key_cell_rep`, for the `Gx` whose overlay, facts and catalog are at the addresses `.0`: per graph
    /// pipeline, the key reps asked so far, as (the key's resno, its expression's address, rep): what the answer reads.
    pub key_reps: Option<(
        (usize, usize, usize),
        Vec<Vec<(i16, usize, Option<gravity_program::Rep>)>>,
    )>,
}

/// `f`, with `graph`'s answers kept until it returns (or unwinds).
pub fn scoped<R>(graph: &PipelineGraph<'_>, f: impl FnOnce() -> R) -> R {
    struct Pop;
    impl Drop for Pop {
        fn drop(&mut self) {
            MEMO.with(|m| m.borrow_mut().pop());
        }
    }
    let pipes = (graph.pipelines.as_ptr() as usize, graph.pipelines.len());
    MEMO.with(|m| {
        m.borrow_mut().push(Memo {
            pipes,
            ..Memo::default()
        });
    }); // alloc: Program
    let _pop = Pop;
    f()
}

/// The key of a pipelines slice.
pub fn key_of<T>(pipes: &[T]) -> (usize, usize) {
    (pipes.as_ptr() as usize, pipes.len())
}

/// `get` over the answers of the lowering of `pipes` (innermost first); `None` outside one.
pub fn read<T>(pipes: (usize, usize), get: impl FnOnce(&Memo) -> T) -> Option<T> {
    MEMO.with(|m| m.borrow().iter().rev().find(|x| x.pipes == pipes).map(get))
}

/// `put` into the answers of the lowering of `pipes`, when one is in progress.
pub fn write(pipes: (usize, usize), put: impl FnOnce(&mut Memo)) {
    MEMO.with(|m| {
        if let Some(x) = m.borrow_mut().iter_mut().rev().find(|x| x.pipes == pipes) {
            put(x);
        }
    });
}
