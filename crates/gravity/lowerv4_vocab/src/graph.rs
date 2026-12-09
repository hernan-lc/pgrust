//! Decompose's graph as v4 reads it (v3 graph.rs, kept with changes): each pipeline's source, steps and end named by the
//! kinds of `face/kinds.rs` (write ends included), node outputs, and the lives slots are read from. The structural view:
//! kinds a node's descriptor decides alone. Kinds that need expressions, types or facts (fold classes, Rep × accessor
//! arms, FILTER, HAVING, two-pass, array keys, PL functions) are `props.rs`'s.
use gravity_abi::breaker::BreakerKind;
use gravity_decompose::join::JoinDesc;
use gravity_decompose::ops::shared::agg::{GroupDecl, GroupForm};
use gravity_decompose::ops::shared::append::AppendDesc;
use gravity_decompose::ops::shared::setop::SetDesc;
use gravity_decompose::ops::shared::sort::SortForm;
use gravity_decompose::ops::shared::srf::SrfPlace;
use gravity_decompose::Op;
use gravity_program::{Cmd, End};
use types_nodes::jointype::JoinType;

use gravity_lowerv4_kinds::KindId;
use crate::ends::breaker_of;

/// The end of a pipeline as the frame's end faces see it: decompose's `End`, or a row op when the pipeline writes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum EndKind {
    Sink,
    Breaker(BreakerKind),
    /// H27: the row-op end of a write pipeline (DELETE / INSERT / UPDATE / MERGE), whatever `End` it declares.
    RowOp(Cmd),
}

impl EndKind {
    /// The end pipeline description `d` declares, read through the interface home (`frame::iface::breaker_of`).
    #[must_use]
    pub fn of_desc(d: &gravity_program::Pipeline) -> EndKind {
        breaker_of(d).map_or(EndKind::Sink, |b| EndKind::Breaker(b.kind))
    }

    #[must_use]
    pub const fn of_end(e: End) -> EndKind {
        match e {
            End::Sink => EndKind::Sink,
            End::Breaker(b) => EndKind::Breaker(b.kind),
        }
    }

    /// The kind that builds this end (the producer's side of a breaker).
    #[must_use]
    pub const fn kind(self) -> KindId {
        match self {
            EndKind::Sink => KindId::EndSink,
            EndKind::Breaker(b) => breaker_kind(b),
            EndKind::RowOp(c) => write_kind(c),
        }
    }
}

/// A breaker's kind: the one that builds its producer side and emits it when a later pipeline drains it.
#[must_use]
pub const fn breaker_kind(b: BreakerKind) -> KindId {
    match b {
        BreakerKind::PlainAgg => KindId::FoldPlain,
        BreakerKind::HashAgg => KindId::KeyedHashagg,
        BreakerKind::HashBuild => KindId::JoinInner,
        BreakerKind::Sort => KindId::RunsSort,
        BreakerKind::Materialize => KindId::NestSpool,
        BreakerKind::Distinct => KindId::KeyedDistinctPlain,
        BreakerKind::TopK => KindId::RunsTopkRows,
    }
}

/// An aggregate breaker's kind from its group's form: hashed, distinct and two-pass groups are keyed; a sorted / Group
/// group is `runs.group` (whatever breaker holds its records), and so is a group whose every key the planner dropped when
/// its output reads one; a Unique group `runs.unique`; a plain one `fold.plain`.
#[must_use]
pub fn group_kind(g: &GroupDecl<'_>) -> KindId {
    match g.form {
        // every key dropped as redundant (`WHERE k = 0 GROUP BY k`): PostgreSQL's GroupAggregate over no key column, no
        // row over an empty input and the pinned columns from the group's first row (`empty_no_row`, `pinned`). The plain
        // fold keeps the first (its drain reads the record's row count) and, D345 (V4R-434), a pinned column decompose did
        // not key as the host's kept column (fold/kept.rs); a DISTINCT is the sorted group's, which names D345, unless
        // regroup.rs re-declared the group plain with its DISTINCT host-sorted (D3374)
        GroupForm::Distinct if g.empty_no_row && !grouped(g) => KindId::RunsGroup,
        GroupForm::Plain => KindId::FoldPlain,
        GroupForm::Hashed => KindId::KeyedHashagg,
        GroupForm::Distinct if !grouped(g) => KindId::KeyedDistinctPlain,
        GroupForm::Distinct => KindId::KeyedDistinctGrouped,
        GroupForm::Sorted | GroupForm::Group => KindId::RunsGroup,
        GroupForm::Unique => KindId::RunsUnique,
        GroupForm::Pass1 => KindId::KeyedTwopass,
    }
}

