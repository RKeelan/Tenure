//! The region: its gateways at the ends of streets, and its features given whole.

use tenure_core::layers::holdings::Holding;
use tenure_core::layers::region::{
    Channel, Gateway, GatewayRecord, Route, RouteLeg, RuralUnit, Tract,
};

use super::super::{Error, GatewayPlace};
use super::junctions::Route as PlacedStreet;
use super::{Builder, authored_layer, external, fault, id, key, no_street};

/// Adds the region and its names. The streets are `routes`.
pub(super) fn add(builder: &mut Builder<'_>, routes: &[PlacedStreet<'_>]) -> Result<(), Error> {
    let town = builder.town;
    let region = &town.region;
    authored_layer::<RuralUnit>(builder, &region.rural_units)?;
    for (n, gateway) in region.gateways.iter().enumerate() {
        let (street, at) = (&gateway.street, gateway.at);
        let Some(route) = routes.iter().find(|route| route.way.id == *street) else {
            return Err(no_street(street));
        };
        let before = &region.gateways[..n];
        if before.iter().any(|g| g.street == *street && g.at == at) {
            return Err(fault(format!(
                "the street `{street}` has two gateways at its {at}"
            )));
        }
        // A street has a node at each end.
        let nodes = route.nodes()?;
        let end = match at {
            GatewayPlace::Start => 0,
            _ => nodes.len() - 1,
        };
        let record = GatewayRecord {
            node: nodes[end].1.clone(),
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
