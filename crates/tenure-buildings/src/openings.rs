//! The doors and windows in a building's walls, and its galleries.

use std::collections::BTreeMap;

use crate::catalogue::{
    Align, Axis, Edge, Gallery, GalleryForm, GallerySupport, Level, Part, Position, Row, Rule,
};
use crate::draws::{Place, draw, weighted};
use crate::failure::{Failure, Rejection, require_fit};
use crate::finishes::{Swaps, swap};
use crate::footprint::{Side, Span, Stretch, allowance, selects};
use crate::geometry::{Point, clamp, dot, greatest, least, micro, order, sub};
use crate::names::Names;
use crate::numbers::round;
use crate::ranges::{Floor, Range};
use crate::site::{Frontage, Site};

/// The wall that something is on
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Location {
    pub range: usize,
    /// The place of the wall in its storey, or of a row of posts in its hall
    pub side: usize,
    /// The edge of the site's ring
    pub edge: Option<usize>,
    /// The storey, counted from 1
    pub level: usize,
    /// Counted from 0 along the wall
    pub bay: Option<usize>,
}

impl Location {
    /// Its numbers, to name a choice or a feature by
    pub fn place(&self) -> Place {
        Place {
            range: Some(self.range),
            edge: self.edge,
            storey: Some(self.level),
            bay: self.bay,
        }
    }

    fn is_beside(&self, other: &Self) -> bool {
        self.range == other.range && self.side == other.side
    }
}

/// A door or a window
#[derive(Clone, Debug, PartialEq)]
pub struct Opening<'a> {
    pub location: Location,
    pub row: &'a Row,
    /// The place of its row in the plan
    pub index: usize,
    /// The part's name before a finish or a state replaces it
    pub part: &'a str,
    /// How far its middle is along the wall
    pub centre: f64,
    pub width: f64,
    /// Heights above the storey's floor
    pub sill: f64,
    pub head: f64,
    /// How far it is in front of the wall
    pub out: f64,
    /// The place of its entrance in the site's entrances
    pub entrance: Option<usize>,
    /// The establishment that has it as a shop
    pub establishment: Option<&'a str>,
}

/// A part of a wall whose openings are all at one distance from it
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Run {
    pub start: f64,
    pub end: f64,
    pub out: f64,
}

/// A gallery along a wall
#[derive(Clone, Debug, PartialEq)]
pub struct Balcony<'a> {
    pub location: Location,
    pub spec: &'a Gallery,
    pub bays: usize,
    pub runs: Vec<Run>,
}

/// A stretch of a wall that a row of openings is for
struct Target<'a, 'b> {
    location: Location,
    row: &'a Row,
    index: usize,
    wall: &'b Side,
    floor: &'b Floor<'a>,
    /// The same wall on the ground floor
    original: &'b Side,
    start: f64,
    end: f64,
}

/// The most openings that a building can have, which is also the most stretches of wall that its rows
/// can be for, and the most openings in one run of a row. Real ones have far
/// fewer, and a faulty package could ask for enough to use up the memory.
const MOST: usize = 100_000;
const MOST_IN_RUN: f64 = 1000.0;

fn too_many() -> Failure {
    Failure::Faulty("Too many openings".to_owned())
}

/// The part that a name stands for once its replacements have applied, with the name of that part
pub fn resolve_part<'a>(
    parts: &'a Names<Part>,
    swaps: &Swaps<'a>,
    name: &'a str,
) -> Result<(&'a str, &'a Part), Rejection> {
    let id = swap(&swaps.parts, name);
    let part = parts.get(id);
    let part = part.ok_or_else(|| Rejection(format!("Unknown part {id}")))?;
    Ok((id, part))
}

/// The width of an opening whose parts can't all stretch
fn fixed_width(parts: &[&Part], height: f64) -> Result<Option<f64>, Rejection> {
    let mut width = None;
    for part in parts {
        let [x, y, _] = part.size;
        require_fit(
            part.stretch.contains(&Axis::Y) || micro(y) == micro(height),
            "Fixed part height does not fit",
        )?;
        if !part.stretch.contains(&Axis::X) {
            require_fit(
                width.is_none_or(|width| micro(width) == micro(x)),
                "Incompatible fixed widths",
            )?;
            width = Some(x);
        }
    }
    Ok(width)
}

/// A stretch of a wall that a selector chooses
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Eligible {
    /// The edge of the site's ring that its start is on
    pub edge: Option<usize>,
    pub start: f64,
    pub end: f64,
}

