# The upper layers

The upper layers lie above [the physical layers](layers.md): the region, dwellings, actors, holdings, establishments, the gazetteer and the town's finishes ([Design](../Design.md), "The city document"). This document specifies the record of each upper layer: its fields, the layers its references name, and where its features are stored. The envelope, identifiers, files and canonical lines are the frame's, specified in [the city document](document.md), and the conventions are those of the physical layers. The code is in `crates/tenure-core/src/layers/`.

## Layers

Every layer of the document, from the bottom, with the physical layers first:

- the physical layers, in [their order](layers.md#layers);
- `rural-units`, `gateways`, `route-legs`, `routes`, `channels` and `tracts`, the region;
- `dwellings`;
- `actors`, `households` and `persons`, the actors and authored households;
- `holdings`;
- `establishments`;
- `names`, the gazetteer;
- `finishes`, the town's mix of finishes.

A feature refers only to its own layer and the layers listed before it. Dwellings and establishments lie inside city blocks, as the structures and parcels they are in do, so their generated features are stored in the file of the city block that generated them. No feature of the region, the actors and authored households, the gazetteer or the finishes lies inside a city block, and a holding of a rural unit lies inside none, so the generated features of each of these layers and of holdings are stored in `generated/<layer>.jsonl`.

The ruleset keys of the upper layers, such as a kind of land, a kind of route leg, a kind of actor, a class, a status, a tenure or a kind of establishment, are stored unresolved, as the physical layers' are. Checking them against a ruleset belongs to the ruleset.

## The region

The region is the country beyond the plane that feeds the city. Its rural units are stepped monthly as small sets of rows ([Design](../Design.md), "The hinterland"), and each sends its surplus to the city along a route of legs by road, river or sea to a gateway. The region holds no geometry: the plane's coordinates do not reach it, and a route leg is given by its length.

What the region's features hold is what a builder states of a particular place. What every unit or leg of a kind shares is the ruleset's: the modes that can use a kind of leg, its tariff and its season ([M21](mechanisms.md#m21-carriage-mode), [M22](mechanisms.md#m22-route-leg)), the modes that reach a kind of gateway and the goods open to pass it ([M23](mechanisms.md#m23-gateway-and-outside-market)), and the yields, crops and households of a kind of land. The holders of a rural unit's land, with their tenures and classes, are holdings, in a layer above. The people of a rural unit are made from its households, and the people it gives besides them, when a run is populated, as the people of the city are.

### rural-units

A rural unit is a village or a group of villages beyond the plane.

- `households`: the number of households that live in it.
- `people`: default empty, the people who live in it besides those of its `households`, under a bond or of a status, as the slaves of an estate or the serfs of a village do, each an object of:
    - Exactly one of:
        - `bond`: a ruleset key, the bond they are under, declared in the ruleset's `society.json` ([ruleset](ruleset.md#bonds)), whose status they hold;
        - `status`: a ruleset key, the status they hold, declared in the same section ([ruleset](ruleset.md#statuses)). It is not a status that is held only under a bond.
    - `number`: the number of people, at least 1.
- `land`: default empty, the areas of land in it by kind, each an object of:
    - `kind`: a ruleset key, the kind of land, declared among the kinds of land of the ruleset's `production.json` ([ruleset](ruleset.md#kinds-of-land));
    - `area`: the area, in square metres.

A kind of land is given at most once, and so is each bond and each status in `people`.

People of a status form households of their own when a run is populated.

People under a bond live, eat and work in the rural unit, whatever their bond says of where others under it live and eat, and wherever their master lives. They head no household and are not members of the master's. Their keep comes from the unit's stores and is the master's to pay, and their work is the master's. One who is sold to a master elsewhere, or whom the master moves, leaves the unit, and from then lives as the bond says. Their master is the holder of the rural unit's land, by its [holdings](#holdings):

- If the rural unit is held whole, the master is the holder of the whole, whoever holds areas of land in it. If the whole is held in a chain, the master is the holder at the bottom of that chain.
- Otherwise, the holders of its land are masters of shares of the people in proportion to the area each holds, an area held in a chain counting for the holder at the bottom. A holding that stands for several counts as that many holders, with equal areas.
- Shares are of whole people. Those left over go one each to the holders with the largest remainders, and between equal ones to the holding that comes first in identifier order.
- If no holding is of the rural unit or of land in it, the people have no master, which [validation](validation.md#the-rules-of-loading) reports.

What people under a bond eat and use depends on who their master is, as it does for those under the bond who live with a master in the settlement:

- A household's have the needs on the household's [ladder of wants](ruleset.md#ladders-of-wants), as its resident dependants do, scaled by their ages and sexes, up to the highest rung that the household reaches. The other rungs, such as a dwelling, a good for the house or a gift, are the household's own.
- An actor's have the rations that the ruleset gives members admitted by the bond to the actor's [institutional households](ruleset.md#kinds-of-institutional-household), whatever their `supply`. Each has the ration of their labour group that is for no particular occupation, and of several the cheapest at the reference prices. One who has none by this, as a child has not, has instead the ration of the first declared labour group with one, times their fraction of an adult man's consumption.
- An institutional household's have the rations of its own kind, chosen in the same way, or if it gives none, those of its keeper's.
- Where none of these gives a ration, they have the needs on the ladder of the class last in precedence, or of its last grade if the class has no ladder of its own.

These come from the unit's stores. A good counts as held if a recipe worked in a household or a rural unit makes it from what the stores hold, as bread is made from wheat, and they make it there. They fill a need with the first of its members, in its order of preference, that is held. What the stores lack is bought on the city's markets and brought home as a row's purchases are ([M29](mechanisms.md#m29-household-consumption)), but the master pays, and holds back no balance.

### gateways

A gateway is where a route from outside the plane enters it ([M23](mechanisms.md#m23-gateway-and-outside-market)), at a road's edge of the plane or at a quay.

- `node`: a street node, where the route joins the street graph.
- `kind`: a ruleset key, the kind of gateway, declared among the kinds of gateway of the ruleset's `markets.json` ([ruleset](ruleset.md#kinds-of-gateway)).

The modes that reach a gateway, its capacity, the goods open to pass it, and the closures, delays and caps laid on it are its kind's. The outside markets are the ruleset's ([ruleset](ruleset.md#outside-markets)); which of them lie behind each gateway, the outside legs between, and the through traffic that enters at one gateway and leaves at another are the scenario's.

### route-legs

A route leg is one stretch of a route ([M22](mechanisms.md#m22-route-leg)). Legs are shared: a river that the routes of several units follow is one leg, whose capacity they share.

- `kind`: a ruleset key, the kind of leg, such as a road, a footpath, a river or the sea, declared among the kinds of leg of the ruleset's `markets.json` ([ruleset](ruleset.md#kinds-of-leg)). Street segments carry the same kinds.
- `works`: default empty, the [kinds of work](ruleset.md#kinds-of-work) that stand on the leg. Each is a ruleset key of the `leg` form, given at most once.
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

- `kind`: a ruleset key, a [kind of water](ruleset.md#water-networks) of the `channel` role, such as a canal or an aqueduct, or, for a channel nothing feeds, of the `source` role, such as a spring.
- `fed_by`: default empty, channels, those that feed this one.
- `fed_by_water`: default empty, water, the features of the plane that feed this one, as a river is diverted at a weir.
- `waters`: default empty, rural units, those this channel waters, in the order in which they are served.
- `feeds`: default empty, water, the features of the plane this one feeds, as an aqueduct feeds a town's conduit.

Water of the plane cannot name a channel, which lies above it, so a channel says both what feeds it from the plane and what it feeds there.

### tracts

A tract groups rural units, districts or parcels struck together by a flood or the failure of a work ([M58](mechanisms.md#m58-hazard)). The ruleset gives each flood's baseline yearly chance per tract and the damage each event does. In each listed rural unit, district or parcel, a flood destroys any standing crop, puts land out of use temporarily or permanently or lets it recover according to its land kind, and displaces a share of its households. The tract's listed legs close.

- `rural_units`: default empty, references to the rural units struck together.
- `districts`: default empty, references to the districts struck together.
- `parcels`: default empty, references to the parcels struck together.
- `route_legs`: default empty, the route legs that close when the tract floods.
- `protected_by`: default empty, the works that reduce the chance of a flood in the tract.
- `flooded_by`: default empty, the works that increase the chance of a flood in the tract.

At least one of `rural_units`, `districts` and `parcels` must have a member. Each feature is given at most once per list. The two lists of works give identifiers of route legs, street segments, water features, fortifications or structures. A fortification or structure supplies its work through its `kind`. A route leg, street segment or water feature supplies its works through its `works` list. A feature in `protected_by` must have at least one kind of work of the required form with a [`protection` effect](ruleset.md#effects). A feature in `flooded_by` must have one with a `flooding` effect. A feature with both effects can occur in both lists.

## Dwellings

A dwelling is a home within a structure, where a structure holds more than one: a floor of a row house, a room of a tenement or a bed in a lodging house. A structure the document gives no dwellings is divided into dwellings when a run is populated, to suit the classes of the households placed in it, within the limits of its building type ([Design](../Design.md), "Status and class"). Runs do not divide buildings yet ([Filling a run](run-state.md#filling-a-run)). Who holds and who occupies a dwelling are holdings, in a layer above.

Population respects [design capacity](presentation.md#elevation-and-capacity). Allocating dwellings leaves the standing building's storeys, elevations and model eligibility unchanged.

### dwellings

- `structure`: a structure, the one the dwelling is in.
- `share`: a ruleset key, the share of the structure it is, such as a whole house, a floor, a room or a bed, declared among the dwelling shares of the ruleset's `society.json` ([ruleset](ruleset.md#dwelling-shares)) and listed among the shares of its structure's [building type](ruleset.md#kinds-of-work). A class seeks dwellings by building type and share ([M27](mechanisms.md#m27-class)), and rent is set by them ([M42](mechanisms.md#m42-levy)).
- `floor_area`: its floor area, in square metres, which holdings of part of a building, crowding and the number of people it holds read ([M38](mechanisms.md#m38-tenure), [M57](mechanisms.md#m57-ground-field), [ruleset](ruleset.md#dwelling-shares)).

## Actors and authored households

The actors are the corporate bodies of the city, and the authored households are the households and people a builder states of it: a named family, a lord's household, a garrison of four hundred ([Design](../Design.md), "The city document"). Ordinary households and people are never in the document. They are made when a run is populated, from the seed, as are the members of an authored household beyond the persons the document gives.

What every actor or household of a kind shares is the ruleset's: an actor's powers, offices, funds and levies ([M35](mechanisms.md#m35-corporate-actor), [M36](mechanisms.md#m36-office), [M37](mechanisms.md#m37-fund)), the admission, support and presence of an institutional household ([M34](mechanisms.md#m34-institutional-household)), and a class's dwellings, ladder and size of household ([M27](mechanisms.md#m27-class)). What the actors hold, and what they and the authored households occupy, are holdings, in a layer above.

### actors

A corporate actor is a body that owns property, receives levies, fills offices, keeps institutional households and pays for works: a ruler, a lord, a commune, a guild, a religious house.

- `kind`: a ruleset key, the kind of actor, declared in the ruleset's `actors.json` ([ruleset](ruleset.md#kinds-of-actor)).
- `overlord`: optional, an actor, the one it answers to, which confirms its head, receives its remittances and may step in when it is in deficit.
- `outside`: default false, whether it is seated outside the map. An actor seated outside has no funds on the map: its receipts go to the outside world's account, and what it pays for on the map is paid from that account.
- `authorised`: default false, whether it holds its overlord's authorisation, for a kind that needs one ([ruleset](ruleset.md#kinds-of-actor)). An actor of such a kind without it is dissolved when the kind's switch says so. An authorised actor has an `overlord`.
- `jurisdiction`: default empty, the places where its levies, rules and offices apply, each a district, a city block, a rural unit, a gateway or a route leg, and each given at most once. A place may lie in the jurisdictions of several actors.

### households

An authored household is an ordinary household or an institutional one. An institutional household is one whose members are not kin, such as a garrison, a religious house, a hospital or a gathering of visitors, and it has a kind and no class ([M34](mechanisms.md#m34-institutional-household)). An ordinary household has a class ([M27](mechanisms.md#m27-class)). The destitute are a class like any other.

- `kind`: optional, a ruleset key, the kind of institutional household, declared in the ruleset's `work.json` ([ruleset](ruleset.md#kinds-of-institutional-household)). A household with a kind is institutional, and one without is ordinary.
- `keeper`: optional, an actor, the one that keeps an institutional household. A gathering of visitors who pay their own way has none.
- `family_of`: optional, an actor, the ruler or lord whose family household an ordinary household is, which the actor's fund supports.
- `class`: optional, a ruleset key, the class of an ordinary household, declared in the ruleset's `society.json` ([ruleset](ruleset.md#classes)). Absent, the ruleset's rule of class sets it when a run is populated. Runs do not apply that rule yet ([Filling a run](run-state.md#filling-a-run)).
- `size`: optional, the number of its members, at least 1, the persons the document gives included. Absent, it is set when a run is populated, from the kind's places for an institutional household and from the class's size of household for an ordinary one.

Only an institutional household has a keeper, and only an ordinary household has a class or is an actor's family household.

### persons

A person is a member of an authored household, stated by a builder, such as the head of a named family or the captain of a garrison. A person's name is in the gazetteer.

- `household`: a household, the one the person is a member of.
- `head`: default false, whether the person heads the household. A household has at most one head, and its status in each dimension is its head's ([M25](mechanisms.md#m25-status)).
- `relation`: optional, what the person is to the head of the household, `spouse`, `child`, `kin` or `dependant`. A dependant is not kin of the head, such as a servant, a slave or a member of a garrison. Absent, it is `dependant` for a member of an institutional household, and for a person with a [bondable status](ruleset.md#statuses) unless the head has one too, as where a slave heads a household of slaves. Otherwise it is `kin`. The head has no `relation`, and may have more than one `spouse`. A member of an institutional household is only a `dependant`.
- `sex`: `female` or `male`.
- `born`: optional, the year of the person's birth, numbered as the ruleset's calendar numbers years: astronomically in the modern calendar, so that the year before 1 is 0.
- `statuses`: default empty, the person's status in each dimension of status given ([M25](mechanisms.md#m25-status)), each an object of:
    - `dimension`: a ruleset key, the dimension of status, declared in the ruleset's `society.json` ([ruleset](ruleset.md#dimensions));
    - `status`: a ruleset key, the status within it, declared in the same section ([ruleset](ruleset.md#statuses)). A status's identifier is unique across the ruleset's dimensions, so the dimension given must be the status's own. Checking that belongs to the topology tier of static validation ([validation](validation.md)), where the document's ruleset keys are resolved against the ruleset.
- `occupation`: optional, a ruleset key, the person's occupation, declared in the ruleset's `work.json` ([ruleset](ruleset.md#occupations)).

A dimension is given at most once. What is not given, of a person's birth, status and occupation, is drawn when a run is populated.

## Holdings

A holding is one object held by one holder on the terms of a tenure ([M38](mechanisms.md#m38-tenure)). A holding may be held of another, its superior, which gives chains such as owner, head tenant and occupier, and lets one city be a patchwork of superiors. The occupier is the holder at the bottom of a chain.

What every holding of a tenure shares is the ruleset's: who may hold it, its term, its rights, what it is held for, who bears the upkeep and the levies, and how it is lost and regranted. What a run does to holdings, who holds each one, under what charges and divided into what parts, is run state laid over the document's ([Design](../Design.md), "The run state").

Ordinary households are never in the document, so a holding they hold is left open: it names no holder, and gives instead a kind of owner, such as owner-occupied or let by a private landlord. Populating a run assigns ordinary households to the open holdings ([Design](../Design.md), "The city document").

### holdings

- The object, exactly one of:
    - `parcel`: a parcel;
    - `dwelling`: a dwelling, such as a floor or a room of a building;
    - `rural_unit`: a rural unit, held whole, as a lord holds a manor, or with `land`, an area of one kind of land in it. A holding of land may stand for several holdings of one tenure and class, with their number and their area together.
- `land`: optional, only with `rural_unit`, a ruleset key, the kind of land held, declared among the kinds of land of the ruleset's `production.json` ([ruleset](ruleset.md#kinds-of-land)).
- `area`: given with `land` and only with it, the area of all the holdings the holding stands for, in square metres.
- `number`: optional, only with `land`, the number of holdings it stands for, at least 1. Absent, it is 1.
- `tenure`: a ruleset key, the tenure it is held on, declared in the ruleset's `holdings.json` ([ruleset](ruleset.md#tenures)).
- `held_of`: optional, a holding, its superior. Absent, the holding is held of no one in the document.
- The holder, exactly one of:
    - `holder`: an actor or an authored household;
    - `owner_kind`: a ruleset key, the kind of owner of an open holding, declared in the ruleset's `holdings.json` ([ruleset](ruleset.md#kinds-of-owner)).
- `class`: optional, only with `owner_kind`, a ruleset key, the class of the households an open holding is assigned to, declared in the ruleset's `society.json` ([ruleset](ruleset.md#classes)). Absent, populating a run chooses it.

## Establishments

An establishment is a unit of production or service of a kind the ruleset declares, such as a bakery, a smithy or a tavern, in a building or on open ground ([M30](mechanisms.md#m30-occupation-and-posts)). What every establishment of a kind shares is the ruleset's: its posts and the sources that fill them, the weeks of working capital it keeps, and the recipes worked in it. A structure, a building or open ground, houses an establishment of a kind only if its [kind of work](ruleset.md#kinds-of-work) lists the kind ([M55](mechanisms.md#m55-work)).

The operator runs the establishment: its household is among the sources of the establishment's posts, and it takes what remains of the takings ([Design](../Design.md), "People, households and establishments"). An operator who is an ordinary household is left open, with the tenure on which it has the premises and a kind of owner, as an open holder is.

### establishments

- `kind`: a ruleset key, the kind of establishment, declared in the ruleset's `work.json` ([ruleset](ruleset.md#kinds-of-establishment)).
- Where it is, exactly one of:
    - `structure`: a structure, the building it is in;
    - `parcel`: a parcel, the open ground it is on, as a market or a yard is.
- The operator, either:
    - `operator`: an actor or an authored household; or
    - for an open operator, both of:
        - `tenure`: a ruleset key, the tenure on which the operator has the premises, declared in the ruleset's `holdings.json` ([ruleset](ruleset.md#tenures));
        - `owner_kind`: a ruleset key, the kind of owner, declared in the ruleset's `holdings.json` ([ruleset](ruleset.md#kinds-of-owner)).

## The gazetteer

The gazetteer holds the names of a city: of its streets, places and people. Each entry gives one name to one or more features, so a street made of several segments has one entry, and the name lives in one place rather than in a field of every layer.

### names

An entry of the gazetteer:

- `name`: the name, as it is written on a map or in a report. It is not empty.
- `of`: the features it names, at least one, of any layer beneath the gazetteer.

A feature has at most one name: no entry names a feature twice, and no two entries name the same feature. The name of a feature is looked up by the feature's identifier.

An entry's identifier is its own, distinct from those of the features it names, since every identifier in the document is unique. An entry may take the kebab-case of the name, as `high-street` names the segments `high-street-1` and `high-street-2`.

## Finishes

A town can favour some of the [finishes](tileset.md#finishes) of its tileset over others, so that two towns drawn with the same tileset look different. Neither the simulation nor the ruleset reads them.

### finishes

Each feature gives the town's factor for one finish:

- `finish`: the finish's name in the library of the tileset, in the form of an [identifier](document.md#identifiers).
- `factor`: a whole percentage from 0 to 1,000, by which the town multiplies the weights of the finish. 0 leaves the finish out of the town.

A finish is given at most once, and one that is not given has a factor of 100. The feature's identifier is its own, since a finish may share its name with another feature of the city.

```
{"id":"finish-ochre","status":"canon","finish":"ochre","factor":250}
```

Loading and validation read no tileset, so they can't tell whether the tileset has the finish, whether any plan uses it, or whether the factors leave out every finish of a plan. [Drawing the town](tileset.md#finishes) deals with each.

## Loading

The upper layers are loaded after the physical layers, from the bottom, as the physical layers are. Loading reports the first of these it finds, naming the feature and its line:

- a record that does not match its layer's schema;
- a reference that does not resolve to a feature of a layer its field names, or for an entry of the gazetteer, to a feature of any layer beneath it;
- a channel that names itself in `fed_by`;
- a rural unit that gives a kind of land, a bond or a status twice, or an entry of `people` with neither or both of a `bond` and a `status`;
- a route leg that gives a kind twice in `works`;
- a route with no legs;
- a tract with no rural units, districts or parcels, or a feature given twice in one of its lists;
- an actor that names itself as its `overlord`, gives a place of its jurisdiction twice, or is `authorised` without an `overlord`;
- a household with a `keeper` and no `kind`, or with a `kind` and a `class` or a `family_of`, or with a `size` of 0;
- a person who gives a dimension of status twice, a head of a household with a `relation`, a member of an institutional household with a `relation` other than `dependant`, or a second head of a household;
- a holding that does not give exactly one object or exactly one of a `holder` and an `owner_kind`, that gives `land`, `area` or `number` without a `rural_unit`, `land` without `area` or `area` without `land`, a `number` without `land`, a `number` of 0, or a `class` with a `holder`, or that names itself in `held_of`;
- an establishment that does not give exactly one of a `structure` and a `parcel`, or that does not give either an `operator` or both a `tenure` and an `owner_kind`;
- an entry of the gazetteer with an empty name or naming no feature, or a feature named twice, by one entry or by two;
- a finish given twice, or with a `factor` above 1,000;
- a generated feature whose scope is a city block and whose generation is later than that city block's counter, or a generated dwelling or establishment that lies in a city block other than its scope, the city block of its structure or parcel, since a city block's generation makes dwellings and establishments only inside it.

An edit to the place can make most of what loading refuses, and static validation reports what it makes ([validation](validation.md#what-an-edit-can-break)).

Loading checks nothing else. These are static validation, which reports findings rather than refusing the document, and [validation](validation.md#tiers) assigns each to a tier:

- cycles of channels longer than one feature, channels feeding one another, of actors, actors answering to one another, and of holdings, holdings held of one another;
- whether the floor areas of a structure's dwellings fit within it;
- whether a household has more persons than its size;
- whether a child of the head of a household was born before the head.

## Saving

Saving writes each row back as a feature, with each reference as the identifier of the feature it resolves to. A document in the canonical form saves back to the same bytes. Saving checks what loading checks of generated features, of actors, households and persons, of holdings, of names and of finishes, so that a document it writes loads again: a reference to a feature no longer in the place, a record of an actor, a household or a person that loading refuses, a second head of a household, a holding held of itself, a feature named twice, a finish given twice or with too great a factor, a generated feature whose scope is a city block that has not reached its generation, and a generated dwelling or establishment in a city block other than its scope are errors naming the feature that makes them.

## Reordering

Reordering the layers puts every table of every layer in identifier order, in slots from 0, as loading leaves them, and rewrites every reference through the reorders: those of the upper layers to the physical layers and to the region, those of holdings and establishments to the actors and authored households, those within the region, within the actors and authored households and within holdings, and the features the gazetteer names in every layer beneath it. A reference to a feature no longer in the place is an error.
