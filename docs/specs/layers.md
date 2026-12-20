# The physical layers

The physical layers are the bottom of the city document: districts, terrain, water, fortifications, streets, the cadastre of city blocks and parcels, and structures ([Design](../Design.md), "The city document"). This document specifies each layer's record: its fields, the layers its references name, and where its features are stored. The envelope, identifiers, files and canonical lines are the frame's, specified in [the city document](document.md). The code is in `crates/tenure-core/src/layers/`.

## Layers

The physical layers, from the bottom, with their names:

- `districts`
- `terraces`, `spot-heights` and `breaklines`, the authored terrain
- `water`
- `fortifications`
- `street-nodes` and `street-segments`, the street graph
- `city-blocks` and `parcels`, the cadastre
- `structures`

A feature refers only to its own layer and the layers listed before it. Parcels and structures lie inside city blocks, so their generated features are stored in the file of the city block that generated them. Every other physical layer's features lie on the plane, and its generated features are stored in `generated/<layer>.jsonl`.

## Conventions

- Coordinates are whole decimetres on the city's plane, with x east and y north. A point is written as the array `[x, y]`.
- A line is an array of two or more points, its vertices in order. Its direction, from its first vertex to its last, is the direction in which positions along it are measured and its sides are named.
- A ring is an array of points, the vertices of a simple polygon, closed implicitly from the last vertex to the first, which is not repeated. Rings have no holes: a courtyard is a feature of its own. The geometry module's ring check says what makes a ring valid.
- Heights, of the ground and of structures, are whole centimetres. Widths are whole decimetres.
- A reference to a feature is its identifier, and resolves through the layer its field names.
- A ruleset key names something the ruleset declares, such as a kind of water, a street rank or a building type. It is written as an identifier is, but it names a declaration of the ruleset rather than a feature and need not be unique in the document. The document stores ruleset keys unresolved; checking them against a ruleset belongs to the ruleset.
- A field marked optional is omitted when absent, and a list marked "default empty" is omitted when empty. A city block's `generation` is omitted when it is 0. Reading accepts the omitted forms and the explicit ones, such as `"via":[]`, and saving writes the omitted form.
- The record's fields are written in the order listed for each layer: references and plain values first, geometry last, so that the start of a line says what the feature is.

### Shapes

Water and fortifications have a shape, which is one of:

- a point: `at`, a point;
- a line with a width: `line`, a line along the centre, and `width`, in decimetres;
- an area: `ring`, a ring.

Exactly one of `at`, `line` with `width`, and `ring` is given, written in that order among the record's fields.

### Positions and spans

A position is a point along a linear feature, written as an object:

- `along`: the feature it lies along. The field that holds the position says which layer the feature is in.
- `side`: `left` or `right` of the feature, looking along it in its direction, or `centre`, on the feature itself, as a gate stands across a street.
- `offset`: the distance along the feature from its start, in decimetres, a whole number from 0.

A span is a stretch of one side of a linear feature, written as an object with `along` and `side` as for a position, and `from` and `to`, the distances along the feature where it starts and ends.

A street segment's line runs from its `from` node through its `via` vertices to its `to` node, and a fortification's from its first vertex. Positions and spans are measured along those lines.

## districts

A district is an area a city is divided into, such as a ward, a parish or a quarter.

- `within`: optional, a district, the one this district lies within, as a ward lies within a quarter.
- `ring`: the district's edge.

## terraces, spot-heights and breaklines

The authored terrain, specified in [Terrain](terrain.md). Each kind of terrain feature is a layer of its own.

A terrace:

- `height`: the platform's height, in centimetres.
- `ring`: the platform's edge, in either winding.

A spot height:

- `height`: the height of the ground, in centimetres.
- `at`: the point.

A breakline:

- `vertices`: the vertices in order, each written as the array `[x, y, height]`, with the height in centimetres.

Baking takes each kind of feature in identifier order, so that the bake's index of a feature is its position in its layer. Errors from the bake name the features by their identifiers.

## water

A feature of water is a river, canal, channel, harbour, pond, well, spring or any other body or source of water.

