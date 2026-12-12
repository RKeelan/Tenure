# Validation

Static validation checks a city document and reports what it finds wrong as findings, the format in which the simulation will also report ([Design](../Design.md), "Findings and assessment"). It does not refuse the document: what loading refuses is specified with the layers ([the city document](document.md), [the physical layers](layers.md), [the upper layers](upper-layers.md)), and validation checks what loading lets through. This document specifies the finding format, the framework that runs the checks over a whole city or an edit, the checks of tier 1, geometry, and the command `tenure validate`. The code is in `crates/tenure-core/src/finding.rs`, `crates/tenure-core/src/validate.rs`, `crates/tenure-core/src/validate/` and `crates/tenure/src/commands/validate.rs`.

The checks come in four tiers: geometry, topology, plausibility against the ruleset's priors, and balance. Tier 1, geometry, is specified here. The other tiers check nothing yet.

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

## The framework

### Subjects

Every feature of the physical layers is a subject, and every check is made of one subject. A finding belongs to the subject whose check made it, and the subject is the first of its features. A check reads only:

- the subject itself;
- the features the subject names whose geometry the check needs: a district reads the district it is `within`, and a street segment reads its `from` and `to` nodes, whose points begin and end its line;
- the features whose bounding boxes meet the subject's.

A feature's bounding box is the box of its points, with a line of a width grown by half its width, rounded up, on every side. A fortification placed `on` another has no box.

### Order

A city's findings are listed subject by subject, layer by layer from the bottom in the order of [the physical layers](layers.md#layers), and in identifier order within each layer. A subject's findings are listed in the order of its checks. So the same document always gives the same findings in the same order.

### Incremental validation

Validation keeps each subject's findings, a spatial index of the subjects' bounding boxes, and for each feature the subjects that name it. After an edit, it is given the identifiers of the features the edit added, changed or removed, and checks again only the subjects whose findings could have changed:

- each changed feature;
- each subject that names a changed feature;
- each subject whose box meets a changed feature's box as it was before the edit or as it is after it, as the spatial index finds them.

The findings of these subjects are replaced, and those of a removed feature are dropped. Since this is everything a check of any subject reads, the findings after an edit are those a validation of the whole edited city gives, and an edit is checked in time that depends on its neighbourhood rather than on the size of the city.

## Tier 1: geometry

Coordinates are whole decimetres, and the checks are exact: they use the integer predicates of the geometry module, `crates/tenure-core/src/geom`. Every finding of tier 1 is an error.

### The coordinate limit

The predicates require every coordinate to lie within 2<sup>24</sup> dm of the origin on each axis. Loading refuses a point beyond that, so a loaded document has none, but an edit to the place can make one. The limit is checked first, and a subject with a point beyond it is not checked further. Nor is a check made that would read a point beyond it: a street segment whose node is beyond the limit is not checked, since the node reports it, and a district within one beyond the limit is not checked against it.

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
tenure validate <city>
```

The city directory is read and its layers loaded as [the city document](document.md) specifies, and its physical layers are validated. Like `tenure query`, it only reads the city: it takes no lock, and it refuses the city while a save is unfinished ([Queries](queries.md#the-command)). It validates the city and prints the findings, in the order above, with how many of them are errors and how many warnings:

```
{"errors":1,"warnings":0,"findings":[{"severity":"error","code":"ring-clockwise","features":["house-17"],"numbers":{},"message":"…"}]}
```

With `--format text` it prints each finding on a line of its own, then a line of the counts, as `1 error, 0 warnings`.

The exit status says whether the city has errors:

- 0: the city has no finding that is an error. It may have warnings.
- 3: the city has at least one finding that is an error. The findings are printed on standard output as above, and nothing on standard error.
- 1: the command failed, as every command fails, with a JSON error of kind `invalid-city` on standard error: the city directory cannot be read, a save of it is unfinished, or its layers do not load.
- 2: the command line is wrong.
