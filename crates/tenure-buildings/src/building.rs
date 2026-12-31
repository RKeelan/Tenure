//! Generates a building: chooses the plan that suits its site, and draws it at both levels of
//! detail.

use std::sync::Arc;

use crate::catalogue::{Candidate, Catalogue, Edge, Row, Rule, When};
use crate::draw_parts::draw_parts;
use crate::drawing::{Builder, Detail, Drawing, Vertex, vertex};
use crate::draws::{Place, draw, weighted};
use crate::failure::{Failure, Rejection, require_fit};
use crate::finishes::{Factors, Swaps, choose_finish, swaps};
use crate::footprint::{Footprint, Side, matches, orient, sides};
use crate::geometry::{at, greatest, least, micro, order};
use crate::openings::{Balcony, Opening, eligible, plan_openings};
use crate::parts::{Attachment, plan_parts, wall_point};
use crate::ranges::{MOST_STOREYS, Range, plan_ranges, too_many_storeys};
use crate::shell::{cap, draw_shell, foundation};
use crate::site::{Site, Stage};

/// What is drawn for a site
#[derive(Clone, Debug, PartialEq)]
pub struct Building<'a> {
    pub site: &'a Site,
    pub form: Form<'a>,
    /// Why each rule, and each number of storeys, that was tried before `form` doesn't suit the site
    pub diagnostics: Vec<Diagnostic<'a>>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Form<'a> {
    /// A building that follows one of the package's plans
    Planned(Box<Planned<'a>>),
    /// A plain block, which is the same at every distance. It stands for a building that no plan
    /// suits, for one under construction, and for a ruin.
    Massing(Drawing<'a>),
    /// Nothing, because there is no structure or its footprint is unsound
    Omitted,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Planned<'a> {
    pub plan: Plan<'a>,
    pub near: Drawing<'a>,
    pub middle: Drawing<'a>,
}

/// The choices that a building was drawn from
#[derive(Clone, Debug, PartialEq)]
pub struct Plan<'a> {
    /// The place of its rule among those for its kind
    pub rule: usize,
    /// The place that was drawn among the weights of the rule's grades, if it has them. It isn't
    /// always the place of the grade that was used, which [`GradedRule::grade`] gives.
    ///
    /// [`GradedRule::grade`]: crate::catalogue::GradedRule::grade
    pub grade: Option<usize>,
    pub finish: Option<&'a str>,
    pub storeys: usize,
    /// Whether it does without the door onto a court that its site asks for
    pub court_door_omitted: bool,
    pub(crate) ranges: Vec<Range<'a>>,
    pub(crate) openings: Vec<Opening<'a>>,
    pub(crate) galleries: Vec<Balcony<'a>>,
    pub(crate) parts: Vec<Attachment<'a>>,
}

/// Why something doesn't suit a site. What isn't known by then is `None`.
#[derive(Clone, Debug, PartialEq)]
pub struct Diagnostic<'a> {
    /// The site's id, kind and seed
    pub owner: &'a str,
    pub kind: &'a str,
    pub seed: u32,
    pub reason: String,
    /// The place of the rule among those for its kind
    pub rule: Option<usize>,
    /// The place that was drawn among the weights of the rule's grades, if it has them. It isn't
    /// always the place of the grade that was used, which [`GradedRule::grade`] gives.
    ///
    /// [`GradedRule::grade`]: crate::catalogue::GradedRule::grade
    pub grade: Option<usize>,
    pub finish: Option<&'a str>,
    pub storeys: Option<usize>,
    /// If a drawing exceeds its budget, the key of its last mesh, or else of its last face
    pub feature: Option<Arc<str>>,
    /// The sizes of both drawings, if one exceeds its budget
    pub counts: Option<Counts>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Counts {
    pub near: Size,
    pub middle: Size,
}

/// What a drawing's budget limits
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Size {
    pub triangles: u64,
    pub materials: usize,
}

impl<'a> Building<'a> {
    /// The drawing for a distance, or `None` if the building is omitted
    pub fn drawing(&self, detail: Detail) -> Option<&Drawing<'a>> {
        match (&self.form, detail) {
            (Form::Planned(planned), Detail::Near) => Some(&planned.near),
            (Form::Planned(planned), Detail::Middle) => Some(&planned.middle),
            (Form::Massing(drawing), _) => Some(drawing),
            (Form::Omitted, _) => None,
        }
    }
}

impl Drawing<'_> {
    pub fn size(&self) -> Size {
        Size {
            triangles: self.triangles,
            materials: self.materials.len(),
        }
    }

    /// The key of the last mesh, or of the last face if there are no meshes
    fn last_feature(&self) -> Option<Arc<str>> {
        let mesh = self.instances.last().map(|instance| &instance.key);
        let face = || Some(&self.batches.last()?.features.last()?.key);
        mesh.or_else(face).cloned()
    }
}