- `kind`: a ruleset key, a [kind of water](ruleset.md#water-networks).
- `works`: default empty, the [kinds of work](ruleset.md#kinds-of-work) that stand on the water feature. Each is a ruleset key of the `water` form, given at most once.
- `fed_by`: default empty, water, the features that feed this one, so that the channels of a water network can be followed from their sources.
- the shape: a point, such as a well; a line with a width, such as a river or a channel; or an area, such as a pond or a harbour.

## fortifications

A fortification is a wall, ditch, tower, bastion, gate or other work of defence.

- `kind`: a ruleset key, a [kind of work](ruleset.md#kinds-of-work) of the `fortification` form.
- `on`: optional, a position along a fortification of this layer, for a feature placed in another, as a gate stands in a wall.
- the shape, which a fortification has when it has no `on`: a point or an area for a tower or bastion, a line with a width for a wall or ditch.

Exactly one of `on` and the shape is given.

## street-nodes and street-segments

The street graph is shared nodes and the segments between them. A node is a point where segments meet or end.

A street node:

- `gate`: optional, a fortification, the gate the street passes through at this node.
- `at`: the point.

A street segment:

- `from`: a street node, where the segment starts.
- `to`: a street node, where it ends.
- `kind`: a ruleset key, the kind of segment, such as a road, a footpath or a canal. Segments carry the same kinds as the region's route legs, declared among the kinds of leg of the ruleset's `markets.json` ([ruleset](ruleset.md#kinds-of-leg)), so that a canal through a town is a segment for boats.
- `works`: default empty, the [kinds of work](ruleset.md#kinds-of-work) that stand on the segment. Each is a ruleset key of the `segment` form, given at most once.
- `rank`: optional, a ruleset key, the street's rank, declared among the street ranks of the ruleset's `settlements.json` ([ruleset](ruleset.md#street-ranks)), which the ruleset's priors and building rules read.
- `width`: the width, in decimetres.
- `via`: default empty, the vertices of the segment's line between its nodes, in order from `from`.

## city-blocks and parcels

A city block is the land enclosed by streets, divided into parcels. It is the scope of the generator, so it stores its generation counter, and the generated features inside it, of every layer inside city blocks, are stored in its file, `generated/blocks/<city block>.jsonl`.

A city block:

- `generation`: the number of its latest generation, 0 until it is first generated, and omitted when 0.
- `ring`: its edge.

A parcel lies inside city blocks:

- `city_block`: a city block, the one it lies in.
- `frontage`: default empty, spans of street segments, the stretches of street the parcel faces. The frontage is stored rather than derived from geometry, since a street's edge lies half its width from its centreline and is not, in general, at whole decimetres.
- `ring`: its edge.
- `points`: default empty, works placed at points on the parcel, such as cesspits. Each gives a `kind`, a ruleset key for a [kind of work](ruleset.md#kinds-of-work) of the `point` form, and `at`, a point within or on the parcel's ring.

Distinct entries may have identical kinds and positions. See [work identity](presentation.md#works-and-revisions) for tracking their condition through edits.

## structures

A structure is a building or another work that stands on a parcel, such as open ground. The client generates its mesh from its kind, materials, footprint and height, and trips to it begin and end at its entrances. A courtyard is a structure of its own. Structures lie inside city blocks.

- `parcel`: a parcel, the one it stands on.
- `kind`: a ruleset key, a [kind of work](ruleset.md#kinds-of-work) that stands on a parcel: a building type or open ground.
- `roof`: optional, a ruleset key, the material of its roof, one its building type allows; its building type's default if absent. Open ground has none.
- `wall`: optional, a ruleset key, the material of its walls, as for `roof`.
- `height`: for a building, the design height in centimetres from its [floor datum](presentation.md#elevation-and-capacity) to the highest roof surface, excluding fittings. Open ground has no building to extrude.
- `entrances`: default empty, positions along street segments where trips begin and end. A door can stand back from the street and several buildings can share a plot gate.
- `footprint`: a ring, its outline on the ground.

## Loading

The physical layers are loaded from the bottom, each layer's features in identifier order, and each feature's record becomes a row of its layer's table with every reference resolved to a handle. Loading reports the first of these it finds, naming the feature and its line:

- a record that does not match its layer's schema: a missing or unknown field, or a value of the wrong type, such as a number that is not an integer or is out of range;
- a reference that does not resolve to a feature of the layer its field names;
- a feature that names itself in `within`, `fed_by` or `on`;
- a water feature or street segment that gives a kind twice in `works`;
- a point more than 2<sup>24</sup> dm from the origin on either axis, the geometry module's coordinate limit, including the `at` of a parcel's point work;
- a shape given by none or more than one of its forms, or a fortification with both `on` and a shape.

The city blocks are read before the other layers, so that the generated features of every layer can be checked against them:

- A city block's generated file for a city block the document does not have is an error naming the file.
- A generated feature, of any layer, whose identifier's scope is a city block and whose generation is later than that city block's counter is an error, since a later generation of the city block could make its identifier again. A generated feature of a layer on the plane may have a scope that is not a city block.
- A generated parcel whose `city_block` is not its identifier's scope is an error: a city block's generation makes parcels only inside it. So is a generated structure on a parcel that lies in a city block other than its scope.

An edit to the place can make most of what loading refuses, and static validation reports what it makes ([validation](validation.md#what-an-edit-can-break)).

Loading checks nothing else of the geometry or the graph. These are static validation, which reports findings rather than refusing the document, and [validation](validation.md#tiers) assigns each to a tier:

- whether rings are valid and lines have at least two vertices;
- whether positions and spans lie within the features they lie along, and a gate is placed on a wall;
- whether the parcels of a city block tile it, structures and point works lie within their parcels, and frontages lie along their parcels' edges;
- whether districts lie within the districts they name, geometrically;
- cycles of references within a layer longer than one feature: districts within one another, water fed by one another, and fortifications placed on one another.

## Saving

Saving writes each row back as a feature, with each reference as the identifier of the feature it resolves to. A document in the canonical form saves back to the same bytes.

Saving checks what loading checks of generated features, so that a document it writes loads again: a generated feature whose scope is a city block that has not reached its generation, a generated feature of a layer inside city blocks whose scope is not a city block, and a generated parcel or structure in a city block other than its scope are errors naming the feature. So is a reference to a feature no longer in the place, naming the feature that makes it.

## Reordering

Edits to the place free slots and reuse them, so after edits a table's rows are no longer in identifier order. Reordering the physical layers puts every table in identifier order, in slots from 0, as loading leaves them, and rewrites every reference through the reorders, including the references inside lists, positions and spans. A reference to a feature no longer in the place is an error.
