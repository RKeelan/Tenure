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
- `wall`: optional, a wall around the grid, with its towers and gates.
- `water`: default empty, the water that is not on a lot, such as street wells and fountains, rivers and channels.
- `actors`, `households` and `persons`: the authored actors, households and persons, each given whole as its record in the document, with its identifier, and optionally a mark, a name and an external reference.
- `region`: default empty, the [region](upper-layers.md#the-region) that feeds the town.

A street gives its identifier, where its centreline is, in decimetres (the x of a street running north, the y of a street running east), its width in decimetres, its kind, a kind of leg of the ruleset, and optionally its rank, its works, its name and its mark. A work on a street, such as paving, a drain or a bridge, gives its kind, a [kind of work](ruleset.md#kinds-of-work) of the `segment` form, and stands on the whole street or on one of its segments, given by its number, counting from 1.

A block gives its identifier, its cell as a column and a row, its layout, and optionally its mark and an external reference. Columns count from 0 between the two westernmost streets running north, and rows from 0 between the two southernmost streets running east. A cell has at most one block, and a cell with none is left as open ground.

A layout is one of:

- a row: the side of the block the lots face, north, south, east or west, and the lots, each the full depth of the block;
- back to back: the side the front row faces, the depth of the front row in decimetres, its lots, and the lots of the back row, which faces the opposite side and takes the rest of the block's depth.

The lots of a row are listed from west to east along a north or south face, and from south to north along an east or west face.

A lot gives, all optionally: its parcel's identifier, its width along the street in decimetres, its mark, its name, an external reference, the tenancy of its parcel, a building, the water on it, the works at points on it, such as cesspits, and the establishments on its open ground. The water and the works on a lot are each at a point given as a distance along the street from the lot's western or southern side and a distance back from the street, in decimetres. A work at a point gives its kind, a kind of work of the `point` form.

A building gives its building type, its [design height](presentation.md#elevation-and-capacity) in centimetres from the floor datum to the highest roof surface excluding fittings, and optionally its depth back from the street in decimetres, its mark, its name, an external reference, its dwellings and the establishments in it.

A dwelling gives its share, a dwelling share of the ruleset, its floor area, and optionally its mark and its tenancy. A floor area is either a number of square metres or one storey of the building: the area of its footprint in square metres, rounded down.

A tenancy gives a tenure and a holder, which is an actor or authored household by identifier, or an open holder with a kind of owner and optionally a class, and optionally its mark. An establishment gives its kind and an operator, which is an actor or authored household by identifier, or an open operator with a tenure and a kind of owner, and optionally its mark.

A wall gives its identifier, its kind, its distance outside the outer streets and its width in decimetres, and optionally its towers, its gates, its mark, its name and an external reference. Towers give their kind and their spacing, the most there is between one and the next, in decimetres. A gate gives the street that passes through it, the side of the grid it is on, north or south for a street running north and east or west for one running east, and its kind, and optionally an identifier, its mark, its name and an external reference.

A feature of water gives its kind, a kind of water of the ruleset, and where it is, and optionally an identifier, the kinds of work that stand on it, the water that feeds it, its mark, its name and an external reference. Water that is not on a lot is at one of:

- a point on a street: the street, the distance along it from its first crossing in decimetres, and the side, left, right or centre;
- a point of the plane, as a well on open ground is;
- a line with a width in decimetres, as a river or a channel to a fountain is.

A region gives its rural units, route legs, routes, channels and tracts, each whole as its record in the document, as the authored actors are, and its gateways. A gateway is described as a gate is: the street and the side of the grid at which it joins the town, and its kind.

Ruleset keys are stored unresolved, as everywhere in the document ([the physical layers](layers.md#conventions)). The builder checks that they are written as identifiers are, and the topology tier of validation checks them against a ruleset.

## Marks

Every feature the builder writes is authored, in `authored/<layer>.jsonl`, with the status `canon` or `placeholder` ([the city document](document.md#features)). A reference town has no generated features: it describes what a builder states of a town, and filling the rest is the generator's.

A part of the description that is not given a mark takes the mark of the part that contains it: a street, a block, an authored feature, the wall, a gateway and water that is not on a lot take the town's; the towers and gates of the wall take the wall's; a lot takes its block's; a building, the water on a lot, the tenancy of a lot and the establishments on its open ground take the lot's; a dwelling and the establishments in a building take the building's; and the tenancy of a dwelling takes the dwelling's. A street node is canon if both its streets are, or at a gate, if both the gate and its street are, and a placeholder otherwise. A segment takes its street's mark, and a work on a street or at a point on a lot, which is part of its segment or parcel, has no mark of its own. An entry of the gazetteer takes the mark of what it names, and the district the town's.

## Layout

Coordinates are whole decimetres on the plane, as everywhere in the document, and every ring the builder makes is an axis-aligned rectangle, written counter-clockwise from its south-west corner. Every corner of every ring is therefore at whole decimetres, so the parcels of a block tile it exactly and each structure lies within its parcel, as [validation](validation.md#parcels-structures-and-frontages) requires with no tolerance.

### Streets

Every street runs the full length of the grid. A street node stands at each crossing of a street running north with a street running east, and each street is divided into a segment between each pair of neighbouring nodes. Streets running north run from south to north and streets running east from west to east, which sets the direction in which positions along them are measured and their sides are named. Each segment has its street's kind, rank and width, the works given for the whole street and for the segment, in the order the street gives them, and no `via` vertices. Where a street has a gate, a further segment runs between the street's outermost crossing at that end and the gate, with the works given for the whole street. No segment has a kind of work twice.

Neighbouring streets must lie far enough apart that half of each one's width, rounded up, leaves room for a block between them.

### Walls and gates

A wall is a rectangle around the grid. Its inner face lies its distance outside the outer edge of each outer street, so its centreline lies half the street's width, the distance and half the wall's width from the street's centreline, each half rounded up. Each of its four sides is a fortification, a line with the wall's kind, width and external reference. The sides run counter-clockwise: the south side from west to east, the east side from south to north, the north side from east to west and the west side from north to south. A wall has some width.

A gate is a fortification placed on the side of the wall its street meets, on its `centre`, at the point where the street's centreline crosses the wall's. A street node that names the gate stands at the same point, and the street runs out to it. A street has at most one gate at each end.

Towers are fortifications at points on the wall's centreline. Each side is divided into the fewest equal parts no longer than the spacing, which is at least 1 dm, and a tower stands where each part starts, its distance along the side rounded down to the decimetre, so each corner has one tower. A tower that would stand within half the width of a gate's street, rounded up, of the gate is left out.

### Blocks

A block's ring is its cell less half the width of each street around it, rounded up: its west edge lies half the western street's width east of that street's centreline, and so on. A block's frontages therefore lie within half the street's width, rounded up to the decimetre, of the street's centreline, well within the half width and 1 m that validation allows.

### Lots

A row of lots runs the length of its block's face. A lot with a width takes it, and the length the lots with widths leave is shared equally among the lots without one, the first of them each taking one decimetre more when it does not divide exactly. The lots must fill the row: when every lot has a width, the widths sum to the row's length, and otherwise they leave at least a decimetre for each lot without one.

A row's depth is the block's depth back from its face, or for a back-to-back layout, the front row's depth and what remains of the block's. The front row's depth is at least 1 dm and less than the block's.

Each lot is a parcel, a rectangle the lot's width along the street and the row's depth back from it. Its frontage is one span along the segment of the street its row faces, from the lot's start to its end, measured from the segment's start, on the side of the street the block lies on: the left of the street to its south or east, and the right of the street to its north or west.

### Buildings

A building is a structure the full width of its lot, standing at the street and reaching back its depth, or the depth of the lot if it gives none. Its depth is at least 1 dm and no more than the lot's, and its height is more than 0. Neighbouring buildings share their party walls. It has one entrance, on its lot's frontage, at the middle of the lot's width along the street, rounded down.

The builder does not check that a building holds its dwellings: how many storeys a height gives depends on the building type, which only the ruleset knows, so [validation](validation.md#dwellings) checks it.

### Water and works on lots

Water at a point on a street lies on its centreline if its side is the centre, and otherwise half the street's width, rounded down, to that side of it, so that it is in the street. It is no further along than the street's last crossing. Water given as a line has some width, and its vertices are not all at one point.

Water and works at a point on a lot lie within the lot or on its edge.

The features that feed water are named by identifier, as holders are, and loading checks that they exist.

### The region

A gateway is at the street node of the gate at its street's end, or where there is no gate, at the street's outermost crossing at that end. An end of a street has at most one gateway. The other features of the region are written as they are given, and name the town's gateways, water, districts, parcels and works by the identifiers below.

### Holdings and establishments

The tenancy of a lot is a holding of its parcel. The tenancy of a dwelling is a holding of the dwelling, held of its lot's holding if the lot has one, so that a lot let to a head tenant who sublets its floors is a chain. An establishment on a lot's open ground is on its parcel, and one in a building is in its structure.

## Identifiers

The description gives the identifiers of the streets, blocks, wall, district and authored features, and may give those of lots, gates, gateways and water. The builder makes the rest from them:

- the street node where the street running north `n` crosses the street running east `e`: `<n>-x-<e>`;
- the segments of a street `s`: `<s>-1`, `<s>-2` and so on, in the street's direction;
- the segment of a street `s` to a gate on a side of the grid: `<s>-north`, `<s>-south`, `<s>-east` or `<s>-west`;
- the sides of a wall `w`: `<w>-north`, `<w>-south`, `<w>-east` and `<w>-west`;
- the towers of a side `d` of a wall: `<d>-tower-1`, `<d>-tower-2` and so on, in the side's direction, counting those left out at a gate;
- a gate without an identifier of its own, at the north end of a street `s`: `<s>-north-gate`, and so for the other sides; and the street node at a gate `g`: `<g>-node`;
- a gateway without an identifier of its own, at the north end of a street `s`: `<s>-north-gateway`, and so for the other sides;
- water that is not on a lot, without an identifier of its own: `water-1`, `water-2` and so on, counting all such water whether it has its own identifier or not; and water on a lot whose parcel is `p`, in the same way: `<p>-water-1`, `<p>-water-2` and so on;
- the parcel of a lot of block `b` without an identifier of its own: `<b>-1`, `<b>-2` and so on, through the front row and then the back row, counting every lot of the block whether it has its own identifier or not;
- the holding of a parcel `p`: `<p>-holding`;
- the structure of a building on a parcel `p`: `<p>-building`;
- the dwellings of a structure `s`: `<s>-dwelling-1`, `<s>-dwelling-2` and so on, in the order given, and the holding of a dwelling `d`: `<d>-holding`;
- the establishments of a lot whose parcel is `p`: `<p>-establishment-1`, `<p>-establishment-2` and so on, those on its open ground first and then those in its building;
- the entry of the gazetteer that names a street: the street's identifier, naming all its segments in order; the entry that names a wall: the wall's identifier, naming its four sides; and the entry that names a lot, a building, a gate, a gateway, water or an authored feature `f`: `<f>-name`.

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