/// The numbers of storeys to try, from the one whose usual height is nearest to the site's. If the
/// site says how many it has, that is the only one.
fn counts(f: &Footprint, rule: &Rule<Row>, when: &When) -> Result<Vec<usize>, Failure> {
    let site = f.site;
    let permitted = site.storeys.map(|count| [count, count]).or(site.permitted);
    let [fewest, most] = permitted.unwrap_or([1, 0]).map(u64::from);
    let limits = when.storeys.map(|limits| limits.map(|n| n.get()));
    let [least_of_rule, most_of_rule] = limits.unwrap_or([1, u64::MAX]);
    let listed = rule.storeys.len() as u64;
    let fewest = fewest.max(least_of_rule).max(listed);
    let most = most.min(most_of_rule);
    if fewest > most {
        return Ok(Vec::new());
    }
    let last = rule.storeys.last().ok_or_else(Failure::empty)?;
    let most = if last.repeat { most } else { most.min(listed) };
    if most > MOST_STOREYS as u64 {
        return Err(too_many_storeys());
    }
    let mut found = Vec::new();
    for count in fewest..=most {
        let count = count as usize;
        let delta = if site.storeys.is_some() {
            0.0
        } else {
            match plan_ranges(f, rule, count, true) {
                Ok(ranges) => {
                    let roof = &at(&ranges, 0).roof;
                    micro((roof.eaves + roof.rise - site.floor - site.height).abs())
                }
                Err(Failure::Rejected(_)) => f64::INFINITY,
                Err(fault) => return Err(fault),
            }
        };
        found.push((delta, count));
    }
    // A stable sort leaves equal ones in the order of their numbers of storeys.
    found.sort_by(|(a, _), (b, _)| order(*a, *b));
    Ok(found.into_iter().map(|(_, count)| count).collect())
}

/// A plan that was chosen for a site
struct Choice<'a, 'b> {
    catalogue: &'a Catalogue<Row>,
    f: &'b Footprint<'a>,
    rule: &'a Rule<Row>,
    swaps: Swaps<'a>,
    /// What a diagnostic about it says, without a reason
    info: Diagnostic<'a>,
}

impl<'a> Choice<'a, '_> {
    fn plan(&self, index: usize, storeys: usize) -> Result<Plan<'a>, Failure> {
        let (parts, rule, site) = (&self.catalogue.parts, self.rule, self.f.site);
        let ranges = plan_ranges(self.f, rule, storeys, false)?;
        let lay_out = |court_door| {
            let (openings, galleries) =
                plan_openings(parts, site, court_door, rule, &ranges, &self.swaps)?;
            let attached = plan_parts(parts, self.f, rule, &ranges, &openings, &self.swaps)?;
            Ok((openings, galleries, attached))
        };
        let mut court_door_omitted = false;
        let laid_out = lay_out(site.court_door).or_else(|failure| {
            let is_rejected = matches!(failure, Failure::Rejected(_));
            if !is_rejected || site.court_door.is_none() || !site.court_door_optional {
                return Err(failure);
            }
            court_door_omitted = true;
            lay_out(None)
        });
        let (openings, galleries, parts) = laid_out?;
        Ok(Plan {
            rule: index,
            grade: self.info.grade,
            finish: self.info.finish,
            storeys,
            court_door_omitted,
            ranges,
            openings,
            galleries,
            parts,
        })
    }

    /// Draws a plan with as few of its rule's reductions as its budget allows. Gives the drawing,
    /// and whether it fits the budget.
    fn draw(&self, plan: &Plan<'a>, detail: Detail) -> Result<(Drawing<'a>, bool), Failure> {
        let Catalogue {
            parts,
            materials,
            limits,
            ..
        } = self.catalogue;
        let own = &self.rule.limits;
        let most_triangles = match detail {
            Detail::Near => own.near.unwrap_or(limits.near),
            Detail::Middle => own.middle.unwrap_or(limits.middle),
        };
        let most_materials = own.materials.unwrap_or(limits.materials);
        let reductions = &self.rule.reductions;
        // How many are used, and those that differ. Drawing again with the same one is no use.
        let (mut count, mut different) = (0, Vec::new());
        loop {
            let mut b = Builder::new(
                self.f.site,
                &materials.surfaces,
                &different,
                &self.swaps.surfaces,
            );
            draw_shell(&mut b, &plan.ranges, &plan.openings, &plan.galleries)?;
            draw_parts(&mut b, parts, &plan.parts, &plan.openings, detail)?;
            let mut drawing = b.finish();
            let size = drawing.size();
            let fits = size.triangles <= most_triangles.get()
                && size.materials as u64 <= most_materials.get();
            let mut rest = reductions[count..].iter();
            let next = rest.position(|next| !different.contains(next));
            match next.filter(|_| !fits) {
                Some(repeated) => {
                    count += repeated + 1;
                    different.push(reductions[count - 1]);
                }
                None => {
                    // As the client has it, repeats included
                    drawing.reductions = reductions[..count].to_vec();
                    return Ok((drawing, fits));
                }
            }
        }
    }

    /// Plans and draws the building with a number of storeys. Adds a diagnostic if a drawing
    /// exceeds its budget.
    fn build(
        &self,
        index: usize,
        storeys: usize,
        diagnostics: &mut Vec<Diagnostic<'a>>,
    ) -> Result<Option<Planned<'a>>, Failure> {
        let plan = self.plan(index, storeys)?;
        let (near, near_fits) = self.draw(&plan, Detail::Near)?;
        let (middle, middle_fits) = self.draw(&plan, Detail::Middle)?;
        if near_fits && middle_fits {
            return Ok(Some(Planned { plan, near, middle }));
        }
        let failed = if near_fits { &middle } else { &near };
        diagnostics.push(Diagnostic {
            reason: "Drawing exceeds budget".to_owned(),
            storeys: Some(storeys),
            feature: failed.last_feature(),
            counts: Some(Counts {
                near: near.size(),
                middle: middle.size(),
            }),
            ..self.info.clone()
        });
        Ok(None)
    }
}

