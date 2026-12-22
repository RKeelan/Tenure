//! Food from the outside world: what outside markets sell, and the ways it can come that nothing
//! in the ruleset or the document puts a limit on.

use std::collections::BTreeSet;

use super::worth::{Worths, positive};
use super::{Most, days};
use crate::document::Id;
use crate::ruleset::Ruleset;
use crate::ruleset::credit::Lender;
use crate::ruleset::goods::Need;
use crate::ruleset::levies::{
    CompulsionDirection, EventRate, Given, LeakSource, LevyBase, LevyEvent,
};
use crate::ruleset::markets::{Destination, Origin};
use crate::ruleset::obligation::ObligationTerms;
use crate::ruleset::settlements::CampaignPlunder;
use crate::ruleset::work::{DuringService, RationGood};
use crate::validate::Context;

/// The kinds of the actors seated outside the map. What they pay for on it comes from the outside
/// world.
pub(super) fn actors(context: &mut Context<'_>) -> BTreeSet<Id> {
    let actors = &context.layers().actors.actors;
    let handles = actors.index().iter();
    handles
        .filter_map(|(_, handle)| context.get(actors, handle))
        .filter(|(_, actor)| actor.outside)
        .map(|(_, actor)| actor.kind)
        .collect()
}

/// Whether food can reach the city's people from the outside world without passing a gateway: as
/// the money good, smuggled past a monopoly, as plunder, or given, lent, sold or paid by an actor
/// of one of the `kinds` seated there. It is given only at an establishment, of which the city has
/// or can house the kinds `places`.
pub(super) fn reaches_people(
    ruleset: &Ruleset,
    worths: &Worths<'_>,
    kinds: &BTreeSet<Id>,
    places: &BTreeSet<Id>,
) -> bool {
    let mechanisms = &ruleset.mechanisms;
    let food = |good: &Id| worths.contains_key(good);
    let levies = &mechanisms.levies;
    let money = mechanisms.money.money_good.as_ref();
    let smuggled = levies.monopolies.iter().any(|monopoly| {
        let leak = monopoly.leak.as_ref();
        leak.is_some_and(|leak| leak.source == LeakSource::Outside) && food(&monopoly.good)
    });
    let plundered = mechanisms.settlements.campaigns.iter().any(|campaign| {
        let returns = campaign.returns.iter();
        returns
            .flat_map(|returns| returns.actor_plunder.iter().chain(&returns.service_plunder))
            .any(|part| matches!(part, CampaignPlunder::Good { good, .. } if food(good)))
    });
    if money.is_some_and(|money| food(&money.good)) || smuggled || plundered {
        return true;
    }
    if kinds.is_empty() {
        return false;
    }

    let ration = |goods: &[RationGood]| goods.iter().any(|ration| food(&ration.good));
    let need = |need: &Need| need.members.iter().any(|member| food(&member.good));
    let given = levies.distributions.iter().any(|distribution| {
        kinds.contains(&distribution.actor_kind)
            && distribution.from_stock()
            && places.contains(&distribution.facility.establishment_kind)
            && match &distribution.gives {
                Given::Good { good } => food(good),
                Given::Need { need: id } => {
                    mechanisms.goods.needs.get(id.as_str()).is_some_and(need)
                }
                Given::Money {} => false,
            }
    });
    let sold = levies.compulsions.iter().any(|compulsion| {
        kinds.contains(&compulsion.actor_kind)
            && compulsion.direction == CompulsionDirection::Sale
            && food(&compulsion.good)
    });
    let lent = mechanisms.credit.loans.iter().any(|loan| {
        matches!(&loan.lender, Lender::Fund { actor_kind, .. } | Lender::Stock { actor_kind, .. }
            if kinds.contains(actor_kind))
            && in_food(&loan.terms, worths)
    });
    // Who pays on a term of hire, a tenure or an obligation is not a kind of actor, so any that
    // pays in food might be one of these.
    let work = &mechanisms.work;
    let paid = work.terms_of_hire.iter().any(|term| {
        let pay = term.pay.as_ref();
        pay.is_some_and(|pay| in_food(&pay.terms, worths))
    }) || mechanisms.holdings.tenures.iter().any(|tenure| {
        let portion = tenure.portion.as_ref();
        portion.is_some_and(|portion| portion.goods.iter().any(|part| food(&part.good)))
    }) || work
        .labour_obligations
        .iter()
        .any(|owed| matches!(&owed.during, Some(DuringService::Ration { goods }) if ration(goods)));
    given || sold || lent || paid
}

/// The most food that comes from the outside world through the gateways in a day, all the outside
/// markets being open to the city. Nothing limits it if the ruleset declares none, if one sells a
/// good without limit, or if a remittance, a consignment or a toll can bring it.
pub(super) fn through_gateways(
    ruleset: &Ruleset,
    worths: &Worths<'_>,
    kinds: &BTreeSet<Id>,
) -> Most {
    let mechanisms = &ruleset.mechanisms;
    let markets = &mechanisms.markets.outside_markets;
    let remittances = &mechanisms.levies.remittances;
    let remitted = remittances.iter().any(|sent| in_food(&sent.terms, worths));
    let consigned = mechanisms.markets.consignments.iter().any(|order| {
        worths.contains_key(&order.good)
            && !matches!(order.destination, Destination::OutsideMarket { .. })
            && (matches!(order.origin, Origin::Gateway { .. }) || kinds.contains(&order.actor_kind))
    });
    // A toll in kind may be taken from goods on their way through to somewhere else.
    let tolled = mechanisms.levies.levies.iter().any(|levy| {
        let LevyBase::Event(base) = &levy.base else {
            return false;
        };
        matches!(
            base.event,
            LevyEvent::Passage { .. } | LevyEvent::Crossing { .. }
        ) && (matches!(base.rate, EventRate::Share { .. }) || in_food(&levy.terms, worths))
    });
    if markets.is_empty() || remitted || consigned || tolled {
        return None;
    }
    let mut year = 0_u128;
    for outside in markets.iter().flat_map(|market| &market.goods) {
        let (Some(worth), Some(offer)) = (worths.get(&outside.good), &outside.sells) else {
            continue;
        };
        let quantity = positive(offer.quantity.as_ref()?.get().0);
        year = year.checked_add(worth.checked_mul(quantity)?)?;
    }
    Some(year.div_ceil(days(ruleset)))
}

/// Whether what is owed on the terms may be owed or paid in food.
fn in_food(terms: &ObligationTerms, worths: &Worths<'_>) -> bool {
    worths.keys().any(|good| terms.involves_good(good))
}
