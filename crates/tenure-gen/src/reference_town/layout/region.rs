//! The region: its gateways at the ends of streets, and its features given whole.

use tenure_core::layers::holdings::Holding;
use tenure_core::layers::region::{
    Channel, Gateway, GatewayRecord, Route, RouteLeg, RuralUnit, Tract,
};

use super::super::Error;
use super::walls::PlacedGate;
use super::{Builder, Grid, authored_layer, external, fault, id, key};

/// Adds the region and its names. A gateway is at the node of the gate at its street's end, or
/// at the street's outermost crossing where there is no gate.
pub(super) fn add(
    builder: &mut Builder<'_>,
    grid: &Grid<'_>,
    gates: &[PlacedGate<'_>],
) -> Result<(), Error> {
    let town = builder.town;
    let region = &town.region;
    authored_layer::<RuralUnit>(builder, &region.rural_units)?;
    for (n, gateway) in region.gateways.iter().enumerate() {
        let (street, side) = (&gateway.street, gateway.side);
        let (_, crossing) = grid.end(street, side)?;
        let before = &region.gateways[..n];
        if before.iter().any(|g| g.street == *street && g.side == side) {
            return Err(fault(format!(
                "the street `{street}` has two gateways at its {} end",
                side.name()
            )));
        }
        let gate = gates.iter().find(|gate| gate.is_at(street, side));
        let record = GatewayRecord {
            node: gate.map_or_else(|| id(&crossing), |gate| Ok(gate.node.clone()))?,
            kind: key(&gateway.kind)?,
        };
        let feature = match &gateway.id {
            Some(text) => id(text)?,
            None => id(&format!("{street}-{}-gateway", side.name()))?,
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
