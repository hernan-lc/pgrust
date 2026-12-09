//! The regroup overlay data (moved from gravity_lowerv4::ops::group::regroup;
//! construction stays there).
use gravity_decompose::ops::shared::agg::GroupDecl;
use mcx::PgVec;

pub struct Overlay<'g, 'p> {
    pub groups: PgVec<'g, GroupDecl<'p>>,
    /// The streamed groups (D1071) by their `Op::GroupRun` index, each re-declared or `None`.
    pub streams: PgVec<'g, Option<GroupDecl<'p>>>,
}

impl<'g, 'p> Overlay<'g, 'p> {
    /// The re-declared group whose records pipeline `life` produces, if any.
    pub fn group(&self, life: gravity_program::LifeId) -> Option<&GroupDecl<'p>> {
        self.groups.iter().find(|g| g.producer == life)
    }

    /// The re-declared streamed group `Op::GroupRun(i)` runs, if any.
    pub fn stream(&self, i: usize) -> Option<&GroupDecl<'p>> {
        self.streams.get(i)?.as_ref()
    }
}

