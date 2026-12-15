use super::{LenderPlace, Step};
use std::{ops::Range, rc::Rc};

/// A persistent set over a function's sorted read places. Split the index at
/// its midpoint and share untouched subtrees; empty and full ranges need no
/// allocation. In particular, a statement that adds one independent field
/// to a long live suffix does not copy any of the other fields.
#[derive(Clone, Default)]
enum LiveSet {
    #[default]
    Empty,
    Full,
    Split(Rc<[Self; 2]>),
}

impl LiveSet {
    fn same(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Empty, Self::Empty) | (Self::Full, Self::Full) => true,
            (Self::Split(left), Self::Split(right)) => Rc::ptr_eq(left, right),
            _ => false,
        }
    }

    fn children(&self) -> (&Self, &Self) {
        match self {
            Self::Split(nodes) => (&nodes[0], &nodes[1]),
            _ => (self, self),
        }
    }

    fn with_children(&self, left: Self, right: Self) -> Self {
        match (&left, &right) {
            (Self::Empty, Self::Empty) => Self::Empty,
            (Self::Full, Self::Full) => Self::Full,
            _ => {
                let (old_left, old_right) = self.children();
                if left.same(old_left) && right.same(old_right) {
                    self.clone()
                } else {
                    Self::Split(Rc::new([left, right]))
                }
            }
        }
    }

    fn union(&self, other: &Self) -> Self {
        match (self, other) {
            (Self::Full, _) | (_, Self::Empty) => self.clone(),
            (Self::Empty, _) | (_, Self::Full) => other.clone(),
            (Self::Split(left), Self::Split(right)) => {
                if Rc::ptr_eq(left, right) {
                    self.clone()
                } else {
                    self.with_children(left[0].union(&right[0]), left[1].union(&right[1]))
                }
            }
        }
    }

    fn update(&self, bounds: Range<usize>, range: &Range<usize>, present: bool) -> Self {
        if range.end <= bounds.start || bounds.end <= range.start {
            return self.clone();
        }
        match (self, present) {
            (Self::Empty, false) | (Self::Full, true) => return self.clone(),
            _ => {}
        }
        if range.start <= bounds.start && bounds.end <= range.end {
            return if present { Self::Full } else { Self::Empty };
        }
        let mid = bounds.start + bounds.len() / 2;
        let (left, right) = self.children();
        self.with_children(
            left.update(bounds.start..mid, range, present),
            right.update(mid..bounds.end, range, present),
        )
    }

    fn contains_owner(&self, places: &[LenderPlace], owner: crate::Span) -> bool {
        match self {
            Self::Empty => false,
            Self::Full => places
                .binary_search_by_key(&owner, |place| place.owner)
                .is_ok(),
            Self::Split(nodes) => {
                let (left, right) = places.split_at(places.len() / 2);
                (owner <= left[left.len() - 1].owner && nodes[0].contains_owner(left, owner))
                    || (owner >= right[0].owner && nodes[1].contains_owner(right, owner))
            }
        }
    }

    fn any(&self, places: &[LenderPlace], pred: &mut impl FnMut(&LenderPlace) -> bool) -> bool {
        match self {
            Self::Empty => false,
            Self::Full => places.iter().any(pred),
            Self::Split(nodes) => {
                let (left, right) = places.split_at(places.len() / 2);
                nodes[0].any(left, pred) || nodes[1].any(right, pred)
            }
        }
    }
}

pub(super) struct LiveSets {
    places: Vec<LenderPlace>,
    after: Vec<LiveSet>,
}

impl LiveSets {
    pub(super) fn new(steps: &[Step]) -> Self {
        let places: Vec<_> = steps
            .iter()
            .flat_map(Step::live_reads)
            .collect::<std::collections::BTreeSet<_>>()
            .into_iter()
            .collect();
        let bounds = 0..places.len();
        let mut after = vec![LiveSet::Empty; steps.len()];
        if !places.is_empty() {
            // `after[pred]` is the union of the before-sets of its successors.
            // Compute each before-set transiently from `after[index]`: kill
            // the definition, then add local reads. As after-sets only grow,
            // before-sets do too, so earlier contributions need no removal.
            // Schedule every step once to seed those local reads.
            let mut pending: Vec<_> = (0..steps.len()).rev().collect();
            let mut queued = vec![true; steps.len()];
            while let Some(index) = pending.pop() {
                queued[index] = false;
                let step = &steps[index];
                if step.previous.is_empty() {
                    // No predecessor needs this before-set. The step's own
                    // after-set still receives its successors' contributions.
                    continue;
                }
                let mut before = after[index].clone();
                if let Some(owner) = step.definition {
                    let start = places.partition_point(|place| place.owner < owner);
                    let end = start + places[start..].partition_point(|place| place.owner == owner);
                    if start < end {
                        before = before.update(bounds.clone(), &(start..end), false);
                    }
                }
                for read in step.live_reads() {
                    let index = places
                        .binary_search(&read)
                        .expect("every read has a place index");
                    before = before.update(bounds.clone(), &(index..index + 1), true);
                }
                for &previous in &step.previous {
                    let merged = after[previous].union(&before);
                    if !merged.same(&after[previous]) {
                        after[previous] = merged;
                        if !queued[previous] {
                            pending.push(previous);
                            queued[previous] = true;
                        }
                    }
                }
            }
        }
        Self { places, after }
    }

