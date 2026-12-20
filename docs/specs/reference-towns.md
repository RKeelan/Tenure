# Reference towns

A reference town is a city document laid out by a program from a short description, so that a town of hundreds or thousands of parcels can be stated in a page and regenerated exactly, rather than written by hand as JSON Lines. Reference towns are fixtures for the tests of every crate and for calibration. This document specifies the description and the rules by which the builder lays it out. The code is in `crates/tenure-gen/src/reference_town.rs` and `crates/tenure-gen/src/reference_town/`, behind `tenure-gen`'s `test-support` feature, so that other crates' tests can depend on it without the game doing so.

## The description

A description is a Rust value, a `Town`, built in the test or fixture that uses it. It is Rust rather than a data file because a town is mostly repetition, such as forty house lots along a street, and Rust's loops, functions and `vec![lot; n]` state that in a line where a data file would need a repetition syntax of its own. The compiler also checks the description's shape, and the builder is used only by tests and fixtures, which are Rust already.

A town gives:

- `mark`: canon or placeholder, the mark of every feature the description does not mark otherwise. It is placeholder unless given.
- `district`: optional, the identifier of a district covering the grid.
- `north_south`: the streets running from south to north, in order from west to east, at least two.
- `east_west`: the streets running from west to east, in order from south to north, at least two.
- `blocks`: the city blocks, each in a cell of the grid.
- `actors`, `households` and `persons`: the authored actors, households and persons, each given whole as its record in the document, with its identifier, and optionally a mark, a name and an external reference.

A street gives its identifier, where its centreline is, in decimetres (the x of a street running north, the y of a street running east), its width in decimetres, its kind, a kind of leg of the ruleset, and optionally its rank, its name and its mark.

A block gives its identifier, its cell as a column and a row, its layout, and optionally its mark and an external reference. Columns count from 0 between the two westernmost streets running north, and rows from 0 between the two southernmost streets running east. A cell has at most one block, and a cell with none is left as open ground.

A layout is one of:

- a row: the side of the block the lots face, north, south, east or west, and the lots, each the full depth of the block;
- back to back: the side the front row faces, the depth of the front row in decimetres, its lots, and the lots of the back row, which faces the opposite side and takes the rest of the block's depth.

The lots of a row are listed from west to east along a north or south face, and from south to north along an east or west face.

A lot gives, all optionally: its parcel's identifier, its width along the street in decimetres, its mark, its name, an external reference, the tenancy of its parcel, a building, and the establishments on its open ground.

