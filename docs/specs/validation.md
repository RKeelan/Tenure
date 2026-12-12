# Validation

Static validation checks a city document and reports what it finds wrong as findings, the format in which the simulation will also report ([Design](../Design.md), "Findings and assessment"). It does not refuse the document: what loading refuses is specified with the layers ([the city document](document.md), [the physical layers](layers.md), [the upper layers](upper-layers.md)), and validation checks what loading lets through, and what an edit to the place can make that loading would refuse. This document specifies the finding format, the tiers of checks, the framework that runs the checks over a whole city or an edit, the checks of tier 1, geometry, and the command `tenure validate`. The code is in `crates/tenure-core/src/finding.rs`, `crates/tenure-core/src/validate.rs`, `crates/tenure-core/src/validate/` and `crates/tenure/src/commands/validate.rs`.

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

The checks come in four tiers. Tier 1, geometry, is specified here, and the other tiers check nothing yet.

- Tier 1, geometry, checks that every point lies within the coordinate limit, rings are valid, lines have at least two vertices and some length, breaklines repeat no vertex, and districts lie within the districts they name.
- Tier 2, topology, checks that every reference resolves to a feature in the place; that the document's ruleset keys resolve against the ruleset, with a person's status in the dimension given with it; that there is no cycle, of one feature or more, of districts within one another, water fed by one another, fortifications placed on one another, channels fed by one another or actors answering to one another; that the street graph is connected where it must be; that parcels tile their city blocks, structures stand on their parcels and frontages lie along their parcels' edges; that positions and spans lie within the lines they lie along and gates are placed on walls; that the floor areas of a structure's dwellings fit within it and a household has no more persons than its size; and that the rules of loading listed below that an edit can break still hold.
- Tier 3, plausibility, checks that the city falls within the ruleset's priors ([M63](mechanisms.md#m63-prior)) for a place of its kind, such as street widths by street rank, plot proportions and building types by location.
- Tier 4, balance, checks the city as a whole, under stated assumptions and with no simulation, for the food it needs against what its region can grow and carry in a year, its revenues against the cost of its walls and garrison, and its people against its wells, each figure a bound rather than a prediction ([Design](../Design.md), "Findings and assessment").

### What an edit can break

An edit changes the rows of the place, not the records of the document, so it cannot make a record that does not match its layer's schema, a shape given by none or more than one of its forms, or a reference to a feature of the wrong layer. It can make every other document that loading refuses. Validation reports each as a finding, in these tiers:

- A reference to a feature no longer in the place: topology. The finding's features are the feature that makes the reference, and its message names the field.
- An identifier given to features of two layers: topology. Validation keeps both features as subjects, each known by its layer and identifier.
- A feature that names itself, in the `within` of a district, the `fed_by` of water or of a channel, the `on` of a fortification or the `overlord` of an actor: topology, as a cycle of one feature, by the check of cycles.
- A point more than 2<sup>24</sup> dm from the origin on either axis: geometry, as `coordinate-beyond-limit`.
- A household with a `size` of 0, with a `keeper` and no `kind`, or with a `kind` and a `class` or a `family_of`: topology.
- A rural unit that gives a kind of land twice, an actor that gives a place of its jurisdiction twice, a person who gives a dimension of status twice, and a household with two heads: topology.
- A route with no legs: topology.
- An entry of the gazetteer with an empty name or naming no feature, and a feature named twice, by one entry or by two: topology.
- A generated feature from a generation its city block has not reached, a generated feature of a layer inside city blocks whose scope is not a city block in the place, and a generated parcel, structure or dwelling that lies in a city block other than its scope: topology.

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

- `coordinate-beyond-limit`: a point of the subject lies more than 2<sup>24</sup> dm from the origin on an axis. It is reported for the first such point the feature itself holds, in the order of its vertices. Numbers: `x` and `y`, the point; `limit`, 16,777,216.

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