/// Tries a rule with each number of storeys that it can have on a site. Adds a diagnostic for each
/// that doesn't fit, and one if the rule itself doesn't.
fn try_rule<'a>(
    catalogue: &'a Catalogue<Row>,
    f: &Footprint<'a>,
    index: usize,
    candidate: &'a Candidate<Row>,
    factors: &Factors,
    diagnostics: &mut Vec<Diagnostic<'a>>,
) -> Result<Option<Planned<'a>>, Failure> {
    let mut info = Diagnostic {
        rule: Some(index),
        ..diagnostic(f.site, "")
    };
    let mut tried = || {
        let site = f.site;
        let when = match candidate {
            Candidate::Plain(rule) => &rule.when,
            Candidate::Graded(rule) => &rule.when,
        };
        require_fit(matches(f, when), "Site or construction does not match")?;
        let rule = match candidate {
            Candidate::Plain(rule) => rule,
            Candidate::Graded(rule) => {
                let grades = &rule.grades;
                let band = site.wealth_band.as_deref().unwrap_or("");
                let weights: Vec<f64> = match rule.weights.get(band) {
                    Some(weights) => weights.iter().map(|w| w.get() as f64).collect(),
                    None => grades.iter().map(|g| g.weight.get() as f64).collect(),
                };
                let grade = weighted(&weights, draw(site.seed, "grade", Place::default()))?;
                info.grade = Some(grade);
                &rule.grade(grade).ok_or_else(Failure::empty)?.plan
            }
        };
        info.finish = choose_finish(&catalogue.library, site, rule, factors)?;
        let swaps = swaps(&catalogue.library, site, rule, info.finish);
        let options = counts(f, rule, when)?;
        require_fit(!options.is_empty(), "No permitted storey count")?;
        let choice = Choice {
            catalogue,
            f,
            rule,
            swaps,
            info: info.clone(),
        };
        for storeys in options {
            match choice.build(index, storeys, diagnostics) {
                Ok(None) => {}
                Ok(planned) => return Ok(planned),
                Err(Failure::Rejected(Rejection(reason))) => diagnostics.push(Diagnostic {
                    reason,
                    storeys: Some(storeys),
                    ..info.clone()
                }),
                Err(fault) => return Err(fault),
            }
        }
        Ok(None)
    };
    match tried() {
        Err(Failure::Rejected(Rejection(reason))) => {
            diagnostics.push(Diagnostic { reason, ..info });
            Ok(None)
        }
        tried => tried,
    }
}

