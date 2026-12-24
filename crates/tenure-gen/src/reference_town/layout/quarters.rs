//! The quarters: groups of blocks between streets of any shape that share out one list of lots.
//!
//! The lots with a block or a place of their own go there. The others of each kind, the widest kind
//! first, are spread over the blocks in proportion to the lots that each has room for. Each block is then
//! cut into its lots, and one that has no place for some of them gives them up to the other blocks, for
//! some rounds. What fills the frontage that is left comes last.

use std::collections::BTreeMap;

use tenure_core::document::Id;
use tenure_core::geom::{Location, Point, locate};
use tenure_core::random::{Purpose, Seed, Stream, text_key};

use super::super::{Error, In, Lot, Quarter, QuarterReport};
use super::buildings::check_shape;
use super::land::Taken;
use super::plots::{self, Laid, Segments};
use super::{Builder, fault, parcel_id};
use crate::block::{self, Cut, Enclosed, Kind, LOTS, ListFault, Wanted};
use crate::strip::LEAST_SIZE;

/// The purpose of the draws that share out the lots of a quarter.
const SHARES: Purpose = Purpose(2);

/// The number of values that a draw has, which is one lot of its kind.
const WHOLE: u64 = 1 << 16;

/// The most times that lots are shared out between the blocks.
const ROUNDS: usize = 6;

/// The most times that a block is cut to fill what is left of its frontage.
const FILLS: usize = 6;

/// The kind from which the identifiers of open ground are made.
const OPEN: &str = "open";

/// The depth of the lots with which the room in a block is measured if none in the list has a depth, in
/// decimetres.
const USUAL_DEPTH: u32 = 300;

/// Adds the blocks of `quarter`, which are among `enclosed`, and their lots, and takes their land.
pub(super) fn add(
    builder: &mut Builder<'_>,
    quarter: &Quarter,
    enclosed: &Enclosed,
    segments: &Segments<'_>,
    taken: &mut Taken,
) -> Result<(), Error> {
    let mut sharing = Sharing::new(quarter, enclosed, segments)?;
    sharing.share()?;
    sharing.fill()?;
    for block in 0..sharing.blocks.len() {
        let (laid, report) = sharing.laid(block)?;
        let before = builder.buildings_left_out.len();
        plots::place(builder, &laid, segments, taken)?;
        sharing.check_buildings(block, &laid, &builder.buildings_left_out[before..])?;
        builder.quarter_reports.push(report);
    }
    Ok(())
}

/// Some lots of the list of a quarter, or its filler, which is the last entry.
struct Entry<'a> {
    /// Its kind, by its place among the kinds.
    kind: usize,
    lot: &'a Lot,
    width: u32,
    /// The block that they have to be in, by its place in the quarter, if there is only one. It is the one with
    /// their place in it, or the only one along their street, or else the one that they are given.
    home: Option<usize>,
    /// The street that they are along, by its place among those that lots are tied to, if they are.
    street: Option<usize>,
    at: Option<Point>,
}

/// A stretch of a street beside a block.
struct Along {
    /// The segments of the street that are beside the block.
    segments: Vec<usize>,
    /// The length of the rows of lots along them, in decimetres.
    room: u64,
}

/// A block of a quarter, and its share of the lots.
struct Share<'a> {
    id: String,
    ring: &'a [Point],
    /// The width of all the lots of a usual size that it has room for, in decimetres.
    room: u64,
    /// The width of lots that it has not got room for.
    limit: u64,
    /// The width that it last gave up for lots that have to be there.
    given: u64,
    /// Whether it has been cut and had no place for some lots.
    was_full: bool,
    /// Its stretch of each street that lots are tied to.
    along: Vec<Along>,
    /// For each kind, two draws below [`WHOLE`]: how near it is to being given one more, and where in
    /// its list the lots of the kind start.
    draws: Vec<[u64; 2]>,
    /// Its lots, by their entries, in the order of its list.
    lots: Vec<usize>,
    /// The block, cut into those.
    cut: Option<Cut>,
}

