//! Things that stand in a town, with what makes it quick to tell whether a shape is on one of them.

use tenure_buildings::catalogue::Part;
use tenure_buildings::failure::Failure;
use tenure_buildings::geometry::{Point, overlap};
use tenure_buildings::names::Names;
use tenure_town::town::{Object, Work};

use crate::access::{Bounds, bounds, footprint};
use crate::effort::Effort;
use crate::tree::Tree;

/// More than rounding can put a shape outside the ring that it is in
pub(crate) const MARGIN: f64 = 1e-3;
/// The most shapes that are compared one by one before they go in a tree
const LOOSE: usize = 32;
/// How many barriers share a box. The panels of a fence follow one another in the list of works, so
/// a box of eight is hardly larger than one of them.
const GROUP: usize = 8;

/// The space on the plan that something takes
#[derive(Clone, Copy, Debug)]
pub(crate) enum Shape<'a> {
    Ring(&'a [Point]),
    Square([Point; 4]),
}

impl AsRef<[Point]> for Shape<'_> {
    fn as_ref(&self) -> &[Point] {
        match self {
            Self::Ring(ring) => ring,
            Self::Square(corners) => corners,
        }
    }
}

/// Shapes that new ones have to keep clear of, and that new ones are added to
#[derive(Default)]
pub(crate) struct Crowd<'a> {
    shapes: Vec<(Bounds, Shape<'a>)>,
    /// Trees of the first shapes, each with the place of its first. Each has more shapes than the next,
    /// so there are few of them.
    trees: Vec<(usize, Tree)>,
    /// How many shapes are in trees
    sorted: usize,
}

impl<'a> Crowd<'a> {
    pub(crate) fn add(&mut self, shape: Shape<'a>) {
        self.shapes.push((bounds(shape.as_ref(), 0.0), shape));
        let count = self.shapes.len();
        if count - self.sorted < LOOSE {
            return;
        }
        let mut start = self.sorted;
        while let Some((from, _)) = self
            .trees
            .pop_if(|(from, _)| start - *from <= count - start)
        {
            start = from;
        }
        let boxes = self.shapes[start..].iter().map(|&(bounds, _)| bounds);
        self.trees.push((start, Tree::new(boxes)));
        self.sorted = count;
    }

    pub(crate) fn len(&self) -> usize {
        self.shapes.len()
    }

    /// Whether a shape is on one of them
    pub(crate) fn blocks(&self, shape: &[Point], effort: &mut Effort) -> Result<bool, Failure> {
        let area = bounds(shape, MARGIN);
        for (start, tree) in &self.trees {
            for i in effort.about(tree, &area)? {
                if meets(shape, self.shapes[start + i].1, effort)? {
                    return Ok(true);
                }
            }
        }
        for (bounds, other) in &self.shapes[self.sorted..] {
            if !bounds.apart(&area) && meets(shape, *other, effort)? {
                return Ok(true);
            }
        }
        Ok(false)
    }
}

/// Whether two shapes share more than a boundary
pub(crate) fn meets(shape: &[Point], other: Shape, effort: &mut Effort) -> Result<bool, Failure> {
    let other = other.as_ref();
    effort.compare(1, other.len() as u64)?;
    Ok(overlap(shape, other))
}

/// Whether an outdoor object would block a path. Others are part of the ground, overhead, or
/// structures of their own.
fn is_barrier(part: &str) -> bool {
    matches!(
        part,
        "fence"
            | "hurdle"
            | "end-post"
            | "hedge"
            | "low-wall"
            | "beans"
            | "herbs"
            | "vegetables"
            | "sapling"
            | "fruit-tree"
            | "willow"
            | "scrub"
            | "reeds"
            | "ditch"
            | "woodshed"
            | "workshop"
            | "laundry"
            | "water-tub"
            | "chopping-block"
            | "hen"
            | "privy"
            | "hay-cart"
            | "trough"
            | "horse"
            | "bench"
            | "cart"
            | "cask"
            | "compost"
            | "dung"
            | "haystack"
            | "hitching-rail"
            | "millstone"
            | "pig"
            | "pigsty"
            | "stable"
            | "stack"
            | "woodpile"
    ) || part.starts_with("field-")
}

/// What the client knows of the space that parts take. There can be no parts.
pub(crate) type Parts<'a> = Option<&'a Names<Part>>;

/// The space that an object takes
pub(crate) fn outline_of(object: &Object, parts: Parts) -> [Point; 4] {
    let [x, y, _] = object.position;
    let part = object.part.as_deref().unwrap_or_default();
    footprint(parts, part, [x, y], object.axis, object.scale)
}

/// The space that a part takes if it would block a path
pub(crate) fn barrier(parts: Parts, part: &str, at: Point, axis: Point) -> Option<[Point; 4]> {
    is_barrier(part).then(|| footprint(parts, part, at, axis, None))
}

/// The space that a work takes if it would block a path
pub(crate) fn barrier_of(work: &Work, parts: Parts) -> Option<[Point; 4]> {
    match work {
        Work::Object(object) if object.part.as_deref().is_some_and(is_barrier) => {
            Some(outline_of(object, parts))
        }
        _ => None,
    }
}

/// The barriers among a town's works. They keep only their places in the list, and their shapes are
/// worked out again when they are needed.
pub(crate) struct Barriers {
    places: Vec<u32>,
    groups: Tree,
}

impl Barriers {
    /// Finds the barriers among the works at some places.
    pub(crate) fn new(
        works: &[Work],
        places: impl IntoIterator<Item = usize>,
        parts: Parts,
        effort: &mut Effort,
    ) -> Result<Self, Failure> {
        let mut found = Vec::new();
        let mut boxes: Vec<Bounds> = Vec::new();
        for place in places {
            effort.spend(200, 1)?;
            let Some(shape) = barrier_of(&works[place], parts) else {
                continue;
            };
            let around = bounds(&shape, 0.0);
            if found.len() % GROUP == 0 {
                boxes.push(around);
            } else if let Some(group) = boxes.last_mut() {
                *group = group.with(&around);
            }
            found.push(u32::try_from(place).unwrap_or(u32::MAX));
        }
        Ok(Self {
            places: found,
            groups: Tree::new(boxes),
        })
    }

    /// Visits the barriers whose boxes meet one, until the visitor says to stop. Gives whether it did.
    pub(crate) fn visit(
        &self,
        works: &[Work],
        area: &Bounds,
        parts: Parts,
        effort: &mut Effort,
        visitor: &mut Visitor,
    ) -> Result<bool, Failure> {
        for group in effort.search(&self.groups, area)? {
            let first = group * GROUP;
            let last = self.places.len().min(first + GROUP);
            effort.spend(200, (last - first) as u64)?;
            for &place in &self.places[first..last] {
                let Some(shape) = barrier_of(&works[place as usize], parts) else {
                    continue;
                };
                let around = bounds(&shape, 0.0);
                if around.meet(area) && visitor(&around, shape, effort)? {
                    return Ok(true);
                }
            }
        }
        Ok(false)
    }
}

/// What is done with each of some shapes, given the box round it. It says whether to stop there.
pub(crate) type Visitor<'v> =
    dyn FnMut(&Bounds, [Point; 4], &mut Effort) -> Result<bool, Failure> + 'v;