/// The stretches of a wall that a row or a placement is for. Spans that meet are joined.
pub fn eligible<'a>(
    spans: impl IntoIterator<Item = &'a Span>,
    selector: Edge,
    sill: f64,
    clearance: f64,
) -> Vec<Eligible> {
    let mut found: Vec<Eligible> = Vec::new();
    for span in spans {
        if !selects(span, selector, sill, clearance) {
            continue;
        }
        match found.last_mut() {
            Some(last) if micro(last.end) == micro(span.start) => last.end = span.end,
            _ => found.push(Eligible {
                edge: span.edge,
                start: span.start,
                end: span.end,
            }),
        }
    }
    found
}

impl Row {
    /// The part round each of its openings. An empty name is none.
    pub(crate) fn surround(&self) -> Option<&str> {
        self.surround.as_deref().filter(|name| !name.is_empty())
    }
}

impl Level {
    /// Whether a storey, counted from 1, is one of these
    pub(crate) fn includes(self, storey: usize) -> bool {
        match self {
            Level::Storey(level) => level.get() == storey as u64,
            Level::Group(_) => storey > 1,
        }
    }
}

fn targets<'a, 'b>(
    ranges: &'b [Range<'a>],
    rule: &'a Rule<Row>,
) -> Result<Vec<Target<'a, 'b>>, Failure> {
    let mut found = Vec::new();
    for range in ranges {
        for floor in &range.floors {
            for (index, row) in rule.rows.iter().enumerate() {
                if !row.storey.includes(floor.level) {
                    continue;
                }
                require_fit(
                    row.head > row.sill && micro(row.head) <= micro(floor.height),
                    "Opening outside storey",
                )?;
                for (side, wall) in floor.sides.iter().enumerate() {
                    let (sill, clearance) = (floor.base + row.sill, row.clearance.unwrap_or(0.0));
                    let stretches = eligible(&wall.spans, row.edge, sill, clearance);
                    found.extend(stretches.into_iter().map(|stretch| Target {
                        location: Location {
                            range: range.index,
                            side,
                            edge: stretch.edge,
                            level: floor.level,
                            bay: None,
                        },
                        row,
                        index,
                        wall,
                        floor,
                        original: &range.floors[0].sides[side],
                        start: stretch.start,
                        end: stretch.end,
                    }));
                }
                if found.len() > MOST {
                    return Err(too_many());
                }
            }
        }
    }
    Ok(found)
}

impl<'a> Target<'a, '_> {
    fn is_overlapped_by(&self, opening: &Opening) -> bool {
        opening.location.is_beside(&self.location)
            && opening.location.level == self.location.level
            && opening.sill < self.row.head
            && opening.head > self.row.sill
            && opening.centre + opening.width / 2.0 > self.start
            && opening.centre - opening.width / 2.0 < self.end
    }

    fn opening(&self, part: &'a str, centre: f64, width: f64, out: f64) -> Opening<'a> {
        let mut spans = self.wall.spans.iter();
        let place = micro(centre);
        let span = spans.find(|span| place >= micro(span.start) && place <= micro(span.end));
        Opening {
            location: Location {
                edge: span.and_then(|span| span.edge),
                ..self.location
            },
            row: self.row,
            index: self.index,
            part,
            centre,
            width,
            sill: self.row.sill,
            head: self.row.head,
            out,
            entrance: None,
            establishment: None,
        }
    }

    /// Whether the site's door onto a court goes here
    fn has_court_door(&self) -> bool {
        self.row.edge == Edge::Court && self.location.level == 1 && self.row.sill == 0.0
    }
}

/// What the openings of a building are chosen from
struct Openings<'a, 'b> {
    parts: &'a Names<Part>,
    site: &'a Site,
    court_door: Option<Point>,
    swaps: &'b Swaps<'a>,
}