/// Draws the walls of a site up to its height with a flat top, and its doors as dark panels.
fn massing<'a>(catalogue: &'a Catalogue<Row>, f: &Footprint<'a>) -> Result<Drawing<'a>, Failure> {
    let (site, materials) = (f.site, &catalogue.materials);
    let mut b = Builder::new(site, &materials.surfaces, &[], &[]);
    let wall = materials.wall.get(&site.wall);
    let wall = wall.unwrap_or(&catalogue.fallback.wall);
    let is_standing = matches!(site.stage, None | Some(Stage::Standing));
    // A structure without a roof, such as a town wall, has a top like its walls.
    let roof = if is_standing && !site.roof.is_empty() {
        let roof = materials.roof.get(&site.roof);
        roof.unwrap_or(&catalogue.fallback.roof)
    } else {
        wall
    };
    let top = site.floor + site.height;
    let walls = sides(f, std::slice::from_ref(&f.outline), 0)?;
    let on_edge = |edge| Place {
        edge,
        ..Place::default()
    };
    for side in &walls {
        foundation(&mut b, side, wall)?;
        let first = side.spans.first().ok_or_else(Failure::empty)?;
        let key = b.key("wall", on_edge(first.edge));
        let corners = [
            vertex(side.a, site.floor),
            vertex(side.b, site.floor),
            vertex(side.b, top),
            vertex(side.a, top),
        ];
        b.face(&key, wall, &corners)?;
    }
    let key = b.key("cap", Place::default());
    cap(&mut b, &f.outline, top, roof, &key, false)?;
    let doors = site.entrances.iter().filter_map(|entrance| entrance.door);
    for door in doors.filter(|_| is_standing) {
        let distance = door.distance;
        let Some(street) = site.streets.get(door.street) else {
            continue;
        };
        if distance < street.start || distance > street.end {
            continue;
        }
        let on_street = |side: &&Side| {
            let mut spans = side.spans.iter();
            spans.any(|span| span.street == Some(door.street))
        };
        let Some(side) = walls.iter().find(on_street) else {
            continue;
        };
        let place = side.spans.iter().find_map(|span| {
            let [a, b] = span.offsets.filter(|_| span.street == Some(door.street))?;
            let is_on = distance >= least(a, b) && distance <= greatest(a, b);
            is_on.then(|| span.start + (distance - a).abs())
        });
        let Some(place) = place else {
            continue;
        };
        let mut open = eligible(&side.spans, Edge::Open, site.floor, 0.0).into_iter();
        let Some(open) = open.find(|open| place >= open.start && place <= open.end) else {
            continue;
        };
        let half = least(least(0.45, place - open.start), open.end - place);
        if micro(half) <= 0.0 {
            continue;
        }
        let [a, c] = [place - half, place + half].map(|x| wall_point(side, x, 0.002));
        let height = least(top, site.floor + 2.0);
        let key = b.key("entrance", on_edge(Some(street.edge)));
        let corners = [(a, site.floor), (c, site.floor), (c, height), (a, height)];
        let corners = corners.map(|(p, z)| Vertex {
            tint: Some([0.3; 3]),
            ..vertex(p, z)
        });
        b.face(&key, wall, &corners)?;
    }
    Ok(b.finish())
}

fn diagnostic<'a>(site: &'a Site, reason: &str) -> Diagnostic<'a> {
    Diagnostic {
        owner: &site.id,
        kind: &site.kind,
        seed: site.seed,
        reason: reason.to_owned(),
        rule: None,
        grade: None,
        finish: None,
        storeys: None,
        feature: None,
        counts: None,
    }
}

/// Generates the building of a site, with the drawings for both distances. It tries the rules for
/// the site's kind in order, and takes the first plan that suits the site and fits its budget.
///
/// `factors` are the town's percentages of the plans' weights for finishes.
///
/// Fails if the catalogue is faulty, or if the building would be too large.
pub fn generate_building<'a>(
    catalogue: &'a Catalogue<Row>,
    site: &'a Site,
    factors: &Factors,
) -> Result<Building<'a>, Failure> {
    let mut diagnostics = Vec::new();
    let is_absent = matches!(site.stage, Some(Stage::Removed | Stage::Unstarted));
    let form = if site.height <= 0.0 || is_absent {
        Form::Omitted
    } else {
        match orient(site) {
            Ok(f) => choose_form(catalogue, &f, factors, &mut diagnostics)?,
            Err(Rejection(reason)) => {
                diagnostics.push(diagnostic(site, &reason));
                Form::Omitted
            }
        }
    };
    Ok(Building {
        site,
        form,
        diagnostics,
    })
}

fn choose_form<'a>(
    catalogue: &'a Catalogue<Row>,
    f: &Footprint<'a>,
    factors: &Factors,
    diagnostics: &mut Vec<Diagnostic<'a>>,
) -> Result<Form<'a>, Failure> {
    let site = f.site;
    if !matches!(site.stage, Some(Stage::Construction | Stage::Ruin)) {
        let candidates = catalogue.buildings.get(&site.kind);
        let candidates = candidates.map_or(&[][..], Vec::as_slice);
        if candidates.is_empty() {
            diagnostics.push(diagnostic(site, "No rule for this kind"));
        }
        for (index, candidate) in candidates.iter().enumerate() {
            let planned = try_rule(catalogue, f, index, candidate, factors, diagnostics)?;
            if let Some(planned) = planned {
                return Ok(Form::Planned(Box::new(planned)));
            }
        }
    }
    Ok(Form::Massing(massing(catalogue, f)?))
}