/// The lots of a quarter, being shared out.
struct Sharing<'a> {
    quarter: &'a Quarter,
    segments: &'a Segments<'a>,
    kinds: Vec<&'a str>,
    entries: Vec<Entry<'a>>,
    blocks: Vec<Share<'a>>,
}

impl<'a> Sharing<'a> {
    fn new(
        quarter: &'a Quarter,
        enclosed: &'a Enclosed,
        segments: &'a Segments<'a>,
    ) -> Result<Self, Error> {
        let of = |what: String| fault(format!("the quarter `{}` {what}", quarter.id));
        let mut found: Vec<usize> = Vec::with_capacity(quarter.blocks.len());
        for block in &quarter.blocks {
            let id = format!("{}-{}", quarter.id, block.id);
            let place = plots::find(enclosed, &id, block.inside)?;
            if let Some(other) = found.iter().position(|&other| other == place) {
                let other = &quarter.blocks[other].id;
                return Err(of(format!(
                    "has one block as both `{other}` and `{}`",
                    block.id
                )));
            }
            found.push(place);
        }
        if found.is_empty() {
            return Err(of("has no blocks".into()));
        }
        if plots::is_sized(&quarter.open) {
            return Err(of(
                "has open ground with an identifier, a width or a depth".into()
            ));
        }

        let lots = quarter.lots.iter().map(|lots| &lots.lot);
        let lots = lots.chain(quarter.filler.iter().map(|filler| &filler.lot));
        for building in lots.chain([&quarter.open]).flat_map(|lot| &lot.buildings) {
            check_shape(
                &format!("a building of the quarter `{}`", quarter.id),
                building,
            )?;
        }

        let mut streets: Vec<&str> = Vec::new();
        let mut kinds: Vec<&str> = Vec::new();
        let mut place_of = |kind: &'a str| {
            let place = kinds.iter().position(|&other| other == kind);
            place.unwrap_or_else(|| {
                kinds.push(kind);
                kinds.len() - 1
            })
        };
        let mut entries = Vec::with_capacity(quarter.lots.len() + 1);
        for lots in &quarter.lots {
            let kind = lots.kind.as_str();
            let of = |what: String| of(format!("has `{kind}` lots {what}"));
            if kind == OPEN {
                return Err(of(taken_name()));
            }
            if lots.count > 1 && lots.lot.id.is_some() {
                return Err(of("that all have one identifier".into()));
            }
            let (home, street, at) = match &lots.place {
                In::Any => (None, None, None),
                In::Block(name) => {
                    let block = quarter.blocks.iter().position(|block| block.id == *name);
                    let block = block.ok_or_else(|| {
                        of(format!(
                            "in the block `{name}`, which is not one of its own"
                        ))
                    })?;
                    (Some(block), None, None)
                }
                In::Street(name) => {
                    let street = streets.iter().position(|street| street == name);
                    let street = street.unwrap_or_else(|| {
                        streets.push(name);
                        streets.len() - 1
                    });
                    (None, Some(street), None)
                }
                In::Place(at) => {
                    if lots.count > 1 {
                        return Err(of("that are all at one place".into()));
                    }
                    let mut rings = found.iter().map(|&n| &enclosed.blocks[n].ring);
                    let block = rings.position(|ring| locate(*at, ring) != Location::Outside);
                    let block =
                        block.ok_or_else(|| of("at a place in none of its blocks".into()))?;
                    (Some(block), None, Some(*at))
                }
            };
            entries.push(Entry {
                kind: place_of(kind),
                lot: &lots.lot,
                width: width(&lots.lot).ok_or_else(|| of(too_small()))?,
                home,
                street,
                at,
            });
        }
        if let Some(filler) = &quarter.filler {
            if filler.lot.id.is_some() {
                return Err(of("has filler with an identifier".into()));
            }
            if filler.kind == OPEN {
                return Err(of(format!("has `{OPEN}` lots {}", taken_name())));
            }
            let what = || of(format!("has `{}` lots {}", filler.kind, too_small()));
            entries.push(Entry {
                kind: place_of(&filler.kind),
                lot: &filler.lot,
                width: width(&filler.lot).ok_or_else(what)?,
                home: None,
                street: None,
                at: None,
            });
        }

