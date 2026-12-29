//! Whose market is whose, as "Whose market is whose" in `docs/specs/economy.md` specifies.

use tenure_core::geom::{Location, Point, locate, squared_distance};
use tenure_core::layers::Layers;
use tenure_core::layers::actors::Place;
use tenure_core::layers::cadastre::CityBlock;
use tenure_core::layers::establishments::Premises;
use tenure_core::layers::structures::Structure;
use tenure_core::ruleset::Ruleset;
use tenure_core::ruleset::mechanisms::Declared;
use tenure_core::table::Handle;

use super::{MarketId, Markets};
use crate::accounts::Good;
use crate::actors::Actors;
use crate::population::{Household, Population};
use crate::travel::middle_of;

/// Where in the city somebody is who buys or sells.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Site {
    /// The point from which the way to a market is measured.
    at: Point,
    /// The city block that it is in, which may be in the jurisdiction of an actor.
    city_block: Handle<CityBlock>,
}

/// A market, as somebody who looks for one sees it.
struct Stand {
    id: MarketId,
    form: u8,
    at: Point,
}

/// A form's sale-only rule, in the jurisdictions in the city of the actors that make it.
struct SaleRule<'a> {
    form: u8,
    /// Whether it holds for each good, in the ruleset's order.
    goods: Vec<bool>,
    city_blocks: Vec<Handle<CityBlock>>,
    /// The edges of the districts.
    districts: Vec<Vec<Point>>,
    /// The kind of actor that makes the rule.
    actor_kind: &'a str,
}

impl SaleRule<'_> {
    fn covers(&self, site: Site) -> bool {
        let within = |ring: &Vec<Point>| locate(site.at, ring) != Location::Outside;
        self.city_blocks.contains(&site.city_block) || self.districts.iter().any(within)
    }
}

/// Finds the markets at which those in the city buy and sell. The market for a group of goods is
/// the nearest in a straight line that sells it, and the first by identifier of several as near.
pub struct MarketFinder<'a> {
    layers: &'a Layers,
    /// The markets that sell each group of goods, in the order of their identifiers.
    of_groups: Vec<Vec<Stand>>,
    /// The group that each good is in, or `None` for a flow good.
    groups: Vec<Option<usize>>,
    sale_rules: Vec<SaleRule<'a>>,
}

impl<'a> MarketFinder<'a> {
    /// Reads where the markets are and which rules bind those who sell. The arguments are those of
    /// one run.
    #[must_use]
    pub fn new(
        ruleset: &'a Ruleset,
        layers: &'a Layers,
        actors: &Actors,
        markets: &Markets,
    ) -> Self {
        let rules = &ruleset.mechanisms.markets;
        let goods = &ruleset.mechanisms.goods.goods;
        let forms: Vec<_> = rules.forms.iter().collect();
        let of_groups = rules.groups.iter().map(|group| {
            let rows = markets.markets().index().iter();
            let stands = rows.filter_map(|(&id, market)| {
                let row = markets.markets().table().get(market)?;
                let form = forms.get(usize::from(row.form))?;
                let at = middle_of_structure(layers, row.structure)?;
                let form = form.groups.contains(&group.id).then_some(row.form)?;
                Some(Stand { id, form, at })
            });
            stands.collect()
        });
        let groups = goods.iter().map(|good| {
            let mut groups = rules.groups.iter();
            groups.position(|group| group.goods.contains(good.id()))
        });
        let sale_rules = forms.iter().zip(0..=u8::MAX).filter_map(|(form, at)| {
            let rule = form.sale_only.as_ref()?;
            let holds = |good| {
                let all = rule.goods.is_empty() && rules.sells(form, good);
                all || rule.goods.contains(good)
            };
            Some(SaleRule {
                form: at,
                goods: goods.iter().map(|good| holds(good.id())).collect(),
                city_blocks: Vec::new(),
                districts: Vec::new(),
                actor_kind: rule.actor_kind.as_str(),
            })
        });
        let mut finder = Self {
            layers,
            of_groups: of_groups.collect(),
            groups: groups.collect(),
            sale_rules: sale_rules.collect(),
        };
        finder.read_jurisdictions(ruleset, actors);
        finder
    }