    pub(super) fn contains_owner(&self, index: usize, owner: crate::Span) -> bool {
        self.after[index].contains_owner(&self.places, owner)
    }

    pub(super) fn any(&self, index: usize, mut matches: impl FnMut(&LenderPlace) -> bool) -> bool {
        self.after[index].any(&self.places, &mut matches)
    }

    pub(super) fn for_each(&self, index: usize, mut visit: impl FnMut(&LenderPlace)) {
        self.any(index, |place| {
            visit(place);
            false
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Span;
    use crate::semantics::model::{ReferenceAuthority, ReferenceProjection, ReferenceProvenance};
    use std::collections::HashSet;

    fn span(start: usize) -> Span {
        Span {
            file: 0,
            start,
            end: start + 1,
        }
    }

    fn field(owner: Span, name: String) -> LenderPlace {
        ReferenceProvenance {
            owner,
            authority: ReferenceAuthority::ReadOnly,
            external_lender: false,
            lender_parameter: None,
            parent_observer: None,
            path: vec![ReferenceProjection::Field(name)],
            lifetime_end: None,
        }
        .into()
    }

    #[test]
    fn field_suffixes_share() {
        fn retained(count: usize) -> usize {
            fn visit(set: &LiveSet, seen: &mut HashSet<*const [LiveSet; 2]>) {
                if let LiveSet::Split(nodes) = set
                    && seen.insert(Rc::as_ptr(nodes))
                {
                    for child in nodes.iter() {
                        visit(child, seen);
                    }
                }
            }
            let holder = span(0);
            let steps: Vec<_> = (0..count)
                .map(|index| Step {
                    projected_read: Some(field(holder, format!("field{:04}", index * 37 % count))),
                    previous: vec![index + 1],
                    ..Step::default()
                })
                .chain(std::iter::once(Step::default()))
                .collect();
            let live = LiveSets::new(&steps);
            for (index, read) in steps[..count].iter().enumerate() {
                let place = read.projected_read.as_ref().unwrap();
                assert!(live.any(index + 1, |live| live.overlaps(place)));
                assert!(!live.any(index, |live| live.overlaps(place)));
            }
            let mut seen = HashSet::new();
            for set in &live.after {
                visit(set, &mut seen);
            }
            seen.len() + live.places.len() + live.after.len()
        }
        let small = retained(128);
        assert!(retained(256) < 3 * small);
    }

    #[test]
    fn loop_field_kill() {
        let owner = span(0);
        let old = field(owner, "old".into());
        let new = field(owner, "new".into());
        let entry_only = field(owner, "entry-only".into());
        // The loop can read old on its next iteration; the replacement arm
        // must not propagate its later read of new into the old value.
        let steps = [
            Step {
                projected_read: Some(entry_only.clone()),
                ..Step::default()
            },
            Step {
                projected_read: Some(old.clone()),
                previous: vec![0, 2],
                ..Step::default()
            },
            Step {
                previous: vec![1],
                ..Step::default()
            },
            Step {
                definition: Some(owner),
                previous: vec![2],
                ..Step::default()
            },
            Step {
                projected_read: Some(new.clone()),
                previous: vec![3],
                ..Step::default()
            },
        ];
        let live = LiveSets::new(&steps);
        // Expected fixed point, in step order: old, old, old, new, empty.
        for index in 0..steps.len() {
            assert_eq!(live.any(index, |place| place.overlaps(&old)), index < 3);
            assert_eq!(live.any(index, |place| place.overlaps(&new)), index == 3);
            assert!(!live.any(index, |place| place.overlaps(&entry_only)));
        }
    }
}