impl<'a> Openings<'a, '_> {
    fn part(&self, name: &'a str) -> Result<&'a Part, Rejection> {
        Ok(resolve_part(self.parts, self.swaps, name)?.1)
    }

    /// The parts of an ordinary opening in a row
    fn parts_of(&self, row: &'a Row) -> Result<Vec<&'a Part>, Rejection> {
        let names = [Some(row.part.as_str()), row.surround()];
        names.into_iter().flatten().map(|n| self.part(n)).collect()
    }

    /// The doors that the site requires
    fn reserve(&self, targets: &[Target<'a, '_>]) -> Result<Vec<Opening<'a>>, Rejection> {
        let mut doors = Vec::new();
        if let Some(place) = self.court_door {
            let mut courts = targets.iter().filter(|target| target.has_court_door());
            courts.try_for_each(|target| self.court_door(target, place, &mut doors))?;
            require_fit(!doors.is_empty(), "Missing court door")?;
        }
        for entrance in 0..self.site.entrances.len() {
            let door = self.entrance(targets, entrance)?;
            for other in &doors {
                if !door.location.is_beside(&other.location) {
                    continue;
                }
                let apart = (other.centre - door.centre).abs() - (other.width + door.width) / 2.0;
                require_fit(
                    micro(apart) >= micro(greatest(door.row.pier, other.row.pier)),
                    "Conflicting required doors",
                )?;
            }
            doors.push(door);
        }
        Ok(doors)
    }

    /// Adds the door onto a court if it is on this wall.
    fn court_door(
        &self,
        target: &Target<'a, '_>,
        place: [f64; 2],
        doors: &mut Vec<Opening<'a>>,
    ) -> Result<(), Rejection> {
        let (row, wall) = (target.row, target.wall);
        let delta = sub(place, wall.a);
        let x = dot(delta, wall.axis);
        if dot(delta, wall.out).abs() > 1e-5 || x < target.start || x > target.end {
            return Ok(());
        }
        let least_width = row.minimum_width.unwrap_or(0.0);
        let width = fixed_width(&self.parts_of(row)?, row.head)?;
        let width = width.unwrap_or_else(|| greatest(1.0, least_width));
        let margin = width / 2.0 + greatest(row.pier, row.margin.unwrap_or(0.0));
        require_fit(
            doors.is_empty()
                && width >= least_width
                && x >= target.start + margin - 1e-6
                && x <= target.end - margin + 1e-6,
            "Court door does not fit",
        )?;
        doors.push(target.opening(&row.part, x, width, 0.0));
        Ok(())
    }

    /// The door of one of the site's entrances
    fn entrance(
        &self,
        targets: &[Target<'a, '_>],
        entrance: usize,
    ) -> Result<Opening<'a>, Rejection> {
        let door = self.site.entrances[entrance].door;
        let door = door.ok_or_else(|| Rejection("Unmatched entrance".to_owned()))?;
        let mut found = Vec::new();
        for target in targets {
            let Some(reserve) = &target.row.reserve else {
                continue;
            };
            if target.location.level != 1 {
                continue;
            }
            // The spans on the door's street, and how far along the wall the door is by each
            let mut places = target.wall.spans.iter().filter_map(|span| {
                let [a, b] = span.offsets.filter(|_| span.street == Some(door.street))?;
                let u = (door.distance - a) / (b - a);
                if !(-1e-9..=1.0 + 1e-9).contains(&u) {
                    return None;
                }
                Some((span, span.start + u * (span.end - span.start)))
            });
            let half = reserve.width / 2.0;
            let place = places.find(|&(_, x)| {
                micro(x - half) >= micro(target.start) && micro(x + half) <= micro(target.end)
            });
            let Some((span, x)) = place else {
                continue;
            };
            let fixed = fixed_width(&[self.part(&reserve.part)?], target.row.head)?;
            require_fit(
                fixed.is_none_or(|width| width == 0.0 || micro(width) == micro(reserve.width)),
                "Door width does not fit",
            )?;
            let opening = target.opening(&reserve.part, x, reserve.width, 0.0);
            found.push(Opening {
                location: Location {
                    edge: span.edge,
                    ..opening.location
                },
                entrance: Some(entrance),
                sill: 0.0,
                ..opening
            });
        }
        require_fit(found.len() == 1, "Entrance needs exactly one reservation")?;
        Ok(found.remove(0))
    }

    /// The gallery of a row, over the shops of the storeys below. `u` chooses its form.
    fn gallery(
        &self,
        target: &Target<'a, '_>,
        spec: &'a Gallery,
        below: &[Opening],
        u: f64,
    ) -> Result<Balcony<'a>, Rejection> {
        let (start, end) = (target.start + spec.inset, target.end - spec.inset);
        let shops = below.iter().filter(|o| o.row.shop && o.entrance.is_none());
        let mut shops = shops.map(|o| (o.location.level, o.index)).peekable();
        let first = shops.peek().copied();
        let bays = shops.filter(|&shop| Some(shop) == first).count();
        require_fit(bays > 0 && start < end, "Gallery needs shops below")?;

        let (wall, base) = (target.wall, target.floor.base);
        let joists = spec.support == GallerySupport::Joists;
        let (support, clearance) = if joists {
            (base - 0.16, spec.clearance)
        } else {
            (self.site.floor, 0.0)
        };
        let stretch = Stretch {
            start,
            end,
            clearance,
            used: [wall.a, wall.b].map(|p| target.original.reach(p)),
            ..Stretch::whole(wall)
        };
        let fits = |z, stretch| {
            let allowed = allowance(self.site, wall, z, stretch);
            require_fit(
                micro(allowed) >= micro(spec.depth),
                "Gallery exceeds clearance",
            )
        };
        fits(support, stretch)?;
        if !joists {
            let stretch = Stretch {
                clearance: spec.clearance,
                used: [0.0, 0.0],
                ..stretch
            };
            fits(base, stretch)?;
        }

        let weights = spec.choices.iter().map(|choice| choice.weight.get() as f64);
        let choice = &spec.choices[weighted(&weights.collect::<Vec<_>>(), u)?];
        // The bays that are walled in
        let enclosed = match choice.form {
            GalleryForm::Open => 0..0,
            GalleryForm::Enclosed => 0..bays,
            GalleryForm::Partial => {
                require_fit(bays > 1, "Partial gallery needs two bays")?;
                let share = round(bays as f64 * choice.fraction.unwrap_or(0.0));
                let count = clamp(share, 1.0, (bays - 1) as f64) as usize;
                let first = match choice.position {
                    Some(Position::Left) => 0,
                    Some(Position::Right) => bays - count,
                    Some(Position::Centre) | None => (bays - count) / 2,
                };
                first..first + count
            }
        };
        let mut runs: Vec<Run> = Vec::new();
        for i in 0..bays {
            let out = if enclosed.contains(&i) {
                spec.depth
            } else {
                0.0
            };
            let next = start + ((i + 1) as f64 * (end - start)) / bays as f64;
            match runs.last_mut() {
                Some(last) if last.out == out => last.end = next,
                last => {
                    let start = last.map_or(start, |last| last.end);
                    runs.push(Run {
                        start,
                        end: next,
                        out,
                    });
                }
            }
        }
        Ok(Balcony {
            location: target.location,
            spec,
            bays,
            runs,
        })
    }

    /// Fills a run with the openings of a row, round those that are there. Openings that don't fit
    /// are tried again with one fewer.
    fn fill(
        &self,
        target: &Target<'a, '_>,
        run: Run,
        blocked: &[Opening],
        below: &[Opening],
        spacing: f64,
    ) -> Result<Vec<Opening<'a>>, Failure> {
        let row = target.row;
        let free = free_runs(target, run, blocked);
        let total = free.iter().fold(0.0, |sum, r| sum + r.end - r.start);
        let fixed = fixed_width(&self.parts_of(row)?, row.head - row.sill)?;
        let centres = row.align.map(|align| {
            let below = below.iter();
            let below = below.filter(|o| o.location.level + 1 == target.location.level);
            let centres = below.flat_map(|o| match align {
                Align::Below => vec![o.centre],
                Align::Pairs => vec![o.centre - o.width / 4.0, o.centre + o.width / 4.0],
            });
            let mut centres: Vec<_> = centres.filter(|&x| x >= run.start && x < run.end).collect();
            centres.sort_by(|&a, &b| order(a, b));
            centres
        });
        let least_width = row.minimum_width.unwrap_or(0.0);
        let count = centres.as_ref().map_or_else(
            || {
                let wanted = greatest(0.0, round((total - row.pier) / spacing));
                let least_pitch = greatest(1e-6, fixed.unwrap_or(least_width) + row.pier);
                least(wanted, (total / least_pitch).floor())
            },
            |centres| centres.len() as f64,
        );
        if count > MOST_IN_RUN {
            return Err(too_many());
        }
        for count in (1..=count as usize).rev() {
            let mut found: Vec<Opening> = Vec::new();
            // Aligned openings are already placed.
            let slots = match centres {
                Some(_) => vec![0; free.len()],
                None => allocate(&free, count, total)?,
            };
            for (r, slots) in free.iter().zip(slots) {
                let aligned = centres.as_ref().map(|centres| -> Vec<f64> {
                    let centres = centres.iter().copied();
                    centres.filter(|&x| x >= r.start && x <= r.end).collect()
                });
                let slots = aligned.as_ref().map_or(slots, Vec::len);
                if slots == 0 {
                    continue;
                }
                let piers = (slots - 1) as f64 * row.pier;
                let width = (r.end - r.start - r.left - r.right - piers) / slots as f64;
                for j in 0..slots {
                    let (x, available) = match &aligned {
                        Some(aligned) => {
                            let x = aligned[j];
                            let previous = if j > 0 {
                                aligned[j - 1]
                            } else {
                                f64::NEG_INFINITY
                            };
                            let next = aligned.get(j + 1).copied().unwrap_or(f64::INFINITY);
                            let sides = [
                                2.0 * (x - r.start - r.left),
                                2.0 * (r.end - r.right - x),
                                x - previous - row.pier,
                                next - x - row.pier,
                            ];
                            (x, sides.into_iter().fold(f64::INFINITY, least))
                        }
                        None => {
                            let along = j as f64 * (width + row.pier);
                            (r.start + r.left + width / 2.0 + along, width)
                        }
                    };
                    let door = row
                        .gallery
                        .as_ref()
                        .and_then(|gallery| gallery.door.as_deref())
                        .filter(|door| !door.is_empty());
                    let door = door.filter(|_| found.is_empty() && run.out == 0.0);
                    let size = match door {
                        Some(door) => fixed_width(&[self.part(door)?], row.head)?,
                        None => fixed,
                    };
                    let width = size.unwrap_or(available);
                    if micro(width) <= 0.0
                        || micro(width) > micro(available)
                        || micro(width) < micro(least_width)
                    {
                        break;
                    }
                    let mut opening = target.opening(door.unwrap_or(&row.part), x, width, run.out);
                    if door.is_some() {
                        opening.sill = 0.0;
                    }
                    found.push(opening);
                }
            }
            if found.len() == count {
                return Ok(found);
            }
            require_fit(centres.is_none(), "Aligned openings do not fit")?;
        }
        Ok(Vec::new())
    }
}

