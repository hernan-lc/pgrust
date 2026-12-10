//! Shim: Pipes itself lives in gravity_lowerv4_vocab::pipes; the site-numbering
//! fns and spool/rerun re-exports below stay in gravity_lowerv4.
use gravity_decompose::ops::shared::append::AppendDesc;
use gravity_decompose::{Op, PipelineNode};
use gravity_program::SiteDesc;

use crate::face::kinds::Face;
use crate::frame::px::Px;
use crate::graph::Gx;
use crate::rerun::params::NestExt;

pub use gravity_lowerv4_vocab::pipes::Pipes;

pub(crate) use crate::lifetime::material::spool_fill;
pub(crate) use crate::rerun::spool::form::{
    spool_pull, LOUD_CHILD, MANY_READERS, PGRC_CHILD, REFILL_CHILD,
};

/// Exec admit pairs the program's source sites with the graph's sources in this view's walk order (exec admit.rs `sources`:
/// a pipeline's source, then its nest inners depth-first) where two share a relation and index, so an owner's site takes
/// its number before its inner's: the inner's make (a step's) runs before the owner's `Mechs::new` numbers the owner's.
/// `reserve_site` holds a number for pipeline `key` (a program pipeline, or an inner's view index); `place_site` fills it.
pub(crate) fn reserve_site(px: &mut Px<'_, '_>, key: usize) {
    if !px
        .ext::<NestExt>(Face::Nest)
        .is_some_and(|x| x.sites.iter().any(|s| s.0 == key))
    {
        let n = px.add_site(SiteDesc::none_in(px.arena));
        px.ext_mut::<NestExt>(Face::Nest).sites.push((key, n)); // alloc: Program
    }
}

/// Pipeline `key`'s site `d` numbered: the number `reserve_site` held for it, else the next.
pub(crate) fn place_site(px: &mut Px<'_, '_>, key: usize, d: SiteDesc) -> usize {
    match px
        .ext::<NestExt>(Face::Nest)
        .and_then(|x| x.sites.iter().position(|s| s.0 == key))
    {
        Some(i) => {
            let n = px.ext_mut::<NestExt>(Face::Nest).sites.swap_remove(i).1;
            px.sites[n] = d;
            n
        }
        None => px.add_site(d),
    }
}

/// M8-NEST S2b (nest/inner_arms.rs): the settled union pipeline `k` feeds (its `Feed`) or is the emit of, when a nest or
/// nested SubPlan inner is that emit (its first op `Union { slot, children }`, its life its last feed's: decompose append.rs
/// `settle_arms`): `(emit, slot, the feeds in arm order)`. Graph.rs names such a feed's source nest.loop (it reads nothing).
/// Not a union the nest's rerun set refills at every re-open (S2r, rerun/union_arms.rs `refilled`), nor one no set re-runs
/// under a nest with no parameters (S2k, `kept`, D3782), nor one filled once (D3773, `filled_once`): the eager form's.
pub(crate) fn inner_union(gx: &Gx<'_, '_>, k: usize) -> Option<(usize, u8, Vec<usize>)> {
    union_in_inner(gx, k).filter(|u| {
        !crate::rerun::union_arms::refilled(gx, u)
            && !crate::rerun::union_arms::kept(gx, u)
            && !crate::rerun::union_arms::filled_once(gx, u)
    })
}

/// `inner_union`'s search: the settled union a nest or nested SubPlan inner emits that pipeline `k` feeds or emits.
pub(crate) fn union_in_inner(gx: &Gx<'_, '_>, k: usize) -> Option<(usize, u8, Vec<usize>)> {
    let ps = gx.pipelines();
    let feed = |q: usize, s: u8| {
        ps[q]
            .ops
            .iter()
            .any(|op| matches!(op, Op::Append(AppendDesc::Feed { slot, .. }) if *slot == s))
    };
    if k < ps.len()
        && !ps[k]
            .ops
            .iter()
            .any(|op| matches!(op, Op::Append(AppendDesc::Feed { .. })))
    {
        return None;
    }
    let arms = |e: usize, p: &PipelineNode<'_>| {
        let Some(Op::Append(AppendDesc::Union { slot, children, .. })) = p.ops.first() else {
            return None;
        };
        let last = gx
            .life_of(e, *slot)
            .map(|l| l.0 as usize)
            .filter(|&l| l < ps.len())?;
        let mut f: Vec<usize> = (0..=last)
            .rev()
            .filter(|&q| feed(q, *slot))
            .take(*children as usize)
            .collect(); // alloc: Program
        f.reverse();
        (f.len() == *children as usize && f.last() == Some(&last)).then_some((e, *slot, f))
    };
    let inners = ps.inners();
    inners
        .iter()
        .enumerate()
        .map(|(i, x)| (ps.len() + i, x.1))
        .filter(|&(e, _)| k < ps.len() || e == k)
        .find_map(|(e, p)| arms(e, p).filter(|a| a.0 == k || a.2.contains(&k)))
}