    /// Gives each sale-only rule the jurisdictions of the actors that make it.
    fn read_jurisdictions(&mut self, ruleset: &Ruleset, actors: &Actors) {
        let layers = self.layers;
        let kinds: Vec<_> = ruleset.mechanisms.actors.actors.iter().collect();
        let table = actors.actors().table();
        for rule in &mut self.sale_rules {
            let rows = table.iter().filter_map(|actor| table.get(actor));
            let makers = rows.filter(|row| {
                let kind = kinds.get(usize::from(row.kind));
                kind.is_some_and(|kind| kind.id.as_str() == rule.actor_kind)
            });
            let features = makers.filter_map(|row| layers.actors.actors.get(row.feature));
            for place in features.flat_map(|(_, feature)| feature.jurisdiction) {
                match place {
                    Place::CityBlock(city_block) => rule.city_blocks.push(city_block),
                    Place::District(district) => {
                        let district = layers.physical.districts.get(district);
                        rule.districts.extend(district.map(|(_, row)| row.ring));
                    }
                    // Nobody in the city is in one of these.
                    Place::RuralUnit(_) | Place::Gateway(_) | Place::RouteLeg(_) => {}
                }
            }
        }
    }

    /// Where an establishment with these premises is, or `None` if they are not in the city.
    #[must_use]
    pub fn site(&self, premises: Premises) -> Option<Site> {
        let layers = self.layers;
        let parcels = &layers.physical.cadastre.parcels;
        match premises {
            Premises::Structure(structure) => {
                let (_, row) = layers.physical.structures.get(structure)?;
                Some(Site {
                    at: middle_of(&row.footprint)?,
                    city_block: parcels.get(row.parcel)?.1.city_block,
                })
            }
            Premises::Parcel(parcel) => {
                let (_, row) = parcels.get(parcel)?;
                Some(Site {
                    at: middle_of(&row.ring)?,
                    city_block: row.city_block,
                })
            }
        }
    }

    /// Where a household lives, or `None` if it has no home. `population` is that of the run.
    #[must_use]
    pub fn home(&self, population: &Population, household: Handle<Household>) -> Option<Site> {
        let home = population.households().table().get(household)?.home?;
        let home = population.dwellings().table().get(home)?;
        let (_, home) = self.layers.dwellings.get(home.feature)?;
        self.site(Premises::Structure(home.structure))
    }

    /// The market at which somebody at `site` buys the good `good`, or `None` if none in the city
    /// sells it.
    #[must_use]
    pub fn buys_at(&self, site: Site, good: Good) -> Option<MarketId> {
        self.nearest(site, good, |_| true)
    }

    /// The market at which somebody at `site` sells the good `good`, or `None` if it cannot be sold
    /// in the city. It is where they would buy it, unless they are in the jurisdiction of an
    /// actor within which it is sold only at markets of some form. It is then the nearest of that
    /// form.
    #[must_use]
    pub fn sells_at(&self, site: Site, good: Good) -> Option<MarketId> {
        let rules = self.sale_rules.iter();
        let rules = rules.filter(|rule| rule.goods[usize::from(good.0)] && rule.covers(site));
        let forms: Vec<_> = rules.map(|rule| rule.form).collect();
        self.nearest(site, good, |form| forms.is_empty() || forms.contains(&form))
    }

    /// The nearest market to `site` that sells the good `good` and is of a form that `may` allows.
    fn nearest(&self, site: Site, good: Good, may: impl Fn(u8) -> bool) -> Option<MarketId> {
        let group = self.groups[usize::from(good.0)]?;
        let stands = self.of_groups[group].iter();
        let stands = stands.filter(|stand| may(stand.form));
        // The first of several as near has the lowest identifier.
        let nearest = stands.min_by_key(|stand| squared_distance(site.at, stand.at));
        nearest.map(|stand| stand.id)
    }

    /// The market with the lowest identifier of those that sell the good `good`, at which somebody
    /// buys who is nowhere in the city.
    #[must_use]
    pub fn first_with(&self, good: Good) -> Option<MarketId> {
        let group = self.groups[usize::from(good.0)]?;
        self.of_groups[group].first().map(|stand| stand.id)
    }
}

/// The middle of a building or an open ground.
fn middle_of_structure(layers: &Layers, structure: Handle<Structure>) -> Option<Point> {
    let (_, row) = layers.physical.structures.get(structure)?;
    middle_of(&row.footprint)
}
