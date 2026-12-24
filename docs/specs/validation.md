# Validation

Static validation checks a city document and reports what it finds wrong as findings, the format in which the simulation will also report ([Design](../Design.md), "Findings and assessment"). It does not refuse the document: what loading refuses is specified with the layers ([the city document](document.md), [the physical layers](layers.md), [the upper layers](upper-layers.md)), and validation checks what loading lets through, and what an edit to the place can make that loading would refuse. This document specifies the finding format, the tiers of checks, the framework that runs the checks over a whole city or an edit, the checks of tier 1, geometry, those of tier 2, topology, those of tier 3, plausibility, those of tier 4, balance, and the command `tenure validate`. The code is in `crates/tenure-core/src/finding.rs`, `crates/tenure-core/src/validate.rs`, `crates/tenure-core/src/validate/` and `crates/tenure/src/commands/validate.rs`.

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

The checks come in four tiers. Each is specified below.

- Tier 1, geometry, checks that every point lies within the coordinate limit, rings are valid, lines have at least two vertices and some length, breaklines repeat no vertex, and districts lie within the districts they name.
- Tier 2, topology, checks that every reference resolves to a feature in the place; that the document's ruleset keys resolve against the ruleset, with a person's status in the dimension given with it; that there is no cycle, of one feature or more, of districts within one another, water fed by one another, fortifications placed on one another, channels fed by one another, actors answering to one another or holdings held of one another; that streets reach every gate and gateway, and the street graph is connected where it must be; that parcels tile their city blocks, structures and point works lie within their parcels, and frontages lie along their parcels' edges; that positions and spans lie within the lines they lie along and gates are placed on walls; that the floor areas of a structure's dwellings fit within it and a household has no more persons than its size; and that the rules of loading listed below that an edit can break still hold.
- Tier 3, plausibility, checks that features stand where such features can, as gates on their walls and city blocks clear of the streets, and that the city falls within the ruleset's priors ([M63](mechanisms.md#m63-prior)) for a place of its kind, such as street widths by street rank, plot proportions and building types by location. Most of its findings are warnings.
- Tier 4, balance, checks the city as a whole, under stated assumptions and with no simulation, for the food it needs against what its region can grow and carry in a year, and its people against its water, each figure a bound rather than a prediction ([Design](../Design.md), "Findings and assessment").

### What an edit can break

An edit changes the rows of the place, not the records of the document, so it cannot make a record that does not match its layer's schema, a shape given by none or more than one of its forms, a holding or an establishment that gives its object, place, holder or operator wrongly, or a reference to a feature of the wrong layer. It can make every other document that loading refuses. Validation reports each as a finding, in these tiers:

- A reference to a feature no longer in the place: topology. The finding's features are the feature that makes the reference, and its message names the field.
- An identifier given to features of two layers: topology. Validation keeps both features as subjects, each known by its layer and identifier.
- A feature that names itself, in the `within` of a district, the `fed_by` of water or of a channel, the `on` of a fortification, the `overlord` of an actor or the `held_of` of a holding: topology, as a cycle of one feature, by the check of cycles.
- A point more than 2<sup>24</sup> dm from the origin on either axis, including a parcel's point work: geometry, as `coordinate-beyond-limit`.
- A household with a `size` of 0, with a `keeper` and no `kind`, or with a `kind` and a `class` or a `family_of`: topology.
- A rural unit that gives a kind of land, a bond or a status twice, an actor that gives a place of its jurisdiction twice or is `authorised` without an `overlord`, a person who gives a dimension of status twice, a head with a `relation`, a household with two heads, and an institutional household with a member who is not a `dependant`: topology.
- A route with no legs: topology.
- A route leg, street segment or water feature that gives a kind twice in `works`: topology.
- A tract with no rural units, districts or parcels, or a feature given twice in one of its lists: topology.
- An entry of the gazetteer with an empty name or naming no feature, and a feature named twice, by one entry or by two: topology.
- A finish given twice, or with a `factor` above 1,000: topology.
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

