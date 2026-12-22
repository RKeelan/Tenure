# Validation

Static validation checks a city document and reports what it finds wrong as findings, the format in which the simulation will also report ([Design](../Design.md), "Findings and assessment"). It does not refuse the document: what loading refuses is specified with the layers ([the city document](document.md), [the physical layers](layers.md), [the upper layers](upper-layers.md)), and validation checks what loading lets through, and what an edit to the place can make that loading would refuse. This document specifies the finding format, the tiers of checks, the framework that runs the checks over a whole city or an edit, the checks of tier 1, geometry, those of tier 2, topology, those of tier 3, plausibility, and the command `tenure validate`. The code is in `crates/tenure-core/src/finding.rs`, `crates/tenure-core/src/validate.rs`, `crates/tenure-core/src/validate/` and `crates/tenure/src/commands/validate.rs`.

## Findings

A finding is one thing found wrong with a city. In JSON it is an object:

- `severity`: `error` or `warning`. An error is a city that is wrong: it breaks a rule of the document, or something that reads the document cannot use the features concerned. A warning is a city that may be wrong, or is unlikely, and should be looked at.
- `code`: what was found, in kebab-case, such as `ring-clockwise`. A code keeps its meaning from one release to the next, so an agent can act on a finding by its code without reading the message.
- `features`: the identifiers of the features the finding concerns, the feature it was found in first. Identifiers are unique across the document, so an identifier alone names a feature.
- `numbers`: the numbers the finding rests on, as an object from name to integer, such as the index of a vertex or a coordinate. Each code lists its numbers below. The object is empty for a finding with none.
- `message`: what is wrong and how it might be put right, in a sentence or two, naming the features and the field concerned.

```
{"severity":"error","code":"ring-clockwise","features":["house-17"],"numbers":{},"message":"The footprint of structure `house-17` runs clockwise. Reverse the order of its vertices so that they run counter-clockwise."}
```

For people, a finding is written on one line as its severity, its code, its features separated by commas, a colon and its message:

```
error ring-clockwise house-17: The footprint of structure `house-17` runs clockwise. Reverse the order of its vertices so that they run counter-clockwise.
```

## Tiers

The checks come in four tiers. Tier 1, geometry, tier 2, topology, and tier 3, plausibility, are specified here. Tier 4 checks nothing yet.

- Tier 1, geometry, checks that every point lies within the coordinate limit, rings are valid, lines have at least two vertices and some length, breaklines repeat no vertex, and districts lie within the districts they name.
- Tier 2, topology, checks that every reference resolves to a feature in the place; that the document's ruleset keys resolve against the ruleset, with a person's status in the dimension given with it; that there is no cycle, of one feature or more, of districts within one another, water fed by one another, fortifications placed on one another, channels fed by one another, actors answering to one another or holdings held of one another; that the street graph is connected where it must be; that parcels tile their city blocks, structures and point works lie within their parcels, and frontages lie along their parcels' edges; that positions and spans lie within the lines they lie along and gates are placed on walls; that the floor areas of a structure's dwellings fit within it and a household has no more persons than its size; and that the rules of loading listed below that an edit can break still hold.
- Tier 3, plausibility, checks that features stand where such features can, as gates on their walls and city blocks clear of the streets, and that the city falls within the ruleset's priors ([M63](mechanisms.md#m63-prior)) for a place of its kind, such as street widths by street rank, plot proportions and building types by location. Most of its findings are warnings.
- Tier 4, balance, checks the city as a whole, under stated assumptions and with no simulation, for the food it needs against what its region can grow and carry in a year, its revenues against the cost of its walls and garrison, and its people against its wells, each figure a bound rather than a prediction ([Design](../Design.md), "Findings and assessment").

### What an edit can break

An edit changes the rows of the place, not the records of the document, so it cannot make a record that does not match its layer's schema, a shape given by none or more than one of its forms, a holding or an establishment that gives its object, place, holder or operator wrongly, or a reference to a feature of the wrong layer. It can make every other document that loading refuses. Validation reports each as a finding, in these tiers:

- A reference to a feature no longer in the place: topology. The finding's features are the feature that makes the reference, and its message names the field.
- An identifier given to features of two layers: topology. Validation keeps both features as subjects, each known by its layer and identifier.
- A feature that names itself, in the `within` of a district, the `fed_by` of water or of a channel, the `on` of a fortification, the `overlord` of an actor or the `held_of` of a holding: topology, as a cycle of one feature, by the check of cycles.
- A point more than 2<sup>24</sup> dm from the origin on either axis, including a parcel's point work: geometry, as `coordinate-beyond-limit`.
- A household with a `size` of 0, with a `keeper` and no `kind`, or with a `kind` and a `class` or a `family_of`: topology.
- A rural unit that gives a kind of land twice, an actor that gives a place of its jurisdiction twice or is `authorised` without an `overlord`, a person who gives a dimension of status twice, and a household with two heads: topology.
- A route with no legs: topology.
- A route leg, street segment or water feature that gives a kind twice in `works`: topology.
- A tract with no rural units, districts or parcels, or a feature given twice in one of its lists: topology.
- An entry of the gazetteer with an empty name or naming no feature, and a feature named twice, by one entry or by two: topology.
- A generated feature from a generation its city block has not reached, a generated feature of a layer inside city blocks whose scope is not a city block in the place, and a generated parcel, structure, dwelling or establishment that lies in a city block other than its scope: topology.
- A generated feature whose identifier does not have the generated form, and a feature whose `external` is empty, which saving refuses: topology.

## The framework

### Subjects

Every feature of every layer is a subject, known by its layer and identifier together, and so is the city as a whole. Each check examines one subject. A finding belongs to the subject whose check made it. A feature's findings name the feature first. The city's findings, such as those of balance, name no features, or the features that drive the figure they report.

A feature's bounding box is the box of its points. A line with a width has its box grown on every side by half its width, rounded up. A street segment's line runs from its `from` node to its `to` node, so its box is read from its nodes, and a segment whose node is not in the place is boxed by its `via` points, if it has any. A fortification placed `on` another, the features of the upper layers and the city have no box.

### What a check reads

A check reads its subject, and may read:

- The data of other features, through any chain of references. A check of a structure's entrance reads the street segment the entrance lies along and the segment's nodes, whose points begin and end its line, and a district reads the district it is `within`.
- The ruleset.
- Its neighbours: the features whose bounding boxes meet the subject's, as the spatial index finds them.
- Its referrers: the features that name the subject, as a city block's parcels name it and a household's persons name it.

Validation records what each check reads as the check reads it: each feature whose data it read, whether it read the ruleset, its neighbours, and whether it read its referrers. A check reads nothing else. Without a ruleset, a check that needs one makes nothing of it.

### Order

A city's findings are listed subject by subject: the features layer by layer from the bottom, in the order of [every layer of the document](upper-layers.md#layers), the physical layers first, and in identifier order within each layer, and then the city. A subject's findings are listed in the order of its checks. Validation keeps its subjects in this order, so listing the findings needs no sort, and the same document and ruleset always give the same findings in the same order.

### Incremental validation

Validation keeps, for each subject, its findings, its bounding box and what its checks read, a spatial index of the boxes, and for each feature the features it names. After an edit, it is given the identifiers of the features the edit added, changed or removed, and whether the ruleset changed. A changed identifier stands for the feature of every layer that had it before the edit or has it after. It checks again:

- each changed feature;
- each subject whose check read a changed feature;
- each subject whose check read its referrers, if a changed feature named it before the edit or names it after;
- each subject whose box meets a changed feature's box as it was before the edit or as it is after it;
- each subject whose check read the ruleset, if the ruleset changed;
- the city.

Checking a subject again can change its box even though the subject itself did not change, as a street segment's box changes when one of its nodes moves. When a box changes, the subjects whose boxes meet the old box or the new one, and the subjects whose checks read the subject, are checked again too, and so on until nothing more is to be checked. The findings of the subjects checked again are replaced, and those of a removed feature are dropped.

A check's findings depend only on what it reads, and a subject is checked again whenever something it read could have changed, through any chain of references, through the spatial index or through the features that name it. So the findings after an edit are those a validation of the whole edited city gives, for the features and for the city alike. An edit to the features is checked in time that depends on its neighbourhood rather than on the size of the city, apart from the checks of the city, which are made after every edit. A check of the city that costs much may declare its inputs, so as to be made only when they change.

Validation gives the findings an edit removed and those it added, each in the order above, so that the server can send only the change. A finding that a subject checked again had before and still has is in neither.

## Tier 1: geometry

Coordinates are whole decimetres, and the checks are exact: they use the integer predicates of the geometry module, `crates/tenure-core/src/geom`. Every finding of tier 1 is an error.

### The coordinate limit

The predicates require every coordinate to lie within 2<sup>24</sup> dm of the origin on each axis. Loading refuses a point beyond that, so a loaded document has none, but an edit to the place can make one. The limit is checked first, and a subject with a point beyond it is not checked further. Nor is a check made that would read a point beyond it: a street segment whose node is beyond the limit has no line checked, since the node reports it, though its own `via` points are still checked against the limit, and a district within one beyond the limit is not checked against it.