        let mut sharing = Self {
            quarter,
            segments,
            kinds,
            entries,
            blocks: Vec::with_capacity(found.len()),
        };
        let size = sharing.usual_size();
        for (block, place) in quarter.blocks.iter().zip(found) {
            let id = format!("{}-{}", quarter.id, block.id);
            let share = sharing.block(id, &enclosed.blocks[place], size, &streets)?;
            sharing.blocks.push(share);
        }
        for (n, street) in streets.iter().enumerate() {
            let blocks = sharing.blocks.iter().enumerate();
            let mut beside = blocks.filter(|(_, share)| !share.along[n].segments.is_empty());
            let Some((first, _)) = beside.next() else {
                return Err(of(format!("has no block along the street `{street}`")));
            };
            if beside.next().is_none() {
                let entries = sharing.entries.iter_mut();
                for entry in entries.filter(|entry| entry.street == Some(n)) {
                    entry.home = Some(first);
                }
            }
        }
        Ok(sharing)
    }

    /// The average width and depth of the lots of the list.
    fn usual_size(&self) -> (u32, u32) {
        let lots = || self.quarter.lots.iter().filter(|lots| lots.count > 0);
        let average = |sizes: &mut dyn Iterator<Item = (usize, Option<u32>)>| {
            let sizes = sizes.filter_map(|(count, size)| Some((count as u64, u64::from(size?))));
            let (count, sum) = sizes.fold((0, 0), |(count, sum), (n, size)| {
                (count + n, sum + n * size)
            });
            u32::try_from(sum.checked_div(count)?).ok()
        };
        let width = average(&mut lots().map(|lots| (lots.count, lots.lot.width)));
        let depth = average(&mut lots().map(|lots| (lots.count, lots.lot.depth)));
        (width.unwrap_or(LEAST_SIZE), depth.unwrap_or(USUAL_DEPTH))
    }

    /// The block `id`, which is `found`, with no lots. The room in it is measured with lots of the size
    /// `size`, and `streets` are the streets that lots are tied to.
    fn block(
        &self,
        id: String,
        found: &'a block::Block,
        (width, depth): (u32, u32),
        streets: &[&str],
    ) -> Result<Share<'a>, Error> {
        let usual = Kind {
            width: (width, width),
            depth: (depth, depth),
            weight: 1,
        };
        let mut stream = Stream::new(Seed(self.quarter.seed), text_key(&id), 0, LOTS);
        let cut = block::cut(&found.ring, &self.segments.streets, &[usual], &mut stream);
        let cut = cut.map_err(|_| no_ring(&id))?;
        let lots = || cut.lots.iter().filter(|lot| lot.kind.is_some());
        let room: u64 = lots().map(|lot| u64::from(lot.width())).sum();
        let along = streets.iter().map(|&street| {
            let is_of = |&segment: &usize| self.segments.of[segment] == street;
            let segments: Vec<usize> = found.streets.iter().copied().filter(is_of).collect();
            let streets = &self.segments.streets;
            let is_along = |lot: &&block::Lot| {
                let street = lot.street(streets);
                street.is_some_and(|street| segments.contains(&street))
            };
            let along = lots().filter(is_along);
            let room = along.map(|lot| u64::from(lot.width())).sum();
            Along { segments, room }
        });
        let draws = self.kinds.iter().map(|kind| {
            let key = text_key(&format!("{id}-{kind}"));
            let mut stream = Stream::new(Seed(self.quarter.seed), key, 0, SHARES);
            [stream.below(WHOLE), stream.below(WHOLE)]
        });
        Ok(Share {
            room,
            limit: narrowed(room) + 1,
            given: 0,
            was_full: false,
            along: along.collect(),
            draws: draws.collect(),
            lots: Vec::new(),
            cut: None,
            ring: &found.ring,
            id,
        })
    }

    /// The width of the lots of the block `share`, in decimetres.
    fn load(&self, share: &Share<'_>) -> u64 {
        let widths = share.lots.iter().map(|&lot| self.entries[lot].width);
        widths.map(u64::from).sum()
    }

    /// The block that the next lot of `entry` goes to, if one has room for it. A block that the lots there
    /// already leave room in comes before one where they would have to be narrower, and that before one
    /// that had no place for a lot. Of those alike, it is the one with the fewest lots of its kind for the
    /// room that it has, or for its length along the street that the lot is tied to.
    fn choose(&self, entry: usize) -> Option<usize> {
        let Entry {
            kind,
            width,
            street,
            ..
        } = self.entries[entry];
        let width = u64::from(width);
        let mut best: Option<(usize, u8, u64, u64)> = None;
        for (n, share) in self.blocks.iter().enumerate() {
            let load = self.load(share) + width;
            // The width along the street, or in the block, and the room there.
            let (wide, room) = if let Some(along) = street {
                let tied = share.lots.iter().map(|&lot| &self.entries[lot]);
                let tied = tied.filter(|other| other.street == street);
                let tied: u64 = tied.map(|other| u64::from(other.width)).sum();
                (tied + width, share.along[along].room)
            } else {
                (load, share.room)
            };
            if load >= share.limit || room == 0 || wide > narrowed(room) {
                continue;
            }
            let rank = if share.was_full {
                2
            } else {
                u8::from(load > share.room || wide > room)
            };
            let alike = share
                .lots
                .iter()
                .filter(|&&lot| self.entries[lot].kind == kind);
            let count = alike.count() as u64 * WHOLE + share.draws[kind][0];
            let is_better = best.is_none_or(|(_, other, others, space)| {
                rank < other || (rank == other && count * space < others * room)
            });
            if is_better {
                best = Some((n, rank, count, room));
            }
        }
        best.map(|(n, ..)| n)
    }

    /// Shares out the lots of the list and cuts each block into its own.
    fn share(&mut self) -> Result<(), Error> {
        // The lots that have no block yet, by their entries.
        let mut waiting: Vec<usize> = Vec::new();
        for (entry, lots) in self.quarter.lots.iter().enumerate() {
            let lots = std::iter::repeat_n(entry, lots.count);
            match self.entries[entry].home {
                Some(block) => self.blocks[block].lots.extend(lots),
                None => waiting.extend(lots),
            }
        }
        // Those that have to be in a block that has no room for them.
        let mut missing: Vec<usize> = Vec::new();
        for _ in 0..ROUNDS {
            // Those with the fewest places that they can be are first, and then the widest.
            waiting.sort_by_key(|&entry| {
                let Entry { street, width, .. } = self.entries[entry];
                (street.is_none(), std::cmp::Reverse(width), entry)
            });
            let mut left = Vec::new();
            for entry in waiting {
                match self.choose(entry) {
                    Some(block) => {
                        let share = &mut self.blocks[block];
                        share.lots.push(entry);
                        share.cut = None;
                    }
                    None => left.push(entry),
                }
            }
            waiting = left;
            if self.cut_blocks(&mut waiting, &mut missing)? {
                break;
            }
        }
        // Every block is cut in the end, so that what is missing and the frontage that is left are right.
        while !self.cut_blocks(&mut waiting, &mut missing)? {}
        missing.extend(waiting);
        if missing.is_empty() {
            Ok(())
        } else {
            Err(self.no_room(&missing))
        }
    }

    /// Cuts the blocks whose lots have changed, and gives whether each had places for all of its lots. One that
    /// has not gives up those with no place to `moved`. For those that have to be there it gives up others,
    /// twice as much of them each time, and if it has no others, those lots themselves, to `missing`.
    fn cut_blocks(
        &mut self,
        moved: &mut Vec<usize>,
        missing: &mut Vec<usize>,
    ) -> Result<bool, Error> {
        let mut are_cut = true;
        for n in 0..self.blocks.len() {
            if self.blocks[n].cut.is_some() {
                continue;
            }
            self.put_in_order(n);
            let misfits = match self.cut(n, &self.blocks[n].lots)? {
                Ok(cut) => {
                    self.blocks[n].cut = Some(cut);
                    continue;
                }
                Err(misfits) => misfits,
            };
            are_cut = false;
            let load = self.load(&self.blocks[n]);
            let entries = &self.entries;
            let share = &mut self.blocks[n];
            share.limit = share.limit.min(load);
            share.was_full = true;
            let has_to_stay = |lot: usize| entries[lot].home.is_some();
            let mut goes = vec![false; share.lots.len()];
            // The width to be given up for the lots that stay.
            let mut owed: u64 = 0;
            for &place in &misfits {
                if has_to_stay(share.lots[place]) {
                    owed += u64::from(entries[share.lots[place]].width);
                } else {
                    goes[place] = true;
                }
            }
            if owed > 0 {
                owed = owed.max(2 * share.given);
                share.given = owed;
            }
            for (place, &lot) in share.lots.iter().enumerate().rev() {
                if owed > 0 && !goes[place] && !has_to_stay(lot) {
                    goes[place] = true;
                    owed = owed.saturating_sub(u64::from(entries[lot].width));
                }
            }
            let to = if goes.contains(&true) {
                &mut *moved
            } else {
                for &place in &misfits {
                    goes[place] = true;
                }
                // Without them it can have others again.
                share.limit = narrowed(share.room) + 1;
                share.was_full = false;
                share.given = 0;
                &mut *missing
            };
            for (lot, goes) in std::mem::take(&mut share.lots).into_iter().zip(goes) {
                if goes {
                    to.push(lot);
                } else {
                    share.lots.push(lot);
                }
            }
        }
        Ok(are_cut)
    }

    /// Puts the lots of the block `n` in the order of its list, with those of each kind spaced evenly.
    fn put_in_order(&mut self, n: usize) {
        let entries = &self.entries;
        let share = &mut self.blocks[n];
        share.lots.sort_unstable();
        let mut counts = vec![0_u64; self.kinds.len()];
        for &lot in &share.lots {
            counts[entries[lot].kind] += 1;
        }
        let mut before = vec![0_u64; self.kinds.len()];
        let mut lots: Vec<(u64, usize)> = Vec::with_capacity(share.lots.len());
        for &lot in &share.lots {
            let kind = entries[lot].kind;
            let along = before[kind] * WHOLE + share.draws[kind][1];
            lots.push((along * WHOLE / counts[kind], lot));
            before[kind] += 1;
        }
        lots.sort_unstable();
        share.lots = lots.into_iter().map(|(_, lot)| lot).collect();
    }

    /// The block `n` cut into `lots`, or else those of them that it has no place for, by their places in
    /// the list.
    fn cut(&self, n: usize, lots: &[usize]) -> Result<Result<Cut, Vec<usize>>, Error> {
        let share = &self.blocks[n];
        let wanted = lots.iter().map(|&lot| {
            let entry = &self.entries[lot];
            Wanted {
                width: entry.width,
                depth: entry.lot.depth,
                at: entry.at,
                along: entry
                    .street
                    .map(|street| share.along[street].segments.as_slice()),
            }
        });
        let wanted: Vec<Wanted<'_>> = wanted.collect();
        match block::cut_listed(share.ring, &self.segments.streets, &wanted) {
            Ok(cut) => Ok(Ok(cut)),
            Err(ListFault::NoPlace(misfits)) => Ok(Err(misfits)),
            Err(ListFault::Ring(_)) => Err(no_ring(&share.id)),
        }
    }

    /// Adds as many lots of the filler to each block as it has places for.
    fn fill(&mut self) -> Result<(), Error> {
        if self.quarter.filler.is_none() {
            return Ok(());
        }
        let filler = self.entries.len() - 1;
        let width = self.entries[filler].width;
        for n in 0..self.blocks.len() {
            // The most lots of it that there are places for, and the fewest that there are not.
            let (mut count, mut fails) = (0, None);
            for _ in 0..FILLS {
                let share = &self.blocks[n];
                let next = match fails {
                    Some(fails) => usize::midpoint(count, fails),
                    None => {
                        let cut = share.cut.iter();
                        count + cut.map(|cut| self.places(cut, width)).sum::<usize>()
                    }
                };
                if next == count {
                    break;
                }
                let listed = share.lots.iter().filter(|&&lot| lot != filler);
                let mut lots: Vec<usize> = listed.copied().collect();
                lots.extend(std::iter::repeat_n(filler, next));
                if let Ok(cut) = self.cut(n, &lots)? {
                    count = next;
                    self.blocks[n].lots = lots;
                    self.blocks[n].cut = Some(cut);
                } else {
                    fails = Some(next);
                }
            }
        }
        Ok(())
    }

    /// The number of lots `width` wide, or up to a fifth narrower, that the open ground of `cut` has places for.
    /// The segments of one street that a piece of it fronts are one gap.
    fn places(&self, cut: &Cut, width: u32) -> usize {
        let open = cut.lots.iter();
        let open = open.filter(|lot| lot.kind.is_none() && !lot.has_passage());
        let places = open.map(|lot| {
            let mut gaps: BTreeMap<&str, u32> = BTreeMap::new();
            for front in &lot.frontage {
                *gaps.entry(self.segments.of[front.street]).or_default() += front.to - front.from;
            }
            let places = gaps.values().map(|gap| (gap + width / 5) / width);
            places.sum::<u32>() as usize
        });
        places.sum()
    }

    /// The error that the quarter has no room for `lots`, by their entries.
    fn no_room(&self, lots: &[usize]) -> Error {
        let mut missing = Vec::new();
        for (entry, of) in self.quarter.lots.iter().enumerate() {
            let count = lots.iter().filter(|&&lot| lot == entry).count();
            if count > 0 {
                let place = match &of.place {
                    In::Any => String::new(),
                    In::Block(block) => format!(" in the block `{block}`"),
                    In::Street(street) => format!(" along `{street}`"),
                    In::Place(at) => format!(" at ({}, {})", at.x, at.y),
                };
                missing.push(format!("{count} `{}`{place}", of.kind));
            }
        }
        let widths = lots.iter().map(|&lot| u64::from(self.entries[lot].width));
        let cuts = self.blocks.iter().filter_map(|share| share.cut.as_ref());
        let left: u32 = cuts.flat_map(gaps).sum();
        fault(format!(
            "the quarter `{}` has no room for {}, which need {} dm of frontage, and has {left} dm left \
             over",
            self.quarter.id,
            missing.join(", "),
            widths.sum::<u64>()
        ))
    }

    /// Checks that none of `left_out`, the buildings that the lots of the block `n` have no room for, is on a
    /// lot of the list. The block is `laid`.
    fn check_buildings(&self, n: usize, laid: &Laid<'_>, left_out: &[String]) -> Result<(), Error> {
        for (lot, (parcel, _)) in laid.cut.lots.iter().zip(&laid.lots) {
            let entry = lot.kind.map(|place| self.blocks[n].lots[place]);
            let Some(entry) = entry.filter(|&entry| entry < self.quarter.lots.len()) else {
                continue;
            };
            let of_lot = format!("{parcel}-building");
            if let Some(building) = left_out.iter().find(|id| id.starts_with(&of_lot)) {
                return Err(fault(format!(
                    "the quarter `{}` has a `{}` lot with no room for its building `{building}`",
                    self.quarter.id, self.quarter.lots[entry].kind
                )));
            }
        }
        Ok(())
    }

    /// The block `n`, which is cut, with its lots as they are described, and its report.
    fn laid(&self, n: usize) -> Result<(Laid<'a>, QuarterReport), Error> {
        let share = &self.blocks[n];
        let Some(cut) = share.cut.clone() else {
            return Err(no_ring(&share.id));
        };
        // The lots of each kind are numbered in the order of the list.
        let mut counts = vec![0; self.kinds.len()];
        let mut parcels: Vec<(Id, &'a Lot)> = Vec::with_capacity(share.lots.len());
        for &lot in &share.lots {
            let Entry { kind, lot, .. } = self.entries[lot];
            counts[kind] += 1;
            let of = format!("{}-{}", share.id, self.kinds[kind]);
            parcels.push((parcel_id(lot, &of, counts[kind])?, lot));
        }
        let mut open = 0;
        let described = |lot: &block::Lot| -> Result<(Id, &'a Lot), Error> {
            match lot.kind {
                Some(place) => Ok(parcels[place].clone()),
                None => {
                    open += 1;
                    let lot = &self.quarter.open;
                    Ok((parcel_id(lot, &format!("{}-{OPEN}", share.id), open)?, lot))
                }
            }
        };
        let lots = cut.lots.iter().map(described);
        let lots = lots.collect::<Result<Vec<_>, _>>()?;

        let is_filler = |lot: usize| lot == self.quarter.lots.len();
        let listed = self.kinds.iter().enumerate().map(|(kind, name)| {
            let of_kind = |&&lot: &&usize| self.entries[lot].kind == kind && !is_filler(lot);
            let count = share.lots.iter().filter(of_kind).count();
            ((*name).to_owned(), count)
        });
        let fronts = cut.lots.iter().flat_map(|lot| &lot.frontage);
        let report = QuarterReport {
            quarter: self.quarter.id.clone(),
            block: share.id.clone(),
            lots: listed.filter(|&(_, count)| count > 0).collect(),
            filler: share.lots.iter().filter(|&&lot| is_filler(lot)).count(),
            open,
            frontage: fronts.map(|front| front.to - front.from).sum(),
            gaps: gaps(&cut).sum(),
        };
        let laid = Laid {
            id: share.id.clone(),
            mark: self.quarter.mark,
            external: None,
            cut,
            lots,
        };
        Ok((laid, report))
    }
}

/// The lengths of street that open ground of `cut` fronts, other than by a passage.
fn gaps(cut: &Cut) -> impl Iterator<Item = u32> + '_ {
    let open = cut.lots.iter();
    let open = open.filter(|lot| lot.kind.is_none() && !lot.has_passage());
    open.flat_map(|lot| &lot.frontage)
        .map(|front| front.to - front.from)
}

/// The width of `lot`, if it has one and is wide and deep enough to be a lot.
fn width(lot: &Lot) -> Option<u32> {
    let is_deep = lot.depth.is_none_or(|depth| depth >= LEAST_SIZE);
    lot.width.filter(|&width| width >= LEAST_SIZE && is_deep)
}

/// The width of the lots that fit in rows `room` long if they are as narrow as they can be, which is a fifth
/// narrower than they are described.
fn narrowed(room: u64) -> u64 {
    room * 5 / 4
}

/// What is wrong with lots of the kind [`OPEN`].
fn taken_name() -> String {
    "whose name open ground has".into()
}

/// What is wrong with lots that have no [`width`].
fn too_small() -> String {
    format!("that are not at least {LEAST_SIZE} dm wide and deep")
}

fn no_ring(block: &str) -> Error {
    fault(format!("the block `{block}` does not have a simple ring"))
}