/// A part of a run between the openings that are there
struct Free {
    start: f64,
    end: f64,
    /// How much of each end to keep clear
    left: f64,
    right: f64,
}

fn free_runs(target: &Target, run: Run, blocked: &[Opening]) -> Vec<Free> {
    let row = target.row;
    let gallery = row.gallery.as_ref().map_or(0.0, |gallery| gallery.margin);
    let margin = greatest(greatest(row.pier, row.margin.unwrap_or(0.0)), gallery);
    let (mut start, mut left) = (run.start, margin);
    let mut free = Vec::new();
    let mut blocked: Vec<_> = blocked.iter().collect();
    blocked.sort_by(|a, b| order(a.centre, b.centre));
    for opening in blocked {
        let first = opening.centre - opening.width / 2.0;
        let last = first + opening.width;
        if last <= run.start || first >= run.end {
            continue;
        }
        let gap = greatest(opening.row.pier, row.pier);
        if first > start {
            free.push(Free {
                start,
                end: first,
                left,
                right: gap,
            });
        }
        start = greatest(start, last);
        left = gap;
    }
    if run.end > start {
        free.push(Free {
            start,
            end: run.end,
            left,
            right: margin,
        });
    }
    free
}

/// How many openings each free part has, in proportion to its length. Those left over go to the
/// parts whose shares were rounded down the most. Shares of more than the count, or without a limit,
/// come only from lengths that no real wall has.
fn allocate(free: &[Free], count: usize, total: f64) -> Result<Vec<usize>, Failure> {
    let share = |r: &Free| (count as f64 * (r.end - r.start)) / total;
    let shares: Vec<_> = free.iter().map(share).collect();
    let whole: f64 = shares.iter().map(|share| share.floor()).sum();
    if !whole.is_finite() || whole > count as f64 {
        return Err(too_many());
    }
    let mut counts: Vec<_> = shares.iter().map(|share| share.floor() as usize).collect();
    let left = count - whole as usize;
    let mut places: Vec<_> = (0..free.len()).collect();
    places.sort_by(|&a, &b| order(shares[b] % 1.0, shares[a] % 1.0));
    for i in places.into_iter().take(left) {
        counts[i] += 1;
    }
    Ok(counts)
}