A building gives its building type, its [design height](presentation.md#elevation-and-capacity) in centimetres from the floor datum to the highest roof surface excluding fittings, and optionally its depth back from the street in decimetres, its mark, its name, an external reference, its dwellings and the establishments in it.

A dwelling gives its share, a dwelling share of the ruleset, its floor area, and optionally its mark and its tenancy. A floor area is either a number of square metres or one storey of the building: the area of its footprint in square metres, rounded down.

A tenancy gives a tenure and a holder, which is an actor or authored household by identifier, or an open holder with a kind of owner and optionally a class, and optionally its mark. An establishment gives its kind and an operator, which is an actor or authored household by identifier, or an open operator with a tenure and a kind of owner, and optionally its mark.

Ruleset keys are stored unresolved, as everywhere in the document ([the physical layers](layers.md#conventions)). The builder checks that they are written as identifiers are, and the topology tier of validation checks them against a ruleset.

## Marks

Every feature the builder writes is authored, in `authored/<layer>.jsonl`, with the status `canon` or `placeholder` ([the city document](document.md#features)). A reference town has no generated features: it describes what a builder states of a town, and filling the rest is the generator's.

A part of the description that is not given a mark takes the mark of the part that contains it: a street, a block and an authored feature take the town's; a lot takes its block's; a building, the tenancy of a lot and the establishments on its open ground take the lot's; a dwelling and the establishments in a building take the building's; and the tenancy of a dwelling takes the dwelling's. A street node is canon if both its streets are, and a placeholder otherwise. An entry of the gazetteer takes the mark of what it names, and the district the town's.

## Layout

Coordinates are whole decimetres on the plane, as everywhere in the document, and every ring the builder makes is an axis-aligned rectangle, written counter-clockwise from its south-west corner. Every corner of every ring is therefore at whole decimetres, so the parcels of a block tile it exactly and each structure lies within its parcel, as [validation](validation.md#parcels-structures-and-frontages) requires with no tolerance.

### Streets

Every street runs the full length of the grid. A street node stands at each crossing of a street running north with a street running east, and each street is divided into a segment between each pair of neighbouring nodes. Streets running north run from south to north and streets running east from west to east, which sets the direction in which positions along them are measured and their sides are named. Each segment has its street's kind, rank and width, and no `via` vertices.

Neighbouring streets must lie far enough apart that half of each one's width, rounded up, leaves room for a block between them.

### Blocks

A block's ring is its cell less half the width of each street around it, rounded up: its west edge lies half the western street's width east of that street's centreline, and so on. A block's frontages therefore lie within half the street's width, rounded up to the decimetre, of the street's centreline, well within the half width and 1 m that validation allows.

### Lots

A row of lots runs the length of its block's face. A lot with a width takes it, and the length the lots with widths leave is shared equally among the lots without one, the first of them each taking one decimetre more when it does not divide exactly. The lots must fill the row: when every lot has a width, the widths sum to the row's length, and otherwise they leave at least a decimetre for each lot without one.

A row's depth is the block's depth back from its face, or for a back-to-back layout, the front row's depth and what remains of the block's. The front row's depth is at least 1 dm and less than the block's.

Each lot is a parcel, a rectangle the lot's width along the street and the row's depth back from it. Its frontage is one span along the segment of the street its row faces, from the lot's start to its end, measured from the segment's start, on the side of the street the block lies on: the left of the street to its south or east, and the right of the street to its north or west.

### Buildings

A building is a structure the full width of its lot, standing at the street and reaching back its depth, or the depth of the lot if it gives none. Its depth is at least 1 dm and no more than the lot's, and its height is more than 0. Neighbouring buildings share their party walls. It has one entrance, on its lot's frontage, at the middle of the lot's width along the street, rounded down.

The floor areas of a building's dwellings sum to no more than it holds: the area of its footprint in square metres, rounded down, on each of its storeys, one for each 200 cm of its height and at least one, as validation counts them without a ruleset ([validation](validation.md#dwellings)).

### Holdings and establishments

The tenancy of a lot is a holding of its parcel. The tenancy of a dwelling is a holding of the dwelling, held of its lot's holding if the lot has one, so that a lot let to a head tenant who sublets its floors is a chain. An establishment on a lot's open ground is on its parcel, and one in a building is in its structure.

## Identifiers

The description gives the identifiers of the streets, blocks, district and authored features, and may give a lot's. The builder makes the rest from them:

- the street node where the street running north `n` crosses the street running east `e`: `<n>-x-<e>`;
- the segments of a street `s`: `<s>-1`, `<s>-2` and so on, in the street's direction;
- the parcel of a lot of block `b` without an identifier of its own: `<b>-1`, `<b>-2` and so on, through the front row and then the back row, counting every lot of the block whether it has its own identifier or not;
- the holding of a parcel `p`: `<p>-holding`;
- the structure of a building on a parcel `p`: `<p>-building`;
- the dwellings of a structure `s`: `<s>-dwelling-1`, `<s>-dwelling-2` and so on, in the order given, and the holding of a dwelling `d`: `<d>-holding`;
- the establishments of a lot whose parcel is `p`: `<p>-establishment-1`, `<p>-establishment-2` and so on, those on its open ground first and then those in its building;
- the entry of the gazetteer that names a street: the street's identifier, naming all its segments; and the entry that names a lot, a building or an authored feature `f`: `<f>-name`.

Every identifier must follow the rules of the document's identifiers and must not have the generated form ([the city document](document.md#generated-identifiers)), since a later generation could make it, and no identifier may be used twice.

## Building and writing

Building a town lays it out and gives the contents of every layer file of its document, by path, in the canonical form. It uses nothing but the description: no clock, no random draw, and no order of a hash table, so the same description always gives the same bytes. A description that cannot be laid out is refused with what is wrong with it.

A town can also be loaded into the layers of a place, as tests that need the place rather than the files do, and written as a city directory. Writing saves through [the city directory](directory.md), creating the directory if it is missing: files whose contents are unchanged are left alone, and layer files of the directory the town does not have are removed, so writing a changed description over a town leaves exactly the new town.

## Drawing fixtures

Exercise the [drawing contract](presentation.md) with the loaded place and additional city fixtures for geometry beyond rectangular lots. Use valid anticlockwise structure rings. Test reversed winding only in the isolated generator.

- Put a five-sided house on a setback at a bend, partly hidden by a second house. Check the first piece at the bend, the split shared interval, one unpaved street and one paved. Reverse chunk arrival order. Give a `centre` span hits on both sides. A left entrance must ignore a nearer right wall.
- Compare a two-storey lane limit with an actual three-storey breach. Populate the house and verify identical wall openings and model choice. Check a new design that exceeds its usable capacity.
- Straddle a chunk boundary with a sloping plot, two ranges at different datums and one shared gate. Ruin one range. Check the other range's roof elevation at both detail levels and in the distant mesh, and restoration of courtyard paving. Reorder reusable models, then change the pinned revision. Verify the first preserves the selection and the second restores independent drawing. Check the [shared gate example](presentation.md#shared-gate-example) without assets, including the 51 m² allocation.
- Try a dedicated bridge segment over water and a crossing with an incompatible second anchor. Fail a gate while leaving its route open. Reorder two identical point works with different conditions. Deliver two chunks containing the same paved bridge and both points. Expect one bridge, one paving surface and two separate point works after either chunk unloads.
- Reload a snapshot under the same city key. Compare both material overrides independently with the distant worker offline from the asset package. Replace the palette and check the ancestor tiles. Reject a stale binding.
