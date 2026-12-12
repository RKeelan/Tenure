# The upper layers

The upper layers lie above [the physical layers](layers.md): the region, dwellings, actors, holdings, establishments and the gazetteer ([Design](../Design.md), "The city document"). This document specifies the record of each upper layer the document has so far, the region and the gazetteer: its fields, the layers its references name, and where its features are stored. The envelope, identifiers, files and canonical lines are the frame's, specified in [the city document](document.md), and the conventions are those of the physical layers. The code is in `crates/tenure-core/src/layers/`.

## Layers

Every layer of the document, from the bottom, with the physical layers first:

- the physical layers, in [their order](layers.md#layers);
- `rural-units`, `gateways`, `route-legs`, `routes` and `channels`, the region;
- `names`, the gazetteer.

A feature refers only to its own layer and the layers listed before it. No feature of the region or the gazetteer lies inside a city block, so the generated features of each of these layers are stored in `generated/<layer>.jsonl`.

The ruleset keys of the upper layers, such as a kind of land, a kind of route leg or a kind of channel, are stored unresolved, as the physical layers' are. Checking them against a ruleset belongs to the ruleset.

## The region

The region is the country beyond the plane that feeds the city. Its rural units are stepped monthly as small sets of rows ([Design](../Design.md), "The hinterland"), and each sends its surplus to the city along a route of legs by road, river or sea to a gateway. The region holds no geometry: the plane's coordinates do not reach it, and a route leg is given by its length.

What the region's features hold is what a builder states of a particular place. What every unit or leg of a kind shares is the ruleset's: the modes that can use a kind of leg, its tariff and its season ([M21](mechanisms.md#m21-carriage-mode), [M22](mechanisms.md#m22-route-leg)), and the yields, crops and households of a kind of land. The holders of a rural unit's land, with their tenures and classes, are holdings, in a layer above. The people of a rural unit are made from its households when a run is populated, as the people of the city are.

### rural-units

A rural unit is a village or a group of villages beyond the plane.

- `households`: the number of households that live in it.
- `land`: default empty, the areas of land in it by kind, each an object of:
    - `kind`: a ruleset key, the kind of land ([M14](mechanisms.md#m14-land-use));
    - `area`: the area, in square metres.

A kind of land is given at most once.

### gateways

A gateway is where a route from outside the plane enters it ([M23](mechanisms.md#m23-gateway-and-outside-market)), at a road's edge of the plane or at a quay.

- `node`: a street node, where the route joins the street graph.

The outside markets behind a gateway, and its capacity, the goods open to pass it and the delays laid on arrivals, are the scenario's.

### route-legs

A route leg is one stretch of a route ([M22](mechanisms.md#m22-route-leg)). Legs are shared: a river that the routes of several units follow is one leg, whose capacity they share.

- `kind`: a ruleset key, the kind of leg, such as a road, a footpath, a river or the sea. Street segments carry the same kinds.
- `length`: its length, in metres.
- `flow`: optional, `inward` or `outward`, the way water flows along it relative to the city, for a leg with a current. Every route runs towards the city, so a leg whose water flows towards the city is downstream for the goods the city is sent.

### routes

A route is the way a rural unit sends its goods to the city.

- `rural_unit`: a rural unit, where the route starts.
- `gateway`: a gateway, where it ends.
- `legs`: route legs, at least one, in order from the rural unit to the gateway. Cargo changes mode where one leg's kind gives way to another's.

A rural unit may have more than one route.

### channels

A channel carries water beyond the plane, from a source, a river or another channel, to the rural units it waters and to the water of the plane it feeds ([M56](mechanisms.md#m56-water-network)). A channel that nothing feeds is a source or headworks.

- `kind`: a ruleset key, the kind of channel, such as a canal, an aqueduct or a spring.
- `fed_by`: default empty, channels, those that feed this one.
- `fed_by_water`: default empty, water, the features of the plane that feed this one, as a river is diverted at a weir.
- `waters`: default empty, rural units, those this channel waters, in the order in which they are served.
- `feeds`: default empty, water, the features of the plane this one feeds, as an aqueduct feeds a town's conduit.

Water of the plane cannot name a channel, which lies above it, so a channel says both what feeds it from the plane and what it feeds there.

## The gazetteer

The gazetteer holds the names of a city: of its streets, places and people. Each entry gives one name to one or more features, so a street made of several segments has one entry, and the name lives in one place rather than in a field of every layer.

### names

An entry of the gazetteer:

- `name`: the name, as it is written on a map or in a report. It is not empty.
- `of`: the features it names, at least one, of any layer beneath the gazetteer.

A feature has at most one name: no entry names a feature twice, and no two entries name the same feature. The name of a feature is looked up by the feature's identifier.

An entry's identifier is its own, distinct from those of the features it names, since every identifier in the document is unique. An entry may take the kebab-case of the name, as `high-street` names the segments `high-street-1` and `high-street-2`.

## Loading

The upper layers are loaded after the physical layers, from the bottom, as the physical layers are. Loading reports the first of these it finds, naming the feature and its line:

- a record that does not match its layer's schema;
- a reference that does not resolve to a feature of the layer its field names, or for an entry of the gazetteer, to a feature of any layer beneath it;
- a channel that names itself in `fed_by`;
- a rural unit that gives a kind of land twice;
- a route with no legs;
- an entry of the gazetteer with an empty name or naming no feature, or a feature named twice, by one entry or by two;
- a generated feature whose scope is a city block and whose generation is later than that city block's counter.

Loading checks nothing else. Cycles of channels longer than one feature, channels feeding one another, are static validation, which reports findings rather than refusing the document.

## Saving

Saving writes each row back as a feature, with each reference as the identifier of the feature it resolves to. A document in the canonical form saves back to the same bytes. Saving checks what loading checks of generated features and of names, so that a document it writes loads again: a reference to a feature no longer in the place, a feature named twice, and a generated feature whose scope is a city block that has not reached its generation are errors naming the feature that makes them.

## Reordering

Reordering the layers puts every table of every layer in identifier order, in slots from 0, as loading leaves them, and rewrites every reference through the reorders: those of the upper layers to the physical layers, those within the region, and the features the gazetteer names in every layer beneath it. A reference to a feature no longer in the place is an error.
