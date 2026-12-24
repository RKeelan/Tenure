# Queries

The queries answer questions about a city. Three read its physical layers: what is at a point, where a point lies along a street, and the distance and walking time between two places ([Design](../Design.md), "Modes"). The other two, the band of wealth that each building of the document has and what a person is to the head of their household, read its upper layers and its ruleset too, and have no command. They read a city directory and need neither the server nor the simulation. Every answer is computed in integers, and every choice between equals is made by identifier, so the same document always gives the same answer on every platform. A choice between bands follows the ruleset's order instead. This document specifies the queries, the measuring rule for distances along lines, the search for the shortest walk, and the command `tenure query`. The code is in `crates/tenure-core/src/query.rs`, `crates/tenure-core/src/query/bands.rs`, `crates/tenure-core/src/query/relation.rs` and `crates/tenure/src/commands/query.rs`.

## Measuring along a line

A line's vertices are whole decimetres, but the straight pieces between them are in general not a whole number of decimetres long, and positions along a line are. So lines are measured piece by piece:

- A piece, from one vertex to the next, measures its length rounded to the nearest decimetre. For a piece whose squared length is `n` square decimetres, with `r` the integer square root of `n`, that is `r + 1` if `n − r² > r` and `r` otherwise; the length is never exactly a half.
- A line measures the sum of its pieces. A vertex that repeats the one before it, which loading allows, makes no piece. A line whose vertices are all one point is one piece of length 0.
- Offsets along a line count these measured lengths from its start. A point of a piece from `a` to `b`, measuring `m`, at the fraction `t` of the way from `a`, is at the offset of `a` plus `t × m`.

A street segment's line runs from its `from` node through its `via` vertices to its `to` node ([The physical layers](layers.md)), so a segment's length is a whole number of decimetres, and the positions along it are the whole numbers from 0 to that length. Each piece's rounding is at most 5 cm.

The distance between a point and a line, which is not in general a whole number of decimetres either, is rounded to the nearest decimetre with halves up. For the exact squared distance `d²`, a fraction, it is `s / 2` rounded up, where `s` is the integer square root of the floor of `4d²`.

## The nearest point of a line

Several queries find the nearest point of a line to a point `p`:

- For each piece, from `a` to `b`, the nearest point of the closed piece is the foot of the perpendicular from `p` if it lies within the piece, and otherwise the nearer end. The exact squared distance decides which piece is nearest, and among pieces equally near, the first is taken.
- The nearest point's offset is the offset of `a` plus the measured length `m` of the piece times the fraction of the way along it, rounded to the nearest decimetre with halves up. With `L = |b − a|²` and `q = (p − a) · (b − a)` clamped to between 0 and `L`, that is `floor((2·q·m + L) / (2·L))`. The one piece of a line whose vertices are all one point gives the offset 0.
- The side is `left` if `p` is to the left of the directed piece from `a` to `b`, `right` if to the right, and `centre` if `p` is on the line through the piece, which includes `p` lying on the street's centreline. Where the nearest point is a vertex between two pieces, the side is the outside of the turn there: `right` if the line turns left at the vertex, and `left` if it turns right. The two pieces can disagree about such a point when the turn is sharper than a right angle. If the line goes straight on through the vertex, the side is that of the first piece, and if it turns straight back, or `p` is the vertex, it is `centre`.

## What is at a point

`at` takes a point and lists every feature of the physical layers there, by the extent of each:

- An area, given by a ring (a district, terrace, pond, tower, city block, parcel or structure's footprint), is there when the point is inside the ring, as the geometry module's `locate` decides, or on its edge.
- A line with a width (a river, wall or street segment) covers every point within half its width of its centreline, the edge included. A street segment's centreline is its line through its nodes and vertices. The comparison is exact: the squared distance `d²` against `(width / 2)²`, as `4d²` against `width²`.
- A point (a well, spot height, tower given as a point, or street node) is there when it is the point.
- A line without a width (a breakline) is there when the point lies on it.
- A fortification placed `on` another, such as a gate in a wall, has no extent of its own and is not listed; the wall it stands in is.

Each feature found has a `where`:

- `inside`: strictly inside an area, or strictly within half a line's width of its centreline;
- `edge`: on an area's edge, or exactly half a line's width from its centreline;
- `on`: at a point, or on a line without a width.

So a point on the line between two parcels is at both, and is on the edge of each. The features are listed layer by layer from the bottom, in the order of [the physical layers](layers.md), and in identifier order within each layer. A point where nothing is gives an empty list, which is not an error. The lookup builds a spatial index of the features' bounding boxes, a line's grown by half its width rounded up, and tests only the features whose boxes hold the point.

## Where a point lies along a street

`along` takes a point and, optionally, a street segment. It finds the nearest point of that segment's centreline, or, if no segment is given, of the nearest segment, where the nearest is decided by exact squared distance and, among segments equally near, the first in identifier order is taken. So a point at a node where several segments meet lies along the first of them by identifier. It gives:

- `along`: the segment;
- `side`: the side of the segment the point lies on;
- `offset`: the offset of the nearest point, from 0 to the segment's length;
- `length`: the segment's measured length;
- `distance`: the distance from the point to the nearest point, rounded.

`along`, `side` and `offset` together are a position along the segment, written as an entrance or a gate is. A point beyond the end of a segment, in line with its last piece, lies at that end on the `centre`.

## Distance and walking time

`distance` finds the shortest walk along the street graph between two places, its length and the time to walk it.

### Places

A place is written in one of three forms:

- `x,y`, a point in decimetres, such as `1100,700` or `-40,25`;
- `<segment>@<offset>`, a position along a street segment, such as `high-street-1@250`;
- an identifier: of a structure, whose place is its entrances; of a parcel, whose place is its frontage; or of a street node.

A place joins the street graph at its stops:

- A point's stop is the nearest point of the nearest walked segment, found as `along` finds it, and the walk between the point and its stop is the straight-line distance between them, rounded. That leg crosses whatever lies between, as a walker steps out of a building to the street.
- A position's stop is the position. Its offset must be at most the segment's length.
- A structure's stops are its entrances, and a parcel's are the spans of its frontage: a walk to a parcel ends wherever along its frontage is nearest. Entrances and spans on segments that are not walked are left out, and a structure or parcel with none left is an error.
- A street node's stop is the node.

The side of a position does not matter to a walk: crossing a street costs nothing.

### The graph

The street graph's nodes are the street nodes, and each walked segment joins its two nodes in both directions with a weight of its measured length. Which segments are walked is set by kind: every segment, or only those whose kind is among the kinds given. The ruleset will say which kinds of segment a walker uses, and the speed of walking; until rulesets are loaded, both are parameters of the query.

### The search

The search is Dijkstra's, exact in integers, from every stop of the start at once:

- A stop at a node starts the search at that node at the stop's distance from the place. A stop along a segment, from offset `a` to `b`, starts it at the segment's `from` node at its distance plus `a`, and at its `to` node at its distance plus the length less `b`. Where several stops reach a node equally, the first stop is kept, in the order of the structure's entrances, of the parcel's frontage, or of the single stop of any other place.
- Nodes are settled in order of distance and, among equals, of identifier. When a node is settled, each walked segment that meets it, in identifier order, offers its other node the node's distance plus the segment's length, and the offer is taken only if it is strictly shorter than the best so far. So among routes of equal length the search keeps the one through the node settled first.
- Each stop of the end is then reached in the best of these ways, compared by total length, of which the first is kept among equals: for a stop at a node, at the node; for a stop along a segment, directly along that segment from each stop of the start on the same segment, in order, without passing a node, and then from its `from` node to offset `a` and from its `to` node to offset `b`. The stops of the end are taken in order, and the first of the shortest is kept.

The walk's length is the distance from the start's place to its stop, along the streets, and from the end's stop to its place. If no stop of the end is reached, the places are unreachable from each other.

### Walking time

The walking time is the length divided by the speed, in whole seconds rounded to the nearest with halves up: for a length of `d` decimetres at `v` metres an hour, `floor((720·d + v) / (2·v))`. The speed defaults to 5,000 m an hour, the usual pace of an adult on level ground. It will come from the ruleset.

### The route

The answer lists the walk's steps, each with the distance walked from the start to reach it:

- the start's point, if the start is a point;
- the position at which the walk joins its first segment, or the node it starts at;
- each node it passes, with the segment walked to reach it;
- the position at which it leaves its last segment, if it ends along one;
- the end's point, if the end is a point.

## Bands of wealth

`starting_bands` gives the [band of wealth](ruleset.md#bands-of-wealth) that each building of the document has. A building is taken to have been built for those who hold or live in it. It leaves out a building that has none.

A band comes from who occupies or holds something, by its [holdings](upper-layers.md#holdings). A holding at the bottom of a chain counts, being one that no other holding of the same object is held of. Of several, an authored household comes before an open holder and that before an actor, and then the first in identifier order is taken. A holder's band is:

- for an open holding, the band of its `class`;
- for an authored household, the band of its class, or of its keeper if it is institutional;
- for an actor, the band of its kind.

A building with dwellings has the band with the most dwelling floor area, the poorer on a tie. Each dwelling has the band of the household that lives in it, worked out as for the [shares of the classes](validation.md#shares-of-the-city): the holder of the dwelling, or of the parcel if the dwelling has no holding, counted once, in the first of the dwellings it holds. A dwelling whose household is not given has no band and its floor area does not count, as where a landlord or an actor holds it. If no dwelling has a band, the building has none.

A building with no dwellings has the band of the holder of its parcel, landlords included. But if the ruleset gives its type [dwelling shares](ruleset.md#dwelling-shares), it is a home, and has the band of the household that holds the parcel to live there, worked out as for a dwelling with no holding. These buildings are taken after every dwelling, in identifier order, so a household that lives in a dwelling does not live in one of them too. With no such household the building has no band. A palace held by an actor therefore has none, since the document does not tell an actor's residence from a house that the actor lets. One held by an institutional household has the band of the household's keeper.

## Relation to the head

`relation_to_head` gives what a person is to the head of their household: the person's [`relation`](upper-layers.md#persons), or where that is absent, the relation it then stands for. The head has none.

## The command

`tenure query` has a subcommand for each query of the physical layers, each taking the city directory first:

```
tenure query at <city> <x,y>
tenure query along <city> <x,y> [--street <segment>]
tenure query distance <city> <from> <to> [--speed <metres an hour>] [--kind <kind>]...
```

The city directory is read and its physical layers loaded as [the city document](document.md) specifies. A query only reads the city, so it does not open the directory as [the city directory](directory.md) describes: it takes no lock, so it can answer while a server holds the city, and writes nothing. Instead it refuses the city while a save is unfinished, which is while `.tenure/journal` exists, since from the moment a save's journal is committed until it is removed the layer files are a mix of old and new. The journal is checked before and after the files are read. A save that commits and finishes entirely while the files are being read is not detected, so a city saved by a server at that moment can still be read as a mix of old and new files; only the lock would prevent that. `tenure draw` reads a city in the same way. `--kind` may be repeated; without it every kind of segment is walked. `--speed` is a whole number of metres an hour from 1.

As every command does, each prints one line of JSON on standard output, or text for people with `--format text`. Points are written `[x, y]`:

```
{"point":[1040,700],"features":[{"layer":"districts","id":"town","where":"inside"},{"layer":"parcels","id":"guildhall","where":"edge"}]}
{"point":[1100,700],"along":"high-street-1","side":"right","offset":200,"length":600,"distance":100}
{"from":"guildhall-hall","to":"west-1-g1-1","distance":808,"time":58,"speed":5000,"steps":[{"along":"high-street-1","offset":250,"distance":0},{"node":"market-cross","by":"high-street-1","distance":350},{"along":"back-lane","offset":150,"distance":808}]}
```

Each step of a route is `{"point":[x,y]}`, `{"along":<segment>,"offset":<offset>}` or `{"node":<node>,"by":<segment>}`, with `by` left out for the node a walk starts at, and with its `distance`. The order of keys within an object is not significant.

## Errors

A malformed point or place, a missing argument, or a speed of 0 is a usage error, reported by the command-line parser with status 2. Otherwise a query that cannot be answered prints a JSON error on standard error and exits with status 1, with one of these kinds:

- `invalid-city`: the city directory cannot be read, a save of it is unfinished, or its physical layers do not load;
- `unknown-feature`: no feature of the physical layers has the identifier given;
- `invalid-argument`: a point beyond the coordinate limit; a feature of the wrong layer, such as a district given as a place or a parcel given as a street; a position beyond the end of its segment, or an entrance or frontage that is; a position on a segment whose kind is not walked; or a structure or parcel with no entrances or frontage on a walked segment;
- `no-street`: there is no walked segment for a point to join, or no segment at all for `along`;
- `unreachable`: no way along the walked streets joins the two places.