- `coordinate-beyond-limit`: a point of the subject lies more than 2<sup>24</sup> dm from the origin on an axis. It is reported for the first such point the feature itself holds, in the order of its vertices, followed by the point works for a parcel. Numbers: `x` and `y`, the point; `limit`, 16,777,216.

### Rings

Every ring is checked: the rings of districts, terraces, water and fortifications given as areas, city blocks and parcels, and the footprints of structures. A ring is valid as the geometry module's ring check defines it, and the first problem the check finds is reported, in this order:

- `ring-too-few-vertices`: the ring has fewer than three vertices. Numbers: `vertices`, how many it has.
- `ring-zero-length-edge`: two consecutive vertices are at one point. Edge `i` runs from vertex `i` to vertex `i + 1`, and the last edge from the last vertex back to vertex 0. Numbers: `edge`, the first such edge; `x` and `y`, the point.
- `ring-self-intersection`: two edges meet other than consecutive edges at the vertex they share, or consecutive edges double back over each other. Numbers: `first` and `second`, the edges of the least such pair, `first` the lower.
- `ring-clockwise`: the ring is simple but its vertices run clockwise. A terrace's ring may run either way, so this is not reported for a terrace. No numbers.

### Lines

Every line is checked: the lines of water and fortifications given as lines with a width, the vertices of breaklines, and the lines of street segments, from the `from` node through the `via` vertices to the `to` node. A street segment whose node is not in the place, after an edit removed it, has no line: only its `via` vertices are checked, against the coordinate limit, and the missing node is a matter for topology. The first problem is reported, in this order:

- `line-too-few-vertices`: the line has fewer than two vertices. Numbers: `vertices`, how many it has.
- `line-zero-length`: every vertex of the line is at one point, so it has no length and no position along it can be placed or drawn. A street segment whose two nodes are at one point and that has no `via` vertex elsewhere is such a line. Numbers: `x` and `y`, the point.
- `line-repeated-vertex`: a vertex of a breakline is at the same point as the vertex before it. The terrain cannot be baked with it ([Terrain](terrain.md)). Other lines may repeat a vertex: the repeat makes no piece of the line ([Queries](queries.md)), and is not reported. Numbers: `vertex`, the index of the first repeat; `x` and `y`, the point.

### Districts within districts

- `district-not-within`: the ring of a district does not lie within the ring of the district it names in `within`. A shared edge or vertex counts as within. It is decided only when both rings are simple, in either winding, since containment is not defined otherwise; a ring that is not simple has its own finding. Its features are the district and the district it names. No numbers.

## Tier 2: topology

Topology checks how features refer to one another and to the ruleset, the rules of loading that an edit can break, and how features lie along, on and within the features they name. The city as a whole has one finding of topology, that of the street graph. Every finding of tier 2 is an error. A subject's findings come in the order of the sections below, and within a section in the order listed. Where an index is a number, it counts from 0 in the list the message names.

The checks of where features lie use the integer predicates of the geometry module, as tier 1 does. A check that would read a point beyond the coordinate limit, or compare or measure a ring that is not simple, in either winding, is not made, since the point or the ring has its finding of geometry. Nor is a check made that would read a feature no longer in the place, since the reference to it has its own finding.

### Identifiers and references

