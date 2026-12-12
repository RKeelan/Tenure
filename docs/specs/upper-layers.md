# The upper layers

The upper layers lie above [the physical layers](layers.md): the region, dwellings, actors, holdings, establishments and the gazetteer ([Design](../Design.md), "The city document"). This document specifies the record of each upper layer the document has so far, the region, dwellings, actors and authored households, and the gazetteer: its fields, the layers its references name, and where its features are stored. The envelope, identifiers, files and canonical lines are the frame's, specified in [the city document](document.md), and the conventions are those of the physical layers. The code is in `crates/tenure-core/src/layers/`.

## Layers

Every layer of the document, from the bottom, with the physical layers first:

- the physical layers, in [their order](layers.md#layers);
- `rural-units`, `gateways`, `route-legs`, `routes` and `channels`, the region;
- `dwellings`;
- `actors`, `households` and `persons`, the actors and authored households;
- `names`, the gazetteer.

A feature refers only to its own layer and the layers listed before it. Dwellings lie inside city blocks, as the structures they are in do, so their generated features are stored in the file of the city block that generated them. No feature of the region, the actors and authored households or the gazetteer lies inside a city block, so the generated features of each of these layers are stored in `generated/<layer>.jsonl`.

The ruleset keys of the upper layers, such as a kind of land, a kind of route leg, a kind of actor, a class or a status, are stored unresolved, as the physical layers' are. Checking them against a ruleset belongs to the ruleset.

## The region

The region is the country beyond the plane that feeds the city. Its rural units are stepped monthly as small sets of rows ([Design](../Design.md), "The hinterland"), and each sends its surplus to the city along a route of legs by road, river or sea to a gateway. The region holds no geometry: the plane's coordinates do not reach it, and a route leg is given by its length.

What the region's features hold is what a builder states of a particular place. What every unit or leg of a kind shares is the ruleset's: the modes that can use a kind of leg, its tariff and its season ([M21](mechanisms.md#m21-carriage-mode), [M22](mechanisms.md#m22-route-leg)), and the yields, crops and households of a kind of land. The holders of a rural unit's land, with their tenures and classes, are holdings, in a layer above. The people of a rural unit are made from its households when a run is populated, as the people of the city are.

### rural-units

A rural unit is a village or a group of villages beyond the plane.

- `households`: the number of households that live in it.
- `land`: default empty, the areas of land in it by kind, each an object of:
    - `kind`: a ruleset key, the kind of land, declared among the kinds of land of the ruleset's `production.json` ([ruleset](ruleset.md#kinds-of-land));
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

## Dwellings

A dwelling is a home within a structure, where a structure holds more than one: a floor of a row house, a room of a tenement or a bed in a lodging house. A structure the document gives no dwellings is divided into dwellings when a run is populated, to suit the classes of the households placed in it, within the limits of its building type ([Design](../Design.md), "Status and class"). Who holds and who occupies a dwelling are holdings, in a layer above.

### dwellings

- `structure`: a structure, the one the dwelling is in.
- `share`: a ruleset key, the share of the structure it is, such as a whole house, a floor, a room or a bed, declared among the dwelling shares of the ruleset's `society.json` ([ruleset](ruleset.md#dwelling-shares)). A class seeks dwellings by building type and share ([M27](mechanisms.md#m27-class)), and rent is set by them ([M42](mechanisms.md#m42-levy)).
- `floor_area`: its floor area, in square metres, which holdings of part of a building and crowding read ([M38](mechanisms.md#m38-tenure), [M57](mechanisms.md#m57-ground-field)).

## Actors and authored households

The actors are the corporate bodies of the city, and the authored households are the households and people a builder states of it: a named family, a lord's household, a garrison of four hundred ([Design](../Design.md), "The city document"). Ordinary households and people are never in the document. They are made when a run is populated, from the seed, as are the members of an authored household beyond the persons the document gives.

What every actor or household of a kind shares is the ruleset's: an actor's powers, offices, funds and levies ([M35](mechanisms.md#m35-corporate-actor), [M36](mechanisms.md#m36-office), [M37](mechanisms.md#m37-fund)), the admission, support and presence of an institutional household ([M34](mechanisms.md#m34-institutional-household)), and a class's dwellings, ladder and size of household ([M27](mechanisms.md#m27-class)). What the actors hold, and what they and the authored households occupy, are holdings, in a layer above.

### actors

A corporate actor is a body that owns property, receives levies, fills offices, keeps institutional households and pays for works: a ruler, a lord, a commune, a guild, a religious house.

- `kind`: a ruleset key, the kind of actor, which the ruleset's section of corporate actors declares ([M35](mechanisms.md#m35-corporate-actor)).
- `overlord`: optional, an actor, the one it answers to, which confirms its head, receives its remittances and may step in when it is in deficit.
- `outside`: default false, whether it is seated outside the map. An actor seated outside has no funds on the map: its receipts go to the outside world's account, and what it pays for on the map is paid from that account.
- `jurisdiction`: default empty, the places where its levies, rules and offices apply, each a district, a city block, a rural unit, a gateway or a route leg, and each given at most once. A place may lie in the jurisdictions of several actors.

### households

An authored household is an ordinary household or an institutional one. An institutional household is one whose members are not kin, such as a garrison, a religious house, a hospital or a gathering of visitors, and it has a kind and no class ([M34](mechanisms.md#m34-institutional-household)). An ordinary household has a class ([M27](mechanisms.md#m27-class)). The destitute are a class like any other.

- `kind`: optional, a ruleset key, the kind of institutional household, which the ruleset's section of work declares ([M34](mechanisms.md#m34-institutional-household)). A household with a kind is institutional, and one without is ordinary.
- `keeper`: optional, an actor, the one that keeps an institutional household. A gathering of visitors who pay their own way has none.
- `family_of`: optional, an actor, the ruler or lord whose family household an ordinary household is, which the actor's fund supports.
- `class`: optional, a ruleset key, the class of an ordinary household, declared in the ruleset's `society.json` ([ruleset](ruleset.md#classes)). Absent, the ruleset's rule of class sets it when a run is populated.
- `size`: optional, the number of its members, at least 1, the persons the document gives included. Absent, it is set when a run is populated, from the kind's places for an institutional household and from the class's size of household for an ordinary one.

Only an institutional household has a keeper, and only an ordinary household has a class or is an actor's family household.

### persons

A person is a member of an authored household, stated by a builder, such as the head of a named family or the captain of a garrison. A person's name is in the gazetteer.

- `household`: a household, the one the person is a member of.
- `head`: default false, whether the person heads the household. A household has at most one head, and its status in each dimension is its head's ([M25](mechanisms.md#m25-status)).
- `sex`: `female` or `male`.
- `born`: optional, the year of the person's birth, numbered as the ruleset's calendar numbers years: astronomically in the modern calendar, so that the year before 1 is 0.
- `statuses`: default empty, the person's status in each dimension of status given ([M25](mechanisms.md#m25-status)), each an object of:
    - `dimension`: a ruleset key, the dimension of status, declared in the ruleset's `society.json` ([ruleset](ruleset.md#dimensions));
    - `status`: a ruleset key, the status within it, declared in the same section ([ruleset](ruleset.md#statuses)). A status's identifier is unique across the ruleset's dimensions, so the dimension given must be the status's own. Checking that belongs to the topology tier of static validation ([validation](validation.md)), where the document's ruleset keys are resolved against the ruleset.
- `occupation`: optional, a ruleset key, the person's occupation, which the ruleset's section of work declares ([M30](mechanisms.md#m30-occupation-and-posts)).

A dimension is given at most once. What is not given, of a person's birth, status and occupation, is drawn when a run is populated.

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
- an actor that names itself as its `overlord`, or gives a place of its jurisdiction twice;
- a household with a `keeper` and no `kind`, or with a `kind` and a `class` or a `family_of`, or with a `size` of 0;
- a person who gives a dimension of status twice, or a second head of a household;
- an entry of the gazetteer with an empty name or naming no feature, or a feature named twice, by one entry or by two;
- a generated feature whose scope is a city block and whose generation is later than that city block's counter, or a generated dwelling in a structure that lies in a city block other than its scope, since a city block's generation makes dwellings only inside it.

An edit to the place can make most of what loading refuses, and static validation reports what it makes ([validation](validation.md#what-an-edit-can-break)).

Loading checks nothing else. These are static validation, which reports findings rather than refusing the document, and [validation](validation.md#tiers) assigns each to a tier:

- cycles of channels longer than one feature, channels feeding one another, and of actors, actors answering to one another;
- whether the floor areas of a structure's dwellings fit within it;
- whether a household has more persons than its size.

## Saving

Saving writes each row back as a feature, with each reference as the identifier of the feature it resolves to. A document in the canonical form saves back to the same bytes. Saving checks what loading checks of generated features, of actors, households and persons, and of names, so that a document it writes loads again: a reference to a feature no longer in the place, a record of an actor, a household or a person that loading refuses, a second head of a household, a feature named twice, a generated feature whose scope is a city block that has not reached its generation, and a generated dwelling in a city block other than its scope are errors naming the feature that makes them.

## Reordering

Reordering the layers puts every table of every layer in identifier order, in slots from 0, as loading leaves them, and rewrites every reference through the reorders: those of the upper layers to the physical layers and to the region, those within the region and within the actors and authored households, and the features the gazetteer names in every layer beneath it. A reference to a feature no longer in the place is an error.