/// Works out the openings and the galleries of a building's ranges. `court_door` is the door that the
/// site requires onto a court, or `None` to leave it out.
pub fn plan_openings<'a>(
    parts: &'a Names<Part>,
    site: &'a Site,
    court_door: Option<Point>,
    rule: &'a Rule<Row>,
    ranges: &[Range<'a>],
    swaps: &Swaps<'a>,
) -> Result<(Vec<Opening<'a>>, Vec<Balcony<'a>>), Failure> {
    let plan = Openings {
        parts,
        site,
        court_door,
        swaps,
    };
    let targets = targets(ranges, rule)?;
    let mut openings = plan.reserve(&targets)?;
    let mut galleries = Vec::new();
    for target in &targets {
        let (row, location) = (target.row, target.location);
        if court_door.is_some() && target.has_court_door() {
            continue;
        }
        let random = |purpose: &str| {
            let place = Place {
                bay: None,
                ..location.place()
            };
            draw(site.seed, &format!("row.{}.{purpose}", target.index), place)
        };
        let spacing = row.spacing.sample(random("spacing"));
        let blocked = openings.iter().filter(|o| target.is_overlapped_by(o));
        let blocked: Vec<_> = blocked.cloned().collect();
        let below = openings.iter().filter(|o| {
            o.location.is_beside(&location)
                && o.location.level < location.level
                && o.centre >= target.start
                && o.centre <= target.end
        });
        let mut below: Vec<_> = below.cloned().collect();
        below.sort_by_key(|o| std::cmp::Reverse(o.location.level));
        let mut runs = vec![Run {
            start: target.start,
            end: target.end,
            out: 0.0,
        }];
        if let Some(spec) = &row.gallery {
            let gallery = plan.gallery(target, spec, &below, random("gallery"))?;
            runs.clone_from(&gallery.runs);
            galleries.push(gallery);
        }
        let before = openings.len();
        for run in runs {
            openings.extend(plan.fill(target, run, &blocked, &below, spacing)?);
            if openings.len() > MOST {
                return Err(too_many());
            }
        }
        let added = (openings.len() - before) as u64;
        require_fit(
            added >= row.minimum_count.map_or(0, |count| count.get()),
            "Too few openings",
        )?;
    }
    number_bays(&mut openings);
    assign_shops(site, &mut openings);
    Ok((openings, galleries))
}