/// Whether a group has a group key (resno 0 is a DISTINCT aggregate's argument key, never a group key).
#[must_use]
pub fn grouped(g: &GroupDecl<'_>) -> bool {
    g.keys.iter().any(|k| k.resno != 0)
}

/// D853 / D862 / OID-23 (constructs semantics-01: moved unchanged into the effects home, effects/fold.rs): whether a
/// group's aggregates are order-free (`order_free`), keep PostgreSQL's min / max member on any walk (`walk_free`), and
/// whether an opaque min / max is one image (`one_image_extremum`).
pub use crate::fold::{one_image_extremum, order_free, walk_free};

/// Whether a group is keyed (its records live in a keyed table): hashed, distinct, two-pass or a grouping-sets arm.
#[must_use]
pub fn keyed(g: &GroupDecl<'_>) -> bool {
    matches!(
        g.form,
        GroupForm::Hashed | GroupForm::Distinct | GroupForm::Pass1
    ) || g.two_pass.is_some()
        || g.set.is_some()
}

/// Whether draining a group emits keyed groups (`keyed.emit_group`): a keyed group with a key or a grouping-sets arm, but
/// not the empty set's arm of a DISTINCT aggregate (D1263: `keyed.distinct_plain`'s end and emit, one row as PG's plain agg).
#[must_use]
pub fn emits_groups(g: &GroupDecl<'_>) -> bool {
    keyed(g) && (grouped(g) || (g.set.is_some() && g.form != GroupForm::Distinct))
}

/// Whether a group orders by group (a top-k over its finals is `runs.topk_groups`): every form but plain and Unique.
#[must_use]
pub fn grouping(g: &GroupDecl<'_>) -> bool {
    !matches!(g.form, GroupForm::Plain | GroupForm::Unique)
        && (g.form != GroupForm::Distinct || grouped(g))
}

/// A write op's kind (decompose never builds a write op for `Cmd::Select`; it reads as DELETE's row-op end).
#[must_use]
pub const fn write_kind(c: Cmd) -> KindId {
    match c {
        Cmd::Insert => KindId::WriteInsert,
        Cmd::Update => KindId::WriteUpdate,
        Cmd::Merge => KindId::WriteMerge,
        Cmd::Delete | Cmd::Select => KindId::WriteDelete,
    }
}

#[must_use]
pub const fn join_kind(jt: JoinType) -> KindId {
    match jt {
        JoinType::JOIN_INNER | JoinType::JOIN_UNIQUE_OUTER | JoinType::JOIN_UNIQUE_INNER => {
            KindId::JoinInner
        }
        JoinType::JOIN_LEFT => KindId::JoinLeft,
        JoinType::JOIN_SEMI => KindId::JoinSemi,
        JoinType::JOIN_ANTI => KindId::JoinAnti,
        JoinType::JOIN_RIGHT | JoinType::JOIN_RIGHT_SEMI | JoinType::JOIN_RIGHT_ANTI => {
            KindId::JoinRight
        }
        JoinType::JOIN_FULL => KindId::JoinFull,
    }
}