Validation records what each check reads as the check reads it: each feature whose data it read, whether it read the ruleset, its neighbours, and whether it read its referrers. A check reads nothing else. The checks of the city are the exception: they are made after every edit, so what they read need not be recorded. Without a ruleset, a check that needs one makes nothing of it.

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

A list of [edits](edits.md#the-check) to the streets is refused if it adds an error of tier 1 or 2, by rules of its own for telling which errors are new. That check runs the same checks on the subjects the edits can affect, before and after them, and keeps nothing between lists.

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

Each kind of land of a rural unit and a holding's `land` are resolved against the kinds of land of the ruleset's [`production.json`](ruleset.md#kinds-of-land); the bonds and statuses of a rural unit's `people` against the bonds and statuses of its [`society.json`](ruleset.md#society); the kind of each street segment and route leg against the kinds of leg of its [`markets.json`](ruleset.md#kinds-of-leg), and a gateway's kind against its [kinds of gateway](ruleset.md#kinds-of-gateway); a dwelling's `share`, a household's `class`, each status of a person, with its dimension, and an open holding's `class` against its [`society.json`](ruleset.md#society); an establishment's `kind`, a person's `occupation` and an institutional household's `kind` against the kinds of establishment, occupations and kinds of institutional household of its [`work.json`](ruleset.md#work); an actor's `kind` against the kinds of actor of its [`actors.json`](ruleset.md#kinds-of-actor), where an `authorised` actor's kind needs authorisation; and the `tenure` of each holding and of an establishment's open operator, and the `owner_kind` of an open holding or operator, against the tenures and kinds of owner of its [`holdings.json`](ruleset.md#holdings); and a structure's `kind`, `roof` and `wall`, a fortification's `kind`, the `kind` of each point work on a parcel, each entry in a feature's `works`, a street segment's `rank` and the `kind` of each water feature and region channel against the [kinds of work](ruleset.md#kinds-of-work), materials, [street ranks](ruleset.md#street-ranks) and [kinds of water](ruleset.md#water-networks) of its [`settlements.json`](ruleset.md#settlements-and-works). A structure's kind is a kind of work that stands on a parcel, a building type or open ground, and its roof and walls are materials its building type allows; open ground has neither. A fortification's kind is a kind of work of the `fortification` form, and a point work's kind is a kind of work of the `point` form. The kinds in a route leg's, street segment's or water feature's `works` must be of the `leg`, `segment` or `water` form respectively. A region channel's kind is a kind of water of the `channel` role or, for a channel nothing feeds, of the `source` role. A dwelling's share is one its structure's building type is divided into, and an establishment in a structure is of a kind its structure's kind of work houses; neither is checked while its structure's kind is not a declared kind that stands on a parcel, which has its own finding. Without a ruleset, these checks are not made. Only a feature with a key to resolve reads the ruleset.

- `unknown-ruleset-key`: the subject gives a key that the ruleset does not declare: a kind of land, a kind of leg, a kind of gateway, a dwelling share, a class, a dimension of status, a status, a bond, a kind of establishment, an occupation, a kind of institutional household, a kind of actor, a tenure, a kind of owner, a kind of work, a material, a street rank or a kind of water. Its message names the field and the key. Numbers: `index`, the position in `land` or `people`, for a rural unit, and the status's position in `statuses`, for a person, and the work's position in `points` or `works`, where applicable.
- `status-not-in-dimension`: a person gives a status in a dimension other than the status's own. It is not reported for a dimension the ruleset does not declare, which has its own finding. Numbers: `index`, the status's position in `statuses`.
- `people-status-bondable`: a rural unit gives people of a status that is held only under a bond, so they would have no master. Their `bond` is given instead. Numbers: `index`, the position in `people`.
- `authorisation-not-needed`: an actor is `authorised`, and its kind of actor needs no authorisation. No numbers.
- `kind-of-work-misplaced`: a structure's `kind` is a kind of work that does not stand on a parcel, a fortification's `kind` has a form other than `fortification`, a point work's `kind` has a form other than `point`, or a kind in `works` has the wrong form for its feature. Its message names the kind's form. Numbers: `index`, the work's position in `points` or `works`, where applicable.
- `water-kind-not-channel`: a region channel's `kind` is a declared kind of water whose role is neither `channel` nor, for a channel nothing feeds, `source`. No numbers.
- `tract-work-without-protection` and `tract-work-without-flooding`: a feature named by a [tract](upper-layers.md#tracts) in `protected_by` or `flooded_by` has no declared kind of work of the required form with the required effect. For a fortification or structure, the check uses its `kind`. For a route leg, street segment or water feature, any entry in its `works` list can supply the effect. These checks read the ruleset only when the tract names a work. The features are the tract and the named feature. Numbers: `index`, the named feature's position in the list.
- `material-not-allowed`: a structure gives a declared material in `roof` or `wall` that its building type does not allow, or gives either while its kind is open ground. Its message names the field. No numbers.
- `share-not-in-building-type`: a dwelling's `share` is a declared share that its structure's kind of work is not divided into. Its features are the dwelling and its structure. No numbers.
- `establishment-not-housed`: an establishment in a structure is of a declared kind that its structure's kind of work does not list among its establishments. Its features are the establishment and its structure. No numbers.

Two rules of dwelling shares are not checked. A household that runs an establishment in its home may live in a share that its [building type](ruleset.md#kinds-of-work) does not allow the establishment, and a dwelling may be held under a tenure that does not suit whether its [share](ruleset.md#dwelling-shares) is let by the night.

### The rules of loading

- `land-kind-twice`: a rural unit gives a kind of land twice. Numbers: `second`, the position in `land` of the first kind that repeats one before it, and `first`, the position of the one it repeats.
- `people-given-twice`: a rural unit gives a bond or a status twice. Numbers: `first` and `second`, as for `land-kind-twice`, in `people`.
- `bound-people-without-master`: a rural unit gives people under a bond, and no holding is of the rural unit or of land in it, so they have no master. Loading does not refuse this. It is found from the holdings that name the rural unit. No numbers.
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
- `institutional-household-with-kin`: a member of a household with a `kind` has a `relation` other than `dependant`. Its features are the household and those members. No numbers.
- `child-born-before-head`: a `child` of the head of an ordinary household was `born` in an earlier year than the head. Loading does not refuse this. It is found where the document gives both years and the household has one head. Its features are the household, the child and the head. Numbers: `child` and `head`, the years.
- `head-with-relation`: the head of a household has a `relation`. No numbers.
- `household-more-persons-than-size`: more persons name a household than its `size`. A household without a size, or with a size of 0, is not checked. Numbers: `size`; `persons`, how many name it.
- `status-dimension-twice`: a person gives a dimension of status twice. Numbers: `first` and `second`, as for `land-kind-twice`, in `statuses`.
- `name-empty`: an entry of the gazetteer has an empty name. No numbers.
- `name-names-nothing`: an entry of the gazetteer names no feature. No numbers.
- `feature-named-twice`: the subject is named more than once by the gazetteer, by one entry or by several. It is found from the entries that name the subject. Its features are the subject and the entries that name it. Numbers: `names`, how many times it is named.
- `finish-factor-too-high`: one of the town's [finishes](upper-layers.md#finishes) has a `factor` above 1,000. Numbers: `factor`.
- `finish-given-twice`: more than one feature gives the same finish. It is a check of the city. Its features are those that give the finish. No numbers.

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

The street graph is checked as a whole, as a check of the city. Every street segment joins its two nodes, whatever its kind, so segments on land and on water are checked as one graph. The nodes that must be reached are the node of every gateway, every node with a `gate`, and both nodes of every segment that an entrance or a span of frontage lies along, and they must all lie in one connected part of the graph. A node with no segments is not a part, and a part with none of these nodes is not reported. The check reads every street node, street segment, gateway, structure and parcel, and is made after every edit.

- `node-without-street`: no street segment, of any kind, starts or ends at the node of a gateway or a node with a `gate`, so nobody can come through. A city with no street segments, as a hamlet may be, gives no finding. Its features are the node, its gate and its gateways in identifier order. No numbers.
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
- `dwelling-small-for-household`: a dwelling [holds](ruleset.md#dwelling-shares) fewer people than the least of `household_size`. One of a share without `floor_per_person` is not checked. Numbers: `people`, the most it holds.
- `village-households-unusual`: a rural unit has fewer `households` than `households_per_village`. One with more may stand for several villages. The rural unit's `people` are counted in households of the fewest persons in any row's `household_size`, which favours the rural unit. One with no `households` of its own, such as an estate worked by slaves, is not a village and is not checked. Numbers: `households`, those its `people` would make included.
- `land-per-household-unusual`: the `area` of a kind of land of a rural unit, divided by its households, is outside `land_per_household` for that kind. The rural unit's `people` are counted as households of any size from the least to the most of any row's `household_size`, and there is a finding only if none admits the area. A rural unit with neither households nor `people` is not checked. It is reported for each such kind. Numbers: `index`, the item of `land`; `area`, in square metres for each household, rounded down.

### Shares of the city

These are findings of the city as a whole, and name no features. A share is measured only among at least 50 features, since a few say little of a proportion. The bounds of a range are rounded outward to whole features, and each is then widened by two standard deviations of a count drawn at that share: for `n` features and a bound of `p` thousandths, `2 × √(n × p × (1000 − p)) / 1000` features, rounded up. A city drawn at the ruleset's own share differs from it by chance, and many ranges are a single figure. Only a row whose location is known to hold is compared, and a share by location is of the features there.

The city is compared with each kind of settlement in turn, and the findings are those of the kind with the fewest, the first in the ruleset's order if several have as few. A kind that gives no share the city can be measured against is passed over.

Each finding has the numbers `share`, in thousandths, rounded half up; `least` and `most`, the ruleset's range, not widened; `count`, the features counted; and `of`, the features among which they are counted.

- `building-share-unusual`: the share of a building type among the structures that are buildings is outside its `share` in `buildings`.
- `material-share-unusual`: the share of a material among the roofs or walls of a building type is outside its range in `roofs` or `walls`. A structure that gives no material has its type's default.
- `dwelling-share-unusual`: the share of a dwelling share among the dwellings of a building type is outside its range in `dwellings`.
- `class-share-unusual`: the share of the city's dwellings that are home to a class is outside `classes`, whichever classes live in the dwellings for which the document gives none: the known homes of the class are more than the most of all the dwellings, or with every unknown one added are fewer than the least. The least of 50 is of the dwellings whose class is known, and the finding has one more number, `unknown`, the dwellings whose class is not. Who lives in a dwelling, and so whose class is counted, is worked out thus:
    - A dwelling that has holdings is lived in by the holder of one of them, and a dwelling that has none by the holder of a holding of the parcel its structure stands on. Of a chain of holdings of one object, it is the holder at the bottom, so a tenant is counted and not the owner. Of several holdings at the bottom, as where none is held of another, landlords' are passed over, and the holder is an authored household before an open holder, and that before a corporate actor. Of several of one sort it is the first in identifier order.
    - An open holding is of a household that lives there, and has the holding's `class`, unless its owner kind lets what it holds. It is then a landlord's, whose tenant the document does not give.
    - An authored household has its own `class`. An institutional household has none.
    - Each household is counted once, in one dwelling, though it holds several, as an owner may hold a parcel with several dwellings that have no holdings of their own. The class of the others is unknown.
    - The class of a dwelling is unknown too if its holder is a landlord, a corporate actor or a household with no class, or if it has no holder.
- `tenure-share-unusual`: the share of parcels or dwellings held under a tenure, among those with a holding, is outside `tenures`. One held under several tenures counts under each.

### Priors that no check reads

- `people_per_hectare`, `per_thousand_residents` and `people_per_square_kilometre` need the number of residents. The document holds only the households and persons a builder names, and ordinary residents come with populating a run. The `spacing` of facilities is in this group of rows but needs no residents; it is not checked, since the document does not say what area the facilities are to cover.
- `statuses` and `household_size` are shares and sizes of the whole population, and the persons and households a builder names are the exceptional ones. Other checks read `household_size` only for the size of a usual household. `classes` is measured, since most holdings of homes give the class of the household that lives there.
- `occupations` are shares of all the heads of a class's households, and the document gives the occupations only of the persons a builder names.
- `dwelling_holdings` and `land_in_hand` turn on who occupies a dwelling or works a superior's land, which the document gives only in part, through chains of holdings.
- `land_use` and `land_by_status` are shares of the settlement's area, and the document gives neither the use nor the holder's status for all of it.
- `field_aspect` and `animals_per_thousand_households` describe fields and herds, which the document does not hold.
- `tenures` of objects other than parcels and dwellings: a rural unit's land is held by area, and its other objects are not in the document.

## Tier 4: balance

A balance sets the least the city needs of something against the most it can have. Both are bounds that favour the city: where the document and the ruleset leave a choice, a balance takes the one that asks less of the city or gives it more. A finding therefore means that the city cannot work even on the kindest of the assumptions below, and is an error. A city with no finding may still fail, since a run also has prices, seasons, losses and bad years, and passing is not a sign that its people eat well, even by a wide margin. A run that feeds a city, year after year, that a balance says cannot be fed has a fault in it.

Balances are findings of the city as a whole. They need the ruleset, and a balance for which the ruleset has no figures, or sets no limit, gives no finding.

### Rations

What people need is measured in rations. A ration is what a grown man needs of a good in a day, by the class whose ladder of wants asks least of it ([Ladders of wants](ruleset.md#ladders-of-wants)). The ruleset gives needs in quantities of goods and has no measure of the energy in food, so a ration has none either.

A ration is held in billionths. What is needed is rounded down to a whole ration and what is available rounded up, each in every figure reported and in the comparison, so rounding never makes a finding. The worth of a good and the yield of land are also rounded up, to a billionth.

### People

The document names only the exceptional households, so the people are counted from the homes.

- Every dwelling is lived in, all year. This is the one assumption about people that is not the kindest, since a home may stand empty, and it is what the balance tests: whether the city as it is drawn, with its homes lived in, could work. The message of each finding says so.
- A dwelling whose `share` is the first of the ruleset's [dwelling shares](ruleset.md#dwelling-shares), the whole of a building, houses a household with the fewest persons that any row of priors gives in `household_size`, and 1 with no prior, or as many as it [holds](ruleset.md#dwelling-shares) if that is fewer. A dwelling of any other share, such as a floor, a room or a bed, houses one person.
- One person in each household is grown, and consumes the least share that the `scale` gives a band not wholly below adulthood. The others consume the least share it gives anyone. Adulthood is the youngest `at_least` of the [labour groups](ruleset.md#labour-groups) with a `share` of 1000, who do the whole of an adult's work. With no such group, or one with no least age, the ruleset does not say who is grown, and every band counts. Real households have more grown members, which favours the city.
- An authored household is counted once, however many dwellings it occupies. It occupies those it holds and, where it is kept by an actor or is an actor's family, those the actor holds. A dwelling with no holding of its own is held by the holder of its parcel. A dwelling held by an actor with no such household, or let by an actor to a holder left open, houses people like any other. An ordinary household whose `size` is below the usual fewest has that many persons, and a greater `size` does not raise it. One that occupies no dwelling lives in one of those that house the most people.
- The members of an institutional household may be the people of the dwellings. Each takes the place of one grown person in them, so a hospital's inmates are not counted again as the people of its beds. Members who eat at home (`residence` is `part`) are the people of dwellings already. A household that eats in and whose `size` the document does not give may be anyone in the city, so there is no finding.
- An institutional household is fed when the document gives its `size`, its members eat in (`residence` is `full`), it is always present, its keeper is not seated outside, and its kind gives `rations`. Each member draws the leanest of the rations. Other institutional households, visitors, and the animals any of them keeps are left out, which favours the city.

### Food

The staple is the first need on each class's ladder of wants, on the rungs that apply every day. The balance is of the staple alone: a city short of relish or fuel is worse off, but it is the staple it cannot do without. If every good that fills the staple is forbidden on some [mark](ruleset.md#marks), people may go without it, and there is no finding.

Each good has a worth, the most rations that a quantity of it can become. A good that fills the staple is worth the rations it is, to the class that needs least of it. Any other good is worth what a recipe makes of it, through as many recipes as it takes, as wheat in the sheaf is worth the bread its flour bakes to. A recipe's whole worth is put on each input that comes from a harvest or from outside, and none on inputs that can be had without a harvest: flow goods, the output of herds, sites of extraction and common rights, and what is made of these alone. If one of these can itself become the staple, as a fishery's catch might, the document does not bound the supply and there is no finding. Nor is there one if recipes can make more of a good out of itself.

The food the city can have is what its own blocks grow and the most it can be sent. The most it can be sent is the least of three limits, in rations a day:

- Land. Each rural unit's land yields what its courses grow in a usual year, a harvest factor of 1000, less seed, spread over the days of the shortest year of the ruleset's [calendar](ruleset.md#the-base-year). Added to this is all that outside markets sell in a year.
- Carriage. The same, but a unit sends no more than its routes carry. A route carries what the narrowest of its legs does.
- Gateways. All that the gateways pass in a day, whether it comes from rural units or outside markets.

The assumptions, each of which favours the city:

- All that a rural unit's land grows can go to the city, and nothing is taken off for what the unit's own people eat, those of its households or those in its `people`. Shares of the crop owed in kind leave the field before they eat, as does the harvest of land held by others, and the document does not bound either.
- All land is of the best grade, and every input that raises the yield is given at its best level, at no cost.
- The land that is grown on keeps its condition, irrigated land has all its water, and crops, recipes, herds and conversions that depend on a switch are always allowed. Nothing is lost in the field, in store or on the way.
- Each kind of land carries the crops of its `courses` on their shares, fallow included, since those are the ruleset's own. Where the `plan` is `responsive`, the whole of it carries the best course. Land that can be converted, or that reverts to another kind when what it depends on fails, yields as the best kind it can become, directly or by steps.
- An outside market counts, as the design treats food bought from outside as food. The scenario places the markets behind gateways, so every market in the ruleset is taken to be open to the city. Its limit is the `quantity` it sells in a year. A market that sells without limit, or a ruleset with no outside market, makes this limit, and with it land's and carriage's, unbounded. Money to buy the food is not counted.
- Goods with a worth can come through the gateways in other ways, whose amounts the document does not bound, and which make the same limits unbounded: a [remittance](ruleset.md#remittances) that may be paid in them, from the outside world or from any actor, who may be seated there; a [consignment](ruleset.md#consignments) of them to a store, from a gateway or by an actor of a kind seated outside; and a toll on goods passing a point or crossing a gateway that may be taken in them, since it may be laid on goods on their way elsewhere.
- Goods with a worth can also reach people from the outside world without passing a gateway, and then there is no finding: as the money good; by the leak of a [monopoly](ruleset.md#monopolies-of-goods) of them whose source is outside; as the plunder of a [campaign](ruleset.md#campaigns); or, when the document seats an actor outside, by an actor of its kind, in a [distribution](ruleset.md#distributions) from stock whose facility the city has or a structure in it may house, a compulsory sale or a loan, or by any term of hire, portion of an office or ration for labour owed that is paid in them.
- A leg is limited only by the `capacity` of a work on it, of several the greatest. A leg shared by several routes gives each the whole of it. A unit with no route has not had it drawn, so nothing limits what it sends. The animals, carts and hands a unit can field are not in the document, so the balance does not hold a route to them.
- A gateway passes the `tonnes` of its widest season every day of the year, all of it the good with the most rations to a tonne of chargeable mass, whether or not it is open to that good. Every work in the city with a `gateway` effect adds its own. A kind of gateway without `capacity` has no limit.
- The document does not say what is grown inside the plane, so all the ground of the city blocks that no building stands on is taken to be cropped every year, yards and open ground included, with the course that yields most of any kind of land in the ruleset and no fallow. Parcels lie in city blocks, so the blocks hold all of theirs, and a block that is not divided into parcels counts too. A building is a structure of a building type with a `height` above 0, and one that overlaps another of its parcel is not taken away a second time. This food needs no carriage and passes no gateway, so it is added to what the city can be sent, whichever limit is the least. A block whose ring is not valid cannot be measured, and nothing limits what the city can have.

Two things that do not favour the city are left out, because they can feed it for a time but not year after year: the stocks held at the start, and the goods that households bring with them when they move to the city.

A run may be given unlimited imports, which take away the limits of the gateways and the outside markets ([M23](mechanisms.md#m23-gateway-and-outside-market)). That is an option of the run and not of the document or the ruleset, so validation cannot see it, and takes imports to be limited as the ruleset says. The message of each finding says that it does not apply to a run with unlimited imports.

A ruleset whose outside markets sell the staple without limit, as those of `imperial-rome` sell wheat, leaves only the gateways to limit a city.

A city with no rural unit or no gateway gives no finding, since a region that has not been drawn says nothing about what it could send. For the same reason a rural unit that gives no land, or gives a kind the ruleset does not declare, sets no limit on land or carriage, whatever its routes carry, though the gateways still limit the city.

The finding is for the least of the three limits, and for land rather than carriage where both fall short of what the city must be sent. Each has the numbers `rations_needed`, of which `rations_dwellings` and `rations_institutions` are the parts; `dwellings`; `rations_plane`, what the city's own blocks grow; and, where there is a limit, `rations_grown`, what the land of the rural units grows, `rations_carried`, that held to the routes, `rations_outside`, what outside markets sell, and `rations_gateways`.

- `food-short-of-land`: the land of the region and the outside markets give too little. The city needs more land in its region, or fewer dwellings. It names no features.
- `food-short-of-carriage`: the land grows enough, but the routes carry too little. The features are the rural units held back by their routes.
- `food-short-of-gateways`: the gateways pass too little, whatever the region grows. The features are the gateways.

### Water

The water a city's people need is the first need on each ladder that is of water: one that only flow goods fill, each measured in litres or cubic metres and served by a kind of outlet of the [water networks](ruleset.md#water-networks). Only the people of dwellings are counted, as [above](#people). If every good that fills the need is forbidden on some mark, there is no finding.

Neither the document nor the ruleset gives a well, a spring or a fountain a capacity. The number of wells per thousand residents in the priors is what is usual, not what a well can give. So a city with any feature of water drawn is taken to have enough, a river or a pond included, and so is one whose good for water can be held in a cistern, which rain fills. What remains is a city with no water drawn, whose people have only what its buildings give in their `flows`.

A recipe can also yield water, as that of a waterworks does, and the ruleset does not say how many batches an establishment works. So a city has enough if it has an establishment of the kind that works such a recipe, or a structure that may house one, or if the recipe is worked anywhere else, as at home.

A city with no water is reported, though one with no region is not. Water is never brought from outside the plane but by a channel that feeds water in it, while a city can be drawn whole without its region.

- `water-short`: the city provides less water than its people need. Its numbers are `rations_needed`, `rations_provided`, `ration`, the thousandths of a litre or cubic metre in a ration, and `dwellings`. It names no features.

### Balances that no check computes

- Revenue against the upkeep of works and the support of institutional households. No keeper has a most that its funds can take. Of the [revenues](ruleset.md#funds) of a fund:
    - levies on events, such as tolls, sales taxes and entry fines, rise with the number of events, and direct levies, such as poll and income taxes, licences and fines, with people, incomes and offences, none of which the document holds;
    - the total of an apportioned levy is not in the ruleset or the document;
    - dues and rents turn on prices, harvests or bargains, and on holdings that the scenario adds to the document's;
    - the takings of establishments, gifts, and the interest on loans have no limit;
    - remittances from the outside world may be the scenario's, and those from another actor are as unbounded as that actor's revenue.

    A fund may also borrow, sell holdings or draw on an overlord by its [deficit rule](ruleset.md#deficit-rules). On the other side, upkeep is stated in goods and days of labour, whose prices a run sets, and may be met by labour that is owed. Every keeper is therefore treated as unbounded.
- Labour owed against the labour works need. The labour owed depends on the holdings, statuses and wealth of ordinary households, which come with populating a run, and works can also hire.
- Irrigated area against its sources. The document gives sources and channels no capacity.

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