/// Counts the openings of each row along each wall, apart from the entrances.
fn number_bays(openings: &mut [Opening]) {
    let mut bays = BTreeMap::new();
    for opening in openings.iter_mut().filter(|o| o.entrance.is_none()) {
        let Location {
            range, side, level, ..
        } = opening.location;
        let bay = bays.entry((range, side, level, opening.index)).or_insert(0);
        opening.location.bay = Some(*bay);
        *bay += 1;
    }
}

/// Gives each establishment a shop: first those that have a place on the frontage, then the others.
fn assign_shops<'a>(site: &'a Site, openings: &mut [Opening<'a>]) {
    let mut establishments: Vec<_> = site.establishments.iter().collect();
    establishments.sort_by(|a, b| {
        let placed = b.frontage.is_some().cmp(&a.frontage.is_some());
        placed.then_with(|| a.id.encode_utf16().cmp(b.id.encode_utf16()))
    });
    for establishment in establishments {
        let shop = openings.iter_mut().find(|o| {
            let place = |frontage: Frontage| {
                o.location.edge == Some(frontage.edge) && o.location.bay == Some(frontage.bay)
            };
            o.row.shop
                && o.entrance.is_none()
                && o.establishment.is_none()
                && establishment.frontage.is_none_or(place)
        });
        if let Some(shop) = shop {
            // The client takes an empty name for none.
            shop.establishment = Some(establishment.id.as_str()).filter(|id| !id.is_empty());
        }
    }
}

#[cfg(test)]
mod tests {
    #[cfg(target_arch = "wasm32")]
    use wasm_bindgen_test::wasm_bindgen_test as test;

    use super::*;

    #[test]
    fn openings_are_shared_out_by_length_unless_it_is_enormous() {
        let shared = |count, ends: &[[f64; 2]]| {
            let part = |&[start, end]: &[f64; 2]| Free {
                start,
                end,
                left: 0.0,
                right: 0.0,
            };
            let free: Vec<_> = ends.iter().map(part).collect();
            let total = free.iter().map(|r| r.end - r.start).sum();
            allocate(&free, count, total)
        };
        assert_eq!(shared(4, &[[0.0, 1.0], [2.0, 4.0]]), Ok(vec![1, 3]));
        assert_eq!(shared(1, &[[0.0, 1e308]]), Ok(vec![1]));
        assert_eq!(shared(2, &[[0.0, 1e308]]), Err(too_many()));
        let free = Free {
            start: 0.0,
            end: 3.0,
            left: 0.0,
            right: 0.0,
        };
        assert_eq!(allocate(&[free], 2, 2.0), Err(too_many()));
    }
}
