//! The region: its gateways at the ends of streets, and its features given whole.

use tenure_core::document::Id;
use tenure_core::layers::holdings::Holding;
use tenure_core::layers::region::{
    Channel, Gateway, GatewayRecord, Route, RouteLeg, RuralUnit, Tract,
};

use super::super::{Error, Gateway as Described, GatewayPlace};
use super::junctions::Route as PlacedStreet;
use super::walls::PlacedGate;
use super::{Builder, Grid, authored_layer, external, fault, id, key};

/// Adds the region and its names. The streets off the grid are `routes`, and the gates `gates`.
pub(super) fn add(
    builder: &mut Builder<'_>,
    grid: &Grid<'_>,
    gates: &[PlacedGate<'_>],
    routes: &[PlacedStreet<'_>],
) -> Result<(), Error> {
    let town = builder.town;
    let region = &town.region;
    authored_layer::<RuralUnit>(builder, &region.rural_units)?;
    for (n, gateway) in region.gateways.iter().enumerate() {
        let (street, at) = (&gateway.street, gateway.at);
        let node = node(grid, gates, routes, gateway)?;
        let before = &region.gateways[..n];
        if before.iter().any(|g| g.street == *street && g.at == at) {
            return Err(fault(format!(
                "the street `{street}` has two gateways at its {}",
                match at {
                    GatewayPlace::Side(side) => format!("{} end", side.name()),
                    GatewayPlace::Start | GatewayPlace::End => at.to_string(),
                }
            )));
        }
        let record = GatewayRecord {
            node,
            kind: key(&gateway.kind)?,
        };
        let feature = match &gateway.id {
            Some(text) => id(text)?,
            None => id(&format!("{street}-{at}-gateway"))?,
        };
        let mark = gateway.mark.unwrap_or(town.mark);
        let external = external(gateway.external.as_ref())?;
        builder.add::<Gateway>(feature.clone(), mark, external, record)?;
        builder.name_of(&feature, mark, gateway.name.as_ref())?;
    }
    authored_layer::<RouteLeg>(builder, &region.route_legs)?;
    authored_layer::<Route>(builder, &region.routes)?;
    authored_layer::<Channel>(builder, &region.channels)?;
    authored_layer::<Tract>(builder, &region.tracts)?;
    authored_layer::<Holding>(builder, &region.holdings)
}

/// The street node that the gateway `gateway` is at. At a side of the grid it is that of the gate
/// there, or the street's outermost crossing where there is no gate.
fn node(
    grid: &Grid<'_>,
    gates: &[PlacedGate<'_>],
    routes: &[PlacedStreet<'_>],
    gateway: &Described,
) -> Result<Id, Error> {
    let street = &gateway.street;
    let route = routes.iter().find(|route| route.way.id == *street);
    match (gateway.at, route) {
        (GatewayPlace::Side(side), None) => {
            let (_, crossing) = grid.end(street, side)?;
            let gate = gates.iter().find(|gate| gate.is_at(street, side));
            gate.map_or_else(|| id(&crossing), |gate| Ok(gate.node.clone()))
        }
        (GatewayPlace::Side(side), Some(_)) => Err(fault(format!(
            "the street `{street}` is off the grid, so it has a start and an end, but no {} end",
            side.name()
        ))),
        (GatewayPlace::Start | GatewayPlace::End, None) => {
            grid.find(street)?;
            Err(fault(format!(
                "the street `{street}` is of the grid, so its gateways are at sides of the grid, not \
                 at its {}",
                gateway.at
            )))
        }
        (GatewayPlace::Start | GatewayPlace::End, Some(route)) => {
            // A street has a node at each end.
            let nodes = route.nodes()?;
            let end = match gateway.at {
                GatewayPlace::Start => 0,
                _ => nodes.len() - 1,
            };
            Ok(nodes[end].1.clone())
        }
    }
}