- `duplicate-identifier`: a feature of another layer has the subject's identifier. Each feature with the identifier reports it, naming the others in its message. Its features are the subject alone. No numbers.
- `external-empty`: the subject's `external` is empty. No numbers.
- `identifier-not-generated-form`: the subject is generated, but its identifier does not have the generated form ([the city document](document.md#generated-identifiers)). No numbers.
- `generation-not-reached`: the subject is generated, its scope is a city block, and its generation is later than the city block's `generation`. Its features are the subject and the city block. Numbers: `generation`, the subject's; `latest`, the city block's.
- `scope-not-a-city-block`: the subject is a generated feature of a layer inside city blocks, a parcel, a structure, a dwelling or an establishment, and its scope is not a city block in the place. A generated feature of a layer on the plane may have any scope. No numbers.
- `generated-outside-scope`: the subject is a generated parcel, structure, dwelling or establishment whose scope is a city block, and it lies in another city block: the parcel's own, or that of the parcel the structure, the dwelling's structure, or the establishment's structure stands on, or the establishment is on. Its features are the subject, the city block it lies in and its scope. No numbers.
- `dangling-reference`: a reference of the subject names a feature that is no longer in the place. It is reported for each such reference, in the order of the subject's fields, and its message names the field. A reference does not say what the feature was, so its features are the subject alone. Numbers: `index`, the reference's position in its field, for a field that is a list, such as `legs`, `protected_by`, `jurisdiction`, `entrances`, `frontage` or `of`; none otherwise.
- `reference-cycle`: following references of one field from the subject leads back to it. The fields are `within` of a district, `fed_by` of water, `on` of a fortification, `fed_by` of a channel, `overlord` of an actor and `held_of` of a holding. A feature that names itself is a cycle of one feature. Every feature on a cycle reports it, and a feature that leads into a cycle without being on it does not. Where a feature names several, the cycle reported is the first found by following them in order, depth first. Its features are the subject and then the others on the cycle, in the order the references lead. Numbers: `length`, the number of features on the cycle.

### Ruleset keys

Each kind of land of a rural unit and a holding's `land` are resolved against the kinds of land of the ruleset's [`production.json`](ruleset.md#kinds-of-land); the kind of each street segment and route leg against the kinds of leg of its [`markets.json`](ruleset.md#kinds-of-leg), and a gateway's kind against its [kinds of gateway](ruleset.md#kinds-of-gateway); a dwelling's `share`, a household's `class`, each status of a person, with its dimension, and an open holding's `class` against its [`society.json`](ruleset.md#society); an establishment's `kind`, a person's `occupation` and an institutional household's `kind` against the kinds of establishment, occupations and kinds of institutional household of its [`work.json`](ruleset.md#work); an actor's `kind` against the kinds of actor of its [`actors.json`](ruleset.md#kinds-of-actor), where an `authorised` actor's kind needs authorisation; and the `tenure` of each holding and of an establishment's open operator, and the `owner_kind` of an open holding or operator, against the tenures and kinds of owner of its [`holdings.json`](ruleset.md#holdings); and a structure's `kind`, `roof` and `wall`, a fortification's `kind`, the `kind` of each point work on a parcel, each entry in a feature's `works`, a street segment's `rank` and the `kind` of each water feature and region channel against the [kinds of work](ruleset.md#kinds-of-work), materials, [street ranks](ruleset.md#street-ranks) and [kinds of water](ruleset.md#water-networks) of its [`settlements.json`](ruleset.md#settlements-and-works). A structure's kind is a kind of work that stands on a parcel, a building type or open ground, and its roof and walls are materials its building type allows; open ground has neither. A fortification's kind is a kind of work of the `fortification` form, and a point work's kind is a kind of work of the `point` form. The kinds in a route leg's, street segment's or water feature's `works` must be of the `leg`, `segment` or `water` form respectively. A region channel's kind is a kind of water of the `channel` role or, for a channel nothing feeds, of the `source` role. A dwelling's share is one its structure's building type is divided into, and an establishment in a structure is of a kind its structure's kind of work houses; neither is checked while its structure's kind is not a declared kind that stands on a parcel, which has its own finding. Without a ruleset, these checks are not made. Only a feature with a key to resolve reads the ruleset.

- `unknown-ruleset-key`: the subject gives a key that the ruleset does not declare: a kind of land, a kind of leg, a kind of gateway, a dwelling share, a class, a dimension of status, a status, a kind of establishment, an occupation, a kind of institutional household, a kind of actor, a tenure, a kind of owner, a kind of work, a material, a street rank or a kind of water. Its message names the field and the key. Numbers: `index`, the kind's position in `land`, for a rural unit, and the status's position in `statuses`, for a person, and the work's position in `points` or `works`, where applicable.
- `status-not-in-dimension`: a person gives a status in a dimension other than the status's own. It is not reported for a dimension the ruleset does not declare, which has its own finding. Numbers: `index`, the status's position in `statuses`.
- `authorisation-not-needed`: an actor is `authorised`, and its kind of actor needs no authorisation. No numbers.
- `kind-of-work-misplaced`: a structure's `kind` is a kind of work that does not stand on a parcel, a fortification's `kind` has a form other than `fortification`, a point work's `kind` has a form other than `point`, or a kind in `works` has the wrong form for its feature. Its message names the kind's form. Numbers: `index`, the work's position in `points` or `works`, where applicable.
- `water-kind-not-channel`: a region channel's `kind` is a declared kind of water whose role is neither `channel` nor, for a channel nothing feeds, `source`. No numbers.
- `tract-work-without-protection` and `tract-work-without-flooding`: a feature named by a [tract](upper-layers.md#tracts) in `protected_by` or `flooded_by` has no declared kind of work of the required form with the required effect. For a fortification or structure, the check uses its `kind`. For a route leg, street segment or water feature, any entry in its `works` list can supply the effect. These checks read the ruleset only when the tract names a work. The features are the tract and the named feature. Numbers: `index`, the named feature's position in the list.
- `material-not-allowed`: a structure gives a declared material in `roof` or `wall` that its building type does not allow, or gives either while its kind is open ground. Its message names the field. No numbers.
- `share-not-in-building-type`: a dwelling's `share` is a declared share that its structure's kind of work is not divided into. Its features are the dwelling and its structure. No numbers.
- `establishment-not-housed`: an establishment in a structure is of a declared kind that its structure's kind of work does not list among its establishments. Its features are the establishment and its structure. No numbers.

### The rules of loading

- `land-kind-twice`: a rural unit gives a kind of land twice. Numbers: `second`, the position in `land` of the first kind that repeats one before it, and `first`, the position of the one it repeats.
- `work-kind-twice`: a route leg, street segment or water feature gives a kind of work twice. Numbers: `first` and `second`, the positions of the first repeated pair in `works`.
- `route-without-legs`: a route has no legs. No numbers.
- `tract-without-members`: a tract has no rural units, districts or parcels. No numbers.
- `tract-reference-twice`: a tract gives a feature twice in one of its lists. Numbers: `first` and `second`, the positions of the first repeated pair in the list.
- `jurisdiction-place-twice`: an actor gives a place of its jurisdiction twice. Numbers: `first` and `second`, as for `land-kind-twice`, in `jurisdiction`.
- `authorised-without-overlord`: an actor is `authorised` and has no `overlord` to authorise it. No numbers.
- `institutional-household-with-class`: a household with a `kind` has a `class`. No numbers.
- `institutional-household-with-family-of`: a household with a `kind` has a `family_of`. No numbers.
- `household-keeper-without-kind`: a household without a `kind` has a `keeper`. No numbers.
- `household-size-zero`: a household has a `size` of 0. No numbers.
- `household-two-heads`: more than one person heads a household. It is found from the persons that name the household. Its features are the household and its heads. Numbers: `heads`, how many it has.
- `household-more-persons-than-size`: more persons name a household than its `size`. A household without a size, or with a size of 0, is not checked. Numbers: `size`; `persons`, how many name it.
- `status-dimension-twice`: a person gives a dimension of status twice. Numbers: `first` and `second`, as for `land-kind-twice`, in `statuses`.
- `name-empty`: an entry of the gazetteer has an empty name. No numbers.
- `name-names-nothing`: an entry of the gazetteer names no feature. No numbers.
- `feature-named-twice`: the subject is named more than once by the gazetteer, by one entry or by several. It is found from the entries that name the subject. Its features are the subject and the entries that name it. Numbers: `names`, how many times it is named.

### Positions, spans and gates

Positions and spans are measured along lines as [the queries](queries.md#measuring-along-a-line) measure them, so a line's length is the sum of its pieces' lengths rounded to the decimetre. A street segment's line runs from its `from` node through its `via` vertices to its `to` node, and a fortification's is its `line`. A position lies within its line when its offset is at most the line's length, and a span when its `from` is less than its `to` and its `to` is at most the line's length. The checks are made of a structure's entrances, of a fortification placed `on` another, of a parcel's frontage, and of a street node's gate. Whether a gate's node stands at the gate's point along its wall is a matter for plausibility.

- `position-beyond-end`: a position of the subject lies at an offset beyond the end of its line: an entrance of a structure along its street segment, or a fortification placed `on` a fortification given as a line. Its features are the subject and the feature the position lies along. Numbers: `index`, the entrance's position in `entrances`, for a structure; `offset`; `length`, the line's.
- `position-not-on-line`: a fortification is placed `on` a fortification that is not given as a line: one given as a point or an area, or one placed `on` another in turn. A position is measured along a line, as a gate stands in a wall. Its features are the subject and the fortification it is placed on. No numbers.
- `gate-not-placed-on-wall`: a street node's `gate` is a fortification that is not placed `on` another, so the street passes through no wall there. Its features are the node and the gate. No numbers.
- `span-empty`: a span of a parcel's frontage has a `from` no less than its `to`. Its features are the parcel and the street segment, if that is in the place. Numbers: `index`, the span's position in `frontage`; `from`; `to`.
- `span-beyond-end`: a span of a parcel's frontage has a `from` or a `to` beyond the end of its street segment's line. Its features are the parcel and the street segment. Numbers: `index`; `from`; `to`; `length`, the line's.

### Parcels, structures and frontages

Coordinates are whole decimetres, so parcels can share their vertices and edges with their city block and with one another exactly, and the parcels of a city block tile it exactly, with no tolerance: each lies within the city block, edges and vertices shared, no two overlap, and together they cover it. A city block divided along an edge with no whole-decimetre point where the division meets it is given a vertex there. A city block that no parcel names has not been divided, and is not checked. Parcels are compared only with the other parcels of their own city block.

A span of frontage lies along its parcel's edge when the points of the street segment's line at its `from` and at its `to` each lie within half the segment's width and 1 m of the parcel's ring, and the parcel's centroid lies on the span's `side` of the line. The point at an offset lies on the first piece of the line whose measured stretch holds the offset, at the fraction of the piece's measured length that the offset lies past the piece's start, rounded to the nearest decimetre on each axis with halves up. The side of the centroid, rounded in the same way, is the side of the nearest piece of the line, as the query `along` decides it. A span on the `centre` of a street has no side to check, nor has a parcel whose rounded centroid the query puts on the `centre`, as one at the head of a dead-end street can. The reach of 1 m allows for a frontage on the edge of the street, half its width from the centreline, and a little more; how close a parcel lies to its street is otherwise a matter for plausibility. Only a span that lies within its line is checked.

The [drawing rules](presentation.md#frontages-and-entrances) assign visible stretches to walls. A valid span alone establishes neither a door location nor a right to project over the street.

- `parcel-outside-block`: a parcel does not lie within its city block. Its features are the parcel and the city block. No numbers.
- `parcels-overlap`: two parcels of a city block overlap. Parcels that share only edges or vertices do not. It is reported by the city block for each such pair, in identifier order. Its features are the city block and the two parcels. No numbers.
- `block-not-tiled`: a city block's parcels lie within it without overlapping, but leave part of it uncovered. It is not reported while a parcel lies outside the city block, two of its parcels overlap, or a parcel's ring is not simple. Numbers: `uncovered`, the area its parcels leave uncovered, in square decimetres, rounded up.
- `structure-off-parcel`: a structure's footprint does not lie within its parcel's ring, edges and vertices shared. Its features are the structure and the parcel. No numbers.
- `frontage-off-parcel-edge`: a span of a parcel's frontage has an end that does not lie near the parcel's ring, or lies on the side of the street the parcel does not lie on. The message says which. Its features are the parcel and the street segment. Numbers: `index`, the span's position in `frontage`.
- `point-work-off-parcel`: a point work's `at` lies outside its parcel's ring. Edges and vertices are within the parcel. Its feature is the parcel. Numbers: `index`, the work's position in `points`.

### Dwellings

The dwellings of a structure have, in all, no more floor area than the structure holds: the area of its footprint in square metres, rounded down, on each of its storeys. A structure has one storey for each 200 cm of its height, rounded down, held between the least and the most [storeys](ruleset.md#kinds-of-work) of its building type when validated against a ruleset that declares its kind as one, and otherwise at least one. A structure with no dwellings is not checked.

This estimate bounds dwelling area for topology. It supplies no actual floor count for an ordinance or drawing. See [design capacity](presentation.md#elevation-and-capacity).

- `dwellings-exceed-structure`: the floor areas of a structure's dwellings sum to more than it holds. It is found from the dwellings that name the structure. Its features are the structure and its dwellings. Numbers: `floor_area`, the sum, in square metres; `capacity`, what the structure holds.

### The street graph

The street graph is checked as a whole, as a check of the city. Every street segment joins its two nodes, whatever its kind, so segments on land and on water are checked as one graph. The nodes that must be reached are the node of every gateway, every node with a `gate`, and both nodes of every segment that an entrance or a span of frontage lies along, and they must all lie in one connected part of the graph. A node with no segments is not reported, nor is a part with none of these nodes. The check reads every street node, street segment, gateway, structure and parcel, and is made after every edit.

- `street-graph-disconnected`: the nodes that must be reached lie in more than one part of the street graph. The part with the most of them is kept, and among parts with equally many, the one whose least identifier of them comes first. Its features are those nodes of the other parts, part by part in the order of their least identifiers of them, and in identifier order within each. The message names them part by part. Numbers: `parts`, the number of parts with nodes that must be reached.

## Tier 3: plausibility

Plausibility checks what a document may say and a real city would seldom show. Its findings are warnings, except that two parcels on the same land are an error. They come in the order of the sections below, and within a section in the order listed. As in topology, a check that would read a point beyond the coordinate limit, a ring that is not simple or a feature no longer in the place is not made.

### Where features stand

These checks need no ruleset. The allowances are constants of the validator, since a ruleset declares none.

- `gate-node-off-gate`: a street node with a `gate` stands further from the gate's point on its wall than half the wall's `width` and 1 m. The gate's point is the point of the wall's line at the gate's `offset`, found as for a frontage in topology. Its features are the node and the gate. Numbers: `x` and `y`, the gate's point; `distance`, in decimetres, rounded down.
- `block-on-street`: a city block reaches into the carriageway of a street segment. The carriageway is the land within half the segment's `width` of its line, less an allowance of 1 m, or of a quarter of the width if that is less. Half the width is left off each end of the line, so that a street that ends at another does not reach across it. Of a segment no longer than its width, only the largest disc about its middle that lies within its ends, less 1 dm for rounding, is compared. It is reported for each such segment. Its features are the city block and the segment. No numbers.
- `parcel-on-street`: a parcel reaches into the carriageway of a street segment, decided in the same way, and its city block does not reach into that of the same segment. Its features are the parcel and the segment. No numbers.
- `parcels-overlap-across-blocks`: two parcels of different city blocks share land. Sharing an edge is not an overlap. Topology reports parcels of one city block that overlap. The parcel first in identifier order reports it, and its features are the two parcels. It is an error. No numbers.
- `frontage-gap`: both ends of a span of frontage lie along the parcel's edge, as topology decides it, and a point of the span between them does not. The points compared are 1 m apart from the span's `from`. Its features are the parcel and the street segment. Numbers: `index`, the span; `offset`, the first such point.
- `entrance-on-wrong-side`: an entrance of a structure is on one side of its street segment and the centroid of the footprint on the other. An entrance on the `centre` is on neither side, nor is a structure whose centroid is on the line or past an end of it. Its features are the structure and the segment. Numbers: `index`, the entrance.
- `entrance-far-from-structure`: the point of an entrance on its street segment's line lies further from the footprint than half the segment's `width` and 100 m. A door can stand well back from the street, at the end of a deep plot or in a precinct. Its features are the structure and the segment. Numbers: `index`, the entrance; `distance`, in decimetres, rounded down.
- `structures-overlap`: the footprints of two buildings share ground. Sharing a wall is not an overlap. Open ground, which a building may stand on or around, is not a building: a structure of `height` 0, or of a kind the ruleset declares with the form `ground`. The structure first in identifier order reports it, and its features are the two structures. No numbers.

### Which priors apply

The other checks compare the city with the ruleset's priors ([M63](mechanisms.md#m63-prior), [the ruleset](ruleset.md#plan-priors)). A ruleset without a prior gives no finding for it.

The document does not say which kind of settlement the city is. A measure of one feature is therefore compared with the rows of every kind, and reported only if no row that could apply admits it. The finding gives the nearest range of a row that does apply, and its message names that row's kind of settlement.

A row with a `location` applies where the location's properties hold:

- `street_rank` holds for a street segment of that rank, and for a parcel, or a building on one, with frontage on such a segment. If the parcel fronts a segment without a rank, and none of that rank, whether it holds is not known.
- `frontage` holds, if true, for a street segment and for a parcel with frontage, and, if false, for a parcel without.
- `market_distance`, `centre_distance`, `enclosure` and `quarter` are never known. The document does not say where the centre is, which market counts, what a wall encloses or which quarter a place is in.
- Nothing is known of the location of a city block, a rural unit or a holding.

A row whose location is not known to hold can admit a measure, but is never the reason for a finding.

### One feature against the priors

Each finding here has the numbers `least` and `most`, the bounds of the range it reports, as well as its own.

- `street-width-unusual`: the `width` of a street segment is outside `street_widths` for its `rank`. A segment without a rank is not checked. Numbers: `width`, in decimetres.
- `block-area-unusual`: the area of a city block with at least two parcels is outside `block_area`. A city block held whole, such as a cathedral close, is not a block of plots. Numbers: `area`, in square metres, rounded down.
- `plot-frontage-unusual`: the frontage of an ordinary plot is outside `plot_frontage`. A plot is ordinary if a structure on it is of a building type that some row lists in `buildings`. Churches, halls and castles are thus left out unless a ruleset lists them. A plot with several spans, as at a corner, may be measured along any one of them or along them all, and is reported only if neither any span nor their total is in the range. The one nearest the range is reported, the shorter of two as near: the shortest span if all are above the range, the total if all are below it, and whichever is nearest if some are above and some below. Numbers: `frontage`, the span or total reported, in decimetres.
- `plot-depth-unusual`: the depth of an ordinary plot with frontage is outside `plot_depth`. The depth is the distance from the street segment's line to the furthest vertex of the parcel, less half the segment's `width`. A plot with several spans has a depth from each, and is reported only if none is in the range. Numbers: `depth`, in decimetres, the depth nearest the range, the lesser of two as near.
- `building-low-for-storeys`: a building of a type listed in `buildings` is too low to have the least of its `storeys`, at 2 m for each. The document gives a height and no count of storeys. A height is not checked against the most, since it may include a tall roof. Numbers: `storeys`, the most the height has room for.
- `building-dwellings-unusual`: the number of dwellings of a building of a type listed in `buildings` is outside `households_per_building`, taking each dwelling to house one household. A building without dwellings has not been divided, and is not checked. Numbers: `dwellings`.
- `village-households-unusual`: a rural unit has fewer `households` than `households_per_village`. One with more may stand for several villages. A rural unit with no households is not checked, here or below. Numbers: `households`.
- `land-per-household-unusual`: the `area` of a kind of land of a rural unit, divided by its households, is outside `land_per_household` for that kind. It is reported for each such kind. Numbers: `index`, the item of `land`; `area`, in square metres for each household, rounded down.

### Shares of the city

These are findings of the city as a whole, and name no features. A share is measured only among at least 50 features, since a few say little of a proportion. The bounds of a range are rounded outward to whole features, and each is then widened by two standard deviations of a count drawn at that share: for `n` features and a bound of `p` thousandths, `2 × √(n × p × (1000 − p)) / 1000` features, rounded up. A city drawn at the ruleset's own share differs from it by chance, and many ranges are a single figure. Only a row whose location is known to hold is compared, and a share by location is of the features there.

The city is compared with each kind of settlement in turn, and the findings are those of the kind with the fewest, the first in the ruleset's order if several have as few. A kind that gives no share the city can be measured against is passed over.

Each finding has the numbers `share`, in thousandths, rounded half up; `least` and `most`, the ruleset's range, not widened; `count`, the features counted; and `of`, the features among which they are counted.

- `building-share-unusual`: the share of a building type among the structures that are buildings is outside its `share` in `buildings`.
- `material-share-unusual`: the share of a material among the roofs or walls of a building type is outside its range in `roofs` or `walls`. A structure that gives no material has its type's default.
- `dwelling-share-unusual`: the share of a dwelling share among the dwellings of a building type is outside its range in `dwellings`.
- `class-share-unusual`: the share of a class among the open holdings of dwellings that give one is outside `classes`. Holdings of owner kinds that let the dwelling are left out, since their class is the landlord's.
- `tenure-share-unusual`: the share of parcels or dwellings held under a tenure, among those with a holding, is outside `tenures`. One held under several tenures counts under each.

### Priors that no check reads

- `people_per_hectare`, `per_thousand_residents` and `people_per_square_kilometre` need the number of residents. The document holds only the households and persons a builder names, and ordinary residents come with populating a run. The `spacing` of facilities is in this group of rows but needs no residents; it is not checked, since the document does not say what area the facilities are to cover.
- `statuses` and `household_size` are shares and sizes of the whole population, and the persons and households a builder names are the exceptional ones. The same holds for the classes of authored households, so `classes` is measured from open holdings.
- `dwelling_holdings` and `land_in_hand` turn on who occupies a dwelling or works a superior's land, which the document gives only in part, through chains of holdings.
- `land_use` and `land_by_status` are shares of the settlement's area, and the document gives neither the use nor the holder's status for all of it.
- `field_aspect` and `animals_per_thousand_households` describe fields and herds, which the document does not hold.
- `tenures` of objects other than parcels and dwellings: a rural unit's land is held by area, and its other objects are not in the document.

## The command

```
tenure validate <city> [--ruleset <dir>]
```

The city directory is read and its layers loaded as [the city document](document.md) specifies, and every layer is validated. Like `tenure query`, it only reads the city: it takes no lock, and it refuses the city while a save is unfinished ([Queries](queries.md#the-command)).

A city does not name its ruleset: a scenario pairs a city with one ([Design](../Design.md), "Modes"). The ruleset is given with `--ruleset`, the path of a ruleset directory, loaded as [the ruleset format](ruleset.md) specifies. Without one, the checks that need a ruleset are not made, and if any check needed one, the output says so in a note. The note is not a finding: a missing ruleset is a matter of how the command was run, not of the city, so it is not counted as a warning and does not change the exit status.

It validates the city and prints the findings, in the order above, with how many of them are errors and how many warnings:

```
{"errors":1,"warnings":0,"findings":[{"severity":"error","code":"ring-clockwise","features":["house-17"],"numbers":{},"message":"…"}]}
```

When a check needed a ruleset and none was given, the object also has the key `note`, whose value says so.

With `--format text` it prints each finding on a line of its own, then a line of the counts, as `1 error, 0 warnings`, then the note on a line of its own, if there is one.

The exit status says whether the city has errors:

- 0: the city has no finding that is an error. It may have warnings.
- 3: the city has at least one finding that is an error. The findings are printed on standard output as above, and nothing on standard error.
- 1: the command failed, as every command fails, with a JSON error on standard error, of kind `invalid-city` when the city directory cannot be read, a save of it is unfinished, or its layers do not load, and of kind `invalid-ruleset` when the ruleset directory cannot be read or its ruleset does not load.
- 2: the command line is wrong.