/// The kind of one op of a pipeline (its step, or for a write / lock / SRF op the kind that serves it).
#[must_use]
pub fn step_kind(op: &Op<'_>) -> KindId {
    match op {
        Op::Filter(_) => KindId::StepFilter,
        Op::Gate(_) => KindId::StepGate,
        Op::Project(_) => KindId::StepProject,
        Op::Limit { .. } => KindId::StepLimit,
        // V4R-147 DISTINCT ON: runs.unique's step face (road run.pergroup); D1071 a streamed sorted group: runs.group's
        Op::FirstOfRun(_) => KindId::RunsUnique,
        Op::GroupRun(_) => KindId::RunsGroup,
        Op::Sort(d) => match d.form {
            SortForm::Runs if d.presorted > 0 => KindId::RunsIncremental,
            SortForm::Runs => KindId::RunsSort,
            SortForm::TopK { .. } | SortForm::Walk { .. } => KindId::RunsTopkRows,
        },
        Op::Join(JoinDesc::Build { .. }) => KindId::JoinInner,
        // psql \d's lookup nest as a catalog Probe (decompose `catalog_lookup`): nest.catalog, INNER or LEFT (V4R-142)
        Op::Join(JoinDesc::Probe { catalog: true, .. }) => KindId::NestCatalog,
        Op::Join(JoinDesc::Probe { jointype, .. }) => join_kind(*jointype),
        Op::Join(JoinDesc::Drain { .. }) => KindId::JoinDrain,
        Op::Join(JoinDesc::Merge { .. }) => KindId::MergeJoin,
        Op::Join(JoinDesc::Nest { .. }) => KindId::NestLoop,
        Op::Join(JoinDesc::Memo { .. }) => KindId::NestMemo,
        Op::Join(JoinDesc::Spool) => KindId::NestSpool,
        Op::Window(_) => KindId::WindowAgg,
        Op::SetOp(SetDesc::Iter(_)) => KindId::SetopRecursive,
        Op::SetOp(_) => KindId::SetopSetop,
        Op::SubPlan(_) => KindId::NestSubplan,
        Op::Append(AppendDesc::Merge { .. }) => KindId::RunsMergeappend,
        Op::Append(_) => KindId::SrcAppend,
        Op::Write(w) => write_kind(w.cmd),
        Op::Lock(_) => KindId::WriteLock,
        Op::Srf(s) => match s.place {
            SrfPlace::TargetList => KindId::SrfProjectset,
            // a FROM list of PL / SQL functions only is srf.pl's (props adds srf.pl beside a library function)
            SrfPlace::From { .. }
                if s.functions
                    .iter()
                    .all(|f| gravity_decompose::effects::user_code(f.funcid)) =>
            {
                KindId::SrfPl
            }
            SrfPlace::From { .. } => KindId::SrfFunction,
        },
    }
}

/// An op's kind in a pipeline that drains a grouping group or not (`Gx::drains_grouping`): there a top-k sort orders
/// groups (`runs.topk_groups`), else `step_kind`.
#[must_use]
pub fn op_need(op: &Op<'_>, groups: bool) -> KindId {
    match step_kind(op) {
        KindId::RunsTopkRows if groups => KindId::RunsTopkGroups,
        k => k,
    }
}

/// An op kind remapped by its pipeline: a `MergeAppend` Feed is the merge's (`merged`); by its `end`, a recursive union's
/// identity op the recursive union's, a Material's spool op filling a merge join's inner the merge's (`spool_kind`).
#[must_use]
pub fn pipe_kind(kind: KindId, merged: bool, end: KindId) -> KindId {
    match kind {
        KindId::SrcAppend if merged => KindId::RunsMergeappend,
        KindId::SetopSetop if end == KindId::SetopRecursive => KindId::SetopRecursive,
        KindId::NestSpool if end == KindId::MergeJoin => KindId::MergeJoin,
        kind => kind,
    }
}

