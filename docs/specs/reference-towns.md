# Reference towns

A reference town is a city document laid out by a program from a short description, so that a town of hundreds or thousands of parcels can be stated in a page and regenerated exactly, rather than written by hand as JSON Lines. Reference towns are fixtures for the tests of every crate and for calibration. This document specifies the description and the rules by which the builder lays it out. The code is in `crates/tenure-gen/src/reference_town.rs` and `crates/tenure-gen/src/reference_town/`, behind `tenure-gen`'s `test-support` feature, so that other crates' tests can depend on it without the game doing so.

## The description

A description is a Rust value, a `Town`, built in the test or fixture that uses it. It is Rust rather than a data file because a town is mostly repetition, such as forty house lots along a street, and Rust's loops, functions and `vec![lot; n]` state that in a line where a data file would need a repetition syntax of its own. The compiler also checks the description's shape, and the builder is used only by tests and fixtures, which are Rust already.

A town gives:

- `mark`: canon or placeholder, the mark of every feature the description does not mark otherwise. It is placeholder unless given.
- `district`: optional, the identifier of a district covering the grid, from the centrelines of its outer streets, or, in a town without one, the land within the centreline of its wall, which must be closed.
- `districts`: default empty, the town's other districts, such as its suburbs, each given whole as its [record](layers.md#districts) in the document, with its ring, in the same way as the authored actors.
- `north_south`: the streets of the grid running from south to north, in order from west to east, at least two.
- `east_west`: the streets of the grid running from west to east, in order from south to north, at least two.
- `blocks`: the city blocks, each in a cell of the grid.
- `ways`: default empty, the streets off the grid, which follow any line. A town has a [grid](#the-grid), streets off it, or both. One without a grid has no `blocks`, and leaves out `north_south` and `east_west`.
- `junctions`: default empty, the places where streets meet, other than the crossings of the grid.
- `plots`: default empty, the city blocks between streets of any shape, on the grid or off it, that are cut into lots from a mix or into those of a list.
- `quarters`: default empty, the groups of such blocks that share out one list of lots.
- `strips`: default empty, the strips of lots along the streets.
- `wall`: optional, a wall around the grid or along any line, with its towers and gates.
- `water`: default empty, the water that is not on a lot, such as street wells and fountains, rivers and channels.
- `actors`, `households` and `persons`: the authored actors, households and persons, each given whole as its record in the document, with its identifier, and optionally a mark, a name and an external reference.
- `region`: default empty, the [region](upper-layers.md#the-region) that feeds the town.

A street of the grid gives its identifier, where its centreline is, in decimetres (the x of a street running north, the y of a street running east), its width in decimetres, its kind, a kind of leg of the ruleset, and optionally its rank, its works, its name and its mark. A work on a street, such as paving, a drain or a bridge, gives its kind, a [kind of work](ruleset.md#kinds-of-work) of the `segment` form, and stands on the whole street or on the part of it between two neighbouring crossings of the grid, given by its number, counting from 1 at the street's southern or western end. A road to a gate is not one of these parts.

A street off the grid gives its identifier, the stop where it starts and its stretches, at least one, and optionally its rank, its works, its bridges, its name and its mark. Each stretch runs from the end of the one before, either straight to a stop or along a smooth curve through a list of stops to the last of them, and gives its width in decimetres and its kind. A work can stand on one stretch, given by its number, counting from 1. A stop is a point, or the identifier of a junction or of a crossing of the grid.

A junction gives its identifier, its place and optionally its mark. Its place is a point, or a distance in decimetres along a street, measured from the start of a street off the grid and from the first crossing of a street of the grid. A point on the road from the grid to a gate, short of the gate, is on that street, so that another street can cross it there. Every street that stops at the junction meets the others there.

A bridge of a street off the grid gives the line of open water it crosses, by identifier, its kind, a kind of work of the `segment` form, and which of the street's crossings of that water it is at, counting from 1 at the street's start. It is at the first unless it says otherwise.

A strip is a row of lots along one side of a street, with no other row behind it. It gives its identifier, its street, the side of the street it lies on, left or right, where it starts and ends along the street, in decimetres from the start of a street off the grid or the first crossing of a street of the grid, the depth of its lots and the lots, in order along the street, and optionally its mark and an external reference.

A block gives its identifier, its cell as a column and a row, its layout, and optionally its mark and an external reference. Columns count from 0 between the two westernmost streets running north, and rows from 0 between the two southernmost streets running east. A cell has at most one block, and a cell with none is left as open ground.

A layout is one of:

- a row: the side of the block the lots face, north, south, east or west, and the lots, each the full depth of the block;
- back to back: the side the front row faces, the depth of the front row in decimetres, its lots, and the lots of the back row, which faces the opposite side and takes the rest of the block's depth.

The lots of a row are listed from west to east along a north or south face, and from south to north along an east or west face.

A lot gives, all optionally: its parcel's identifier, its width along the street in decimetres, in a strip its depth in decimetres, if not the strip's, its mark, its name, an external reference, the tenancy of its parcel, a kind of open ground that covers it, its buildings, in a list, the water on it, the works at points on it, such as cesspits, and the establishments on its open ground. The water and the works on a lot are each at a point given as a distance along the street from the lot's western or southern side, or in a strip from the side nearer the street's start, and a distance back from the street, in decimetres. A work at a point gives its kind, a kind of work of the `point` form.

A building gives its building type, its [design height](presentation.md#elevation-and-capacity) in centimetres from the floor datum to the highest roof surface excluding fittings, and optionally its depth and its width in decimetres, where it starts along the street and its distance back from the street, both measured as for a point on the lot, its mark, its name, an external reference, its dwellings and the establishments in it. It can instead give its footprint as points on the lot, the corners in order round it either way, and then gives no size or distance.

A dwelling gives its share, a dwelling share of the ruleset, its floor area, and optionally its mark and its tenancy. A floor area is either a number of square metres or one storey of the building: the area of its footprint in square metres, rounded down.

A tenancy gives a tenure and a holder, which is an actor or authored household by identifier, or an open holder with a kind of owner and optionally a class, and optionally its mark and its superior, a holding by identifier. An establishment gives its kind and an operator, which is an actor or authored household by identifier, or an open operator with a tenure and a kind of owner, and optionally its mark.

A wall gives its identifier, its kind, its course and its width in decimetres, and optionally its towers, its gates, its mark, its name and an external reference. Its course is either around the grid, at a distance in decimetres outside the outer streets, or a centreline of its own. A wall whose centreline ends where it starts is closed. Any other is open, such as one that ends at a river. Towers give their kind and their spacing, the most there is between one and the next, in decimetres. A gate gives the street that passes through it, where along the street it is, and its kind, and optionally an identifier, its mark, its name and an external reference. It is at one of the street's crossings of the wall, given by its number, counting from 1 at the street's start. In a wall around the grid, a gate of a street of the grid can instead be at a side of the grid, north or south for a street running north and east or west for one running east.

A centreline is a point where it starts and its parts, at least one, each running from the end of the one before, either straight to a point or along a smooth curve through a list of points to the last of them.

A feature of water gives its kind, a kind of water of the ruleset, and where it is, and optionally an identifier, the kinds of work that stand on it, the water that feeds it, its mark, its name and an external reference. Water that is not on a lot is at one of:

- a point on a street: the street, the distance along it in decimetres, from its first crossing if it is of the grid and otherwise from its start, and the side, left, right or centre;
- a point of the plane, as a well on open ground is;
- a line with a width in decimetres, as a river or a channel to a fountain is, given either as a list of points with straight pieces between them or as a centreline. It is open water at ground level unless the description says it is a conduit, carried above or below the ground, as an aqueduct is.

A region gives its rural units, route legs, routes, channels and tracts, and the holdings of its rural units and their land, each whole as its record in the document, as the authored actors are, and its gateways. A gateway is described as a gate is, with the street at whose end it is, and its kind. It is at the start or the end of its street, or, for a street of the grid, at a side of the grid.

Ruleset keys are stored unresolved, as everywhere in the document ([the physical layers](layers.md#conventions)). The builder checks that they are written as identifiers are, and the topology tier of validation checks them against a ruleset.

## Marks

Every feature the builder writes is authored, in `authored/<layer>.jsonl`, with the status `canon` or `placeholder` ([the city document](document.md#features)). A reference town has no generated features: it describes what a builder states of a town, and filling the rest is the generator's.

A part of the description that is not given a mark takes the mark of the part that contains it: a street, a junction, a block, a strip, an authored feature, the wall, a gateway and water that is not on a lot take the town's; the towers and gates of the wall take the wall's; a lot takes its block's or its strip's; the buildings and the water on a lot, the tenancy of a lot and the establishments on its open ground take the lot's; a dwelling and the establishments in a building take the building's; and the tenancy of a dwelling takes the dwelling's. A crossing of the grid is canon if both its streets are, and the street node at a gate if both the gate and its street are, and each is a placeholder otherwise. The segments of a street, and its nodes that are not junctions, crossings or at gates, take the street's mark, and a work on a street or at a point on a lot, which is part of its segment or parcel, has no mark of its own. An entry of the gazetteer takes the mark of what it names, and the district the town's.

## Layout

Coordinates are whole decimetres on the plane, as everywhere in the document, and every ring the builder makes is written counter-clockwise. Those of the blocks of the grid and their lots are rectangles along the axes, written from the south-west corner. Every corner of every ring is at whole decimetres and neighbours share their corners, so the parcels of a block tile it exactly and each structure lies within its parcel, as [validation](validation.md#parcels-structures-and-frontages) requires with no tolerance.

### The grid

The grid is a short way to describe the streets of a planned town, the blocks between them and a wall around them. The builder writes it out as the parts of a description that can lie anywhere, and lays those out by the same rules as any others:

- Its streets become [streets](#streets) with a straight stretch between each pair of neighbouring crossings. Those running north go from south to north and those running east from west to east, which sets the direction in which positions along them are measured and their sides are named. They come before the streets off the grid.
- Each crossing becomes a [junction](#junctions) at a point.
- A gate at a side of the grid adds a straight stretch, the road to the gate, between the street's outermost crossing on that side and the wall, with the street's width and kind and the works given for the whole street. The street then starts or ends at the gate. Distances along the street are still given from its first crossing. A street inside the wall can cross the road at a junction given as a point of it.
- A wall around the grid becomes a wall with a centreline of its own.
- The rows of a block become rows of lots along the streets that they face, which are cut into lots as [strips](#strips) are.

Neighbouring streets must lie far enough apart that half of each one's width, rounded up, leaves room for a block between them. A street of the grid has no bridges, so it cannot cross open water, on the grid or on the road to a gate.

### Walls and gates

A wall has a fortification for each part of it, a line with the wall's kind, width and external reference. Its curves are drawn as those of [streets](#streets) are. It does not cross or touch itself, except where a closed wall ends at its start, and does not run through a block of the grid. A wall has some width.

A wall around the grid is a rectangle. Its inner face lies its distance outside the outer edge of each outer street, so its centreline lies half the street's width, the distance and half the wall's width from the street's centreline, each half rounded up. Its four parts run counter-clockwise: the south side from west to east, the east side from south to north, the north side from east to west and the west side from north to south.

A gate is a fortification placed on the part of the wall its street meets, on its `centre`, at the point where the street's centreline crosses the wall's. A street node that names the gate stands at the same point.

A street passes through its gates and goes on outside the wall, or starts or ends at one. Its node at a gate is a vertex of its line, at the nearest whole point, and moves no other part of the street, as with a [junction](#junctions) at a distance along it. Where a bend is as far along the street, to the decimetre, the node is at the bend. It has a gate at each point where it crosses or touches the wall, which can be the wall around the grid. The builder refuses:

- a crossing without a gate, a gate at a crossing the street does not have, and two gates at one crossing;
- a gate at a junction, or at the same point as another street's gate, since one street passes through a gate;
- a street that starts or ends with its centreline in the wall, other than at a gate;
- a street whose centreline is in the wall further from its gates than the wall's width, rounded up to an even number, and 1 m. So a street crosses a wall at no less than about 30°, though its edge can reach into the wall beside it.

What is in a wall, and in water, is measured by its [land](#strips), which is square at the ends of an open wall and of water. A wall or water whose land lies beyond the coordinate limit is refused.

Towers are fortifications at points on the wall's centreline. Each part is divided into the fewest equal parts no longer than the spacing, which is at least 1 dm, and a tower stands where each of these starts, its distance along the part rounded down to the decimetre, so each corner has one tower. An open wall has a further tower at its end. A tower that would stand within half the width of a street, rounded up, of the street's line is left out.

### Blocks

A block's ring is its cell less half the width of each street around it, rounded up: its west edge lies half the western street's width east of that street's centreline, and so on. A block's frontages therefore lie within half the street's width, rounded up to the decimetre, of the street's centreline, well within the half width and 1 m that validation allows. The rows of a block fill it, and give way to nothing.

### Lots

A row of lots runs the length of its block's face. A lot with a width takes it, and the length the lots with widths leave is shared equally among the lots without one, the first of them each taking one decimetre more when it does not divide exactly. The lots must fill the row: when every lot has a width, the widths sum to the row's length, and otherwise they leave at least a decimetre for each lot without one.

A row's depth is the block's depth back from its face, or for a back-to-back layout, the front row's depth and what remains of the block's. The front row's depth is at least 1 dm and less than the block's. A lot, and a building whose footprint is not given as points, is at least 3 m wide and 3 m deep, as on a strip.

Each lot is a parcel, a rectangle the lot's width along the street and the row's depth back from it. Its frontage is a span for each segment that it lies along of the street its row faces, from the lot's start to its end, measured from the segment's start, on the side of the street the block lies on: the left of the street to its south or east, and the right of the street to its north or west.

### Buildings

A building is a structure on its lot. Unless it says otherwise, it is the full width of the lot, stands at the street and reaches back the depth of the lot. One that gives a distance along the street or back from it, but no width or depth, has the rest of the lot's. Its width and its depth are each at least 1 dm, all of it is on the lot, and its height is more than 0. Neighbouring buildings share their party walls. A footprint given as points is a simple shape.

A lot can have several buildings, such as a house and a cottage in the yard behind it. They can share walls but do not overlap. Each is no more than 1 m from the front of the lot, or there is a way to it from there, over the lot and between the buildings, about 1 m wide. The builder refuses buildings that overlap, are partly off their lot or have no way to them. The way does not go through a building, so a house the full width of its lot leaves no way to one behind it, and a wing with no way beside it is part of the footprint of its house.

A building has one entrance, on its lot's frontage. That of a building the full width of the lot at the street is at the middle of the lot's width along the street, rounded down. That of any other is opposite its own middle if it is no more than 1 m from the front of the lot, and otherwise where the way to it starts.

Open ground is a structure whose footprint is the whole lot, with a height of 0 and an entrance where a building the width of the lot has one. A lot can have both open ground and buildings standing on it.

The builder does not check that a building holds its dwellings: how many storeys a height gives depends on the building type, which only the ruleset knows, so [validation](validation.md#dwellings) checks it. The exception is a lot of a [strip](#strips) that is made narrower, whose buildings must hold them in as many storeys as they need on the whole lot, whatever their heights.

### Streets

A street has a node at each end of each stretch and at each junction it passes, and a segment between each pair of neighbouring nodes, with its stretch's kind and width, and the street's rank and works. The points at which a line bends within a stretch are the segment's `via` vertices. No segment has a kind of work twice.

A curve passes through each of its points. It is a cubic from each to the next, whose direction at a point between two others on a curve is midway between the directions to it from the one before and from it to the one after. Where a curve meets a straight stretch it follows that stretch's direction, so the street has no corner there, and it cannot turn by more than a right angle from that stretch to its next point. Its tangents are no longer than the distance between the points, so it does not turn back between them however they are spaced. No two points that follow one another are more than 1 km apart. A curve is divided into straight pieces, as few equal parts as leave none more than 1 dm from the curve, and each vertex is rounded once.

### Junctions

Streets that stop at the same junction share its node. The width and the kind of a street change only where one stretch ends and the next starts, at a node.

A junction at a distance along a street becomes a vertex of that street's line, at the nearest whole point, and divides the segment there. A street can end at such a junction, as at a T, or go on past it, as at a crossing. Distances are measured along the line as it is before any of these junctions is added, so that adding one moves neither another nor a strip. A street is placed once every junction it stops at has been, so two streets cannot each stop at a junction along the other.

The builder refuses two junctions at one point, a junction given as a point at which no street stops, streets that cross or touch where they share no junction, a street that runs through a block of the grid or reaches further into one than validation allows, a street that is not joined to the rest, and one whose edge lies beyond the coordinate limit. It does not check whether a street crosses itself.

### Rivers and bridges

A street needs a bridge at each point where its centreline crosses or touches a line of open water. It passes a conduit without one. The bridge is a segment of its own, with the bridge's kind among its works. It runs from the nearest point along the street before the crossing to the nearest after it at which the street is clear of the water across its whole width, so that a street at a slant has a longer bridge. A street node stands at each end. A river that bends under a bridge can cross the street more than once there, and the bridge's crossings are counted as one.

A bridge is straight, so the builder refuses one that does not reach both banks before the street bends, changes its width or kind, or ends. It also refuses a crossing without a bridge, a bridge at a crossing the street does not have, two bridges at one crossing, two bridges that overlap, a junction or a gate on a bridge, and a street whose centreline is in open water anywhere else.

A river can run under the wall and through the town. The wall is unbroken across it. The builder does not check whether water crosses a block of the grid.

### Strips

A strip is a city block, whose ring runs along the fronts of its lots and back along their rears. Its lots fill it as the lots of a row fill theirs, with widths measured along the street's line.

The side between two lots starts at a front corner half the street's width, rounded up, from the street's line. Where the street curves, its direction at the corner is taken between the points 2 m before and after. The side runs back in a direction of whole numbers, such as 10 across and 3 back: of the steps no longer than 15 dm, the one nearest to square to the street, which is within about 2° of it. Every corner on the side lies a whole number of steps from its front, so corners at different depths are exactly in line. The depths of lots and buildings are rounded to the nearest step, by 75 cm at most, and exact beside a street that runs along an axis.

Where the street's width changes, its edge steps in or out. The side between two lots there starts at the edge of the narrower stretch, and each lot's front lies at the edge of its own, to the nearest whole step. Steps longer than 5 dm are not used for a side from which some front could then not lie within about a metre of the edge of a wider stretch; the direction of such a side is within about 7° of square. A lot that fronts stretches of different widths has the front that the widest needs. A strip is refused where the width changes by so much that two neighbouring lots share no side.

A strip gives way to every other street, including the road to a gate, to the wall, to lines of water, to the blocks of the grid and to the strips given before it. No lot of a strip has inside it water that is given as a point of the plane. Water at a point on a street lies in the street, so no strip gives way to it. The builder first checks every lot as it is described: a mistake in its shape, its buildings or a point on it is refused, whatever is in the lot's way. It then judges which lots are clear of all of these, reach no further into any street than [validation](validation.md#where-features-stand) allows, and front a segment of their own. The longest part of the strip that is clear is kept, measured along the street:

- It is a run of clear lots with the lot at each end of the run, which is made narrower from its far side, by as many steps of 2 dm as it takes to be clear. It can also be a single lot made narrower on both sides.
- A lot is made narrower only if at least 3 m of it is left, if it still shares a side with the neighbour that is kept, if there is still a way to each of its buildings, and if each still holds the dwellings described, in as many storeys as they need on the whole lot. Otherwise it is left out.
- The other lots stay as they are. Buildings, water and works at a point keep their place on the ground. A building is cut off at the edge of what is left of its lot, unless its footprint is given as points, which must all be on what is left. Any water or work past the edge is at the edge.

The builder reports each lot that is narrower than described or left out, and refuses a strip with none left. It also refuses a town in which another feature names one of a lot that is left out, such as a holding of its parcel.

The land of a street is a rectangle along each straight piece of its line, as wide as the street and square at both ends, with the corner on the outside of each bend filled out to where the edges meet, or not as far if the bend is more than a right angle. Where the width changes at a bend, the corner is that of the narrower stretch. A street that ends on another ends at that street's line, and takes nothing past it, though it is wide or meets it at a slant. Its end is square there too, so at a slant it leaves a small wedge between its corner and the edge of the other street, on one side, that is the land of neither. The land of a wall or a line of water is made in the same way.

Validation measures a street's segments, and less of their width than this, but it rounds their ends, so a wide street that ends at a sharp angle on a narrow one can reach a little way past it by that measure. A lot must be clear by both.

The front of a lot is straight unless it would stray from the edge of the street, by more than 5 dm. It then has a further corner at a bend. It can bend outwards only, so a lot on the outside of a sharp bend must be split there. So must one whose front would reach further into a narrow street than validation allows, less a decimetre for rounding.

A building has four corners. One the full width of its lot has the front corners of the lot, and a point on each of the lot's sides. Neighbouring buildings share their party wall exactly, whatever their depths. A side of a building that is not at a side of the lot starts between the front corners, and runs back in whole-number steps in a direction between those of the lot's sides, so that two buildings that meet there share a wall exactly too. Distances back from the street are rounded to the nearest step on each side. Beside a street at a slant, a building described as close behind another can therefore overlap it, and an alley can be a few decimetres narrower than described.

A lot, or a building whose footprint is not given as points, is refused if it is less than 3 m wide at its front or its rear or less than 3 m deep, or if one of its corners is under 60°. A building at least 3 m wide on part of its lot is not refused if rounding its corners makes it up to 2 dm narrower than that. A lot is also refused if its sides cross or it overlaps another of its strip, as on the inside of a tight curve.

A lot's frontage has a span for each segment it fronts, except those that validation would find it on the wrong side of or too far from, as at a sharp bend or where a much wider segment sets the lot back. A lot left with no span is not clear, and its strip is shortened. A lot opposite the end of a street that meets its own fronts both of the segments that join there. Its building's entrance is in a span that the building is beside, as near as can be to the place that it is [opposite](#buildings), and where two segments meet there, at the start of the second. Water and works at a point on a lot lie between the points as far back on its two sides, at the nearest whole point on the lot. They are no further back than the rounded depth of the lot's shallower side.

### Blocks cut from a mix

A block cut from a mix gives its identifier, a point inside it, the kinds of lot in the mix, what is on its open ground, and optionally a seed, a mark and an external reference. Each kind gives the least and the greatest width and depth of its lots, in decimetres, how often it is drawn against the others, and a lot, which has no identifier, width or depth of its own. The code that cuts it is in `crates/tenure-gen/src/block.rs` and `crates/tenure-gen/src/block/`. It is not part of the builder, and works on any block between streets.

The block is the ground around the point that streets go all the way round. Its edge is half a street's width, rounded up, from the line of the street beside it, or up to 4 dm further where the street is under 8 dm wide or rounding would spoil the block. A corner is where two such edges meet. It is cut back where they would meet far past the ends of their streets, and a block goes square round the end of a street that stops inside it. Where streets pinch the ground so that there is no room between them, it is a block on each side. Where another street reaches over the ground, as a wide one can where it ends at a sharp angle on a narrower one, the block stops at the edge of that street. The edge is straightened, by no more than 5 dm, or less beside a street under 24 dm wide. A point with no such ground around it, or whose ground has no room for a block of 9 m² that is clear of every street, is refused.

The block starts as one piece, and only two things change it: a piece is divided along a path between two points of its edge, or two pieces that share an edge are joined. After each:

- every ring is simple and runs counter-clockwise;
- every edge of a piece is an edge of the block, or an edge of one other piece the other way about, so that the pieces tile the block;
- the block's ring is within a decimetre of where it was, and rounding has taken it no further into a street than [validation](validation.md#where-features-stand) allows.

A change that would break one of these is not made, so any block can be cut, and a block that no cut suits is one open lot. A cut that ends on a slanted edge of the block ends at the nearest whole point, which can be up to a decimetre outside the edge if a street lies beside all of it. Elsewhere the point is on the edge or inside it, since another block can lie against it.

The edge of the block is divided into sides, which end where it turns by more than 30°, and where a curve has turned by 60°. A side can run past several streets, as one opposite a junction does. An edge of the block that lies beside streets for only part of its length is divided where they stop, so that each edge either is along a street or is not. A street is taken to go half its width past its ends and its corners, as its carriageway does round the end of a street or where the block turns in. A stretch under 3 m along a street, or without one, counts with the rest of its edge.

A row is cut off along each side in turn: that on the widest street first, and of those on streets as wide, the longest first. The street of a side with several is the one that it is beside for the longest. A corner belongs to the row that is cut first, because its rear runs straight on to the edge of the ground there. A row's depth is that of the deepest of three lots drawn from the mix, and at least 6 m. Where a street is on the far side of the ground:

- a row runs from street to street if the ground is less than 12 m deep;
- it takes half the depth if there is no room for two rows and 10 m between them.

Elsewhere, a row takes all the ground behind it if less than 10 m would be left. Ground left in the middle is open ground if it is at least 100 m² and about 6 m across, and otherwise joins a row.

The open ground in the middle of a block is a parcel of its own, with a passage 3 m wide to a street along the side of a lot. The passage is part of the parcel, and gives it its frontage, so that it can be held, entered and built on as any other lot can. If no lot can spare a passage, the ground is joined to a lot, as the back of its plot, or to other open ground if no lot is beside it. Every parcel of the block therefore has frontage on a street, and a block in which some ground could not be given any is one open lot.

The widths of a row's lots are drawn from the mix until they fill it, and are then stretched or squeezed to fit. The side between two lots runs back from the street in whole-number steps, as in a strip, and its last part, up to 3 m, leads to the nearest whole point of the rear. A side that would start within 2.5 m of a point where the front bends inwards, or 1 m if the lots are listed, starts at that point, and one that would leave a lot with no frontage or no room for a building is moved by up to 3.5 m along the front. A lot that was drawn shallower than its row gives the ground behind it to the open ground there, if there is some and the ground given up is not along a street, as it can be at a corner.

What cannot be done by these rules is done in this order, and the builder reports each case:

- a row is made shallower, by a quarter and then by a half, and then shorter;
- a lot with no frontage or no room for a building, or ground too narrow to be open ground or that no passage can reach, is joined to a neighbour;
- it is left as open ground;
- the whole block is one open lot.

The builder also reports each side at least 3 m long along a street that ends with no row. The rows along the streets at either end of a short side often have all of its ground.

A building has four corners, none under 60°, unless its footprint is given as points. One the full width of its lot is as wide as the lot, unless a side of the lot is at a sharp angle to the front, and it is as deep as its kind says, or less if the lot has no room for that. Its sides are along the lot's own where they can be, so that neighbours share them exactly, whatever their depths. Where a side cannot be, it starts up to 9 m along the front, or up to 40 m if there is no room for a building nearer, as at a very sharp corner of the block. A building on a front that bends inwards stands up to two steps back from it. A point on a lot is measured along and square to its front. One that is off the lot, or less than 1 m inside it, is moved to the nearest place 1 m inside it, or as far in as there is room for, clear of all the lot's buildings if any of the lot is. Where they fill the lot, the point is inside it, as a well in a cellar or a back room is. The front of open ground in the middle of a block is the mouth of its passage. A building on it stands on the ground behind the passage, near the end of it, and is no wider than twice its depth. It shuts off no more than a tenth of the ground, and leaves a way at least 3 m wide from the passage to the rest. If there is no room for it there, it is refused, since it would shut the ground off from the street. A lot that is not cut from a mix is taken to have a passage if its front is no more than 3.6 m wide and, at least 3 m behind it, a side turns outwards by more than about 15° and goes at least 3 m to the side. A narrow lot whose sides run straight back has none, however wide it is behind.

A building with a width or a distance of its own is measured along the front and square to it, and a side of it at an end of the front is along the lot's own. It is made narrower or shallower, to no less than 3 m before its corners are rounded, if the lot has no room for it as it is described. On open ground in the middle of a block, distances are measured from the longest line across the ground beside the edges behind the passage, instead of from the mouth of the passage. The ground that the buildings there shut off together, between them and its edge, is no more than a tenth of the whole, and they leave a way as wide as the passage to the rest. A yard inside a ring of buildings, or an alley between two, does not count as ground that is shut off.

The lots of one kind differ in size and shape, so some can have no room for all the buildings described. They are placed in the order given:

- The first stands as though it were the full width of the lot, at the street, if there is no room for it where it is described. If there is no room for it there either, or its footprint is given as points and does not fit, it is refused.
- Any other that would overlap one before it, be partly off the lot, leave some building with no way to it, or shut off open ground behind a passage, is left out. The builder reports each of these, and refuses a town in which another feature names it or anything in it.

A lot fronts every street that it lies beside for at least 1 m, so that a lot opposite the point where one street segment gives way to the next fronts both, and a lot across the end of a street has a span of 8 dm there. Its entrance is on the nearest of the streets that its building is beside, opposite the middle of its front, or of the building if that is more than 10 m from there. A building with a width or a distance of its own has its entrance opposite its own middle, or the start of the way to it, as on any lot.

A block between streets is laid out before the strips, which give way to it. One on the land of the wall, of water or of another block is refused.

### Blocks cut into listed lots

A block can give a list of lots in place of a mix, where a town must have exactly those. Each has a width, and optionally a depth and an identifier, and can have a place: a point that it must hold. The block has every lot of the list once, or it is refused, with the lots that have no place in it named. A block that gives both a mix and a list is refused.

The block is cut as one from a mix is, except for how lots are chosen for a row. The rows are cut along the sides in the same order, so the list starts along the widest street:

- A lot with a place is in the row along the nearest stretch of street to there, with the middle of its front as near as can be to the point. The lots without a place fill the rest of each row in the order of the list, from the right as seen from the lots. A row ends before a gap between two placed lots that is too wide to fill, and another starts after it.
- A lot is made up to a fifth narrower or up to half wider than it is described, so that the lots fill their row. The widths are tried as they are described, and then up to 25% wider and 20% narrower by steps of 5%, the nearest first, until every lot has a place.
- A row is as deep as the deepest of its lots with a depth, or as deep as it can be if none has one. Where there is a street on the far side, it has that depth if at least 6 m is left behind it for another row, and otherwise half the ground. The last row can take all the ground behind it, up to a street on the far side.
- A row whose lots would have to be too wide to fill it stops short. Ground that is then left beside a street is open ground if it is broad enough.
- A lot that gives up a passage to the open ground is planned wider by the passage if it would otherwise be too narrow.

Nothing is drawn at random. The buildings and points on the lots are as in a block cut from a mix, and a lot can be deeper than it is described if there is no open ground behind it.

A lot of a quarter can also be tied to a street, and is then only in a row that lies beside that street. The rows along the street keep room for the lots tied to it. They have the others only as far down the list as there is then room, so that those keep their order. Where a side runs past several streets, the lots tied to one of them are on the part of the side beside it.

### Quarters

A quarter is a group of blocks with one list of lots between them, where a district of a town must have exactly those and it does not matter which block most of them are in. It gives its identifier, its blocks, its list, what is on its open ground, and optionally a filler, a seed and a mark. A block gives a name and a point inside it, and is found as one [cut from a mix](#blocks-cut-from-a-mix) is. An entry of the list gives a kind, which cannot be `open`, a number of lots, the lot, with a width, and where the lots are:

- in any block of the quarter;
- in one block, by its name;
- along a street, by its identifier, in any of the blocks beside it;
- at a point, which one lot holds.

The builder shares the lots out, and then cuts each block [into its own](#blocks-cut-into-listed-lots):

- The lots of a block or a point go to that block.
- The others go one at a time, those along a street first and then the widest first. Each goes to the block with the fewest lots of its kind for the room in it, among those with room left, so that a kind is spread over the quarter in proportion to the room in each block. The room is the width of the lots in a trial cut, all of the average size in the list. For a lot along a street, it is the width of those in the rows along that street. If no block has room, a lot goes to a block whose lots have to be up to a fifth narrower for it.
- In a block's own list, the lots of a kind are spaced evenly between the others.
- A block that has no place for some of its lots gives them up to other blocks. For a lot that has to be in the block, or along a street that no other block is beside, it gives up others at least as wide, and twice as much each time after the first. The lots are shared out up to six times in all. A lot at a point on a side street can empty most of its block in this way, since the rows along the wider streets are cut first and take the ground at the corners.
- The filler is one kind of lot. Each block then has about as many as it has places for, found in up to six cuts, at the end of its list, so they are along the streets that the other lots leave. Frontage that is left is open ground.

The draws of the quarter's seed decide which blocks have the odd lots of a kind and where in a block's list each kind starts. The draws for a block depend on its identifier and the kind, so that adding a block or a kind changes no other's.

A quarter that has no room for all its lots is refused, with the number of each kind that has none, where they had to be, the frontage they need and the frontage that is left over. The remedy is to take lots off the list, make them narrower, or give the quarter more streets. A quarter is also refused if a lot of its list has no room for one of its buildings, with the building and the kind of the lot. It is not refused where a lot's first or only building does not fit as it is described but does at the full width of the lot, at the street: the building stands there instead, as in any other block. A lot of the filler, or open ground, goes without the building, as in any other block. The builder reports, for each block of a quarter that is not refused, the number of its lots of each kind and of the filler, the pieces of open ground, the length of street it fronts, and how much of that is open ground other than passages.

### Sloped grids

A quarter often has regular streets that do not run due north and east. A sloped grid makes these. It is not a part of a town, but a helper that gives junctions, streets off the grid and the blocks of a quarter, which the description adds to its own. The streets of a town's own [grid](#the-grid) are made by the same rules, with no slope and no outline. It gives:

- an origin and a slope in whole numbers, such as 8 to 1, which is how far a street running east goes to the east for each step north;
- its streets running north, square to the slope, and its streets running east, along it, each as a street of a town's own grid is given. The place of a street is its distance from the origin, and is rounded to a whole number of steps of the slope, so that every crossing is a whole point exactly on the lines of both its streets. At 8 to 1, a street moves by up to 4 dm;
- optionally an outline, a ring that runs counter-clockwise. Only the blocks wholly inside it, measured to the centrelines of their streets, are made;
- optionally, the ends of streets that go on to a point or a junction outside the grid, by street, end and place.

A street goes from the first of its crossings beside a block to the last, and a street beside no block is left out. One that the outline would divide in two is refused. An end that goes on does so straight to its point or junction, with the street's width and kind, so the street can bend at its last crossing. That piece is part of the street, and is refused as any other street would be if it crosses something or turns too sharply. A work on one part of a street is on that stretch of the street that is made, counting such pieces.

### Water and works on lots

Water at a point on a street lies on its centreline if its side is the centre, and otherwise half the street's width, rounded down, to that side of it, so that it is in the street. Where the width of a street changes, the lesser width is used. The water is no further along than the street's last crossing, or the end of a street off the grid. Water given as a line has some width, and its vertices are not all at one point.

Water and works at a point on a lot lie within the lot or on its edge.

The features that feed water are named by identifier, as holders are, and loading checks that they exist.

### The region

A gateway is at the node where its street starts or ends. One at a side of the grid is therefore at the gate at that end of the street, or where there is no gate at a side of the grid, at the street's outermost crossing there. An end of a street has at most one gateway. The other features of the region are written as they are given, and name the town's gateways, water, districts, parcels and works by the identifiers below.

### Holdings and establishments

A holding is held of the superior its tenancy names. The tenancy of a lot is a holding of its parcel, held of no one if it names no superior. The tenancy of a dwelling is a holding of the dwelling, held, if it names no superior, of its lot's holding if the lot has one, so that a lot let to a head tenant who sublets its floors is a chain. An establishment on a lot's open ground is on its parcel, and one in a building is in its structure.

## Identifiers

The description gives the identifiers of the streets, junctions, blocks, wall, districts and authored features, and may give those of lots, gates, gateways and water. The builder makes the rest from them:

- the crossing of the street running north `n` and the street running east `e`, of the grid or a sloped grid: `<n>-x-<e>`;
- the segments of a street `s`: `<s>-1`, `<s>-2` and so on, from its start, except one that reaches a gate at a side of the grid, which is `<s>-north`, `<s>-south`, `<s>-east` or `<s>-west` and is not counted;
- the nodes of a street `s` that are not junctions, crossings or at gates: `<s>-node-1`, `<s>-node-2` and so on, from its start, counting those that are;
- the sides of a wall `w` around the grid: `<w>-north`, `<w>-south`, `<w>-east` and `<w>-west`; and the parts of any other: `<w>-1`, `<w>-2` and so on, from its start;
- the towers of a part `d` of a wall: `<d>-tower-1`, `<d>-tower-2` and so on, in its direction, counting those left out at a street;
- a gate without an identifier of its own, at the crossing numbered `n` of a street `s`: `<s>-<n>-gate`, or at the north side of the grid: `<s>-north-gate`, and so for the other sides; and the street node at a gate `g`: `<g>-node`;
- a gateway without an identifier of its own, at the start or the end of a street `s`: `<s>-start-gateway` or `<s>-end-gateway`, or at the north side of the grid: `<s>-north-gateway`, and so for the other sides;
- water that is not on a lot, without an identifier of its own: `water-1`, `water-2` and so on, counting all such water whether it has its own identifier or not; and water on a lot whose parcel is `p`, in the same way: `<p>-water-1`, `<p>-water-2` and so on;
- the parcel of a lot of block `b` without an identifier of its own: `<b>-1`, `<b>-2` and so on, through the front row and then the back row, counting every lot of the block whether it has its own identifier or not;
- the parcel of a lot of a block cut from a mix `b`: `<b>-1`, `<b>-2` and so on, counting its open ground;
- the parcel of the `n`th lot of the list of a block `b`: `<b>-<n>`, and its open ground is numbered on from there;
- the city block of the block named `b` in a quarter `q`: `<q>-<b>`, and the parcels of its lots of the kind `k` without an identifier of their own: `<q>-<b>-<k>-1`, `<q>-<b>-<k>-2` and so on, in the order of the block's list, with those of the filler after the others of their kind, and those of its open ground: `<q>-<b>-open-1` and so on;
- the block of a sloped grid in the third column from the west and the second row from the south: `3-2`;
- the parcel of a lot of a strip `s` without an identifier of its own: `<s>-1`, `<s>-2` and so on, in the same way;
- the holding of a parcel `p`: `<p>-holding`;
- the structure of the first building on a parcel `p`: `<p>-building`, those of the others: `<p>-building-2`, `<p>-building-3` and so on, in the order given, and that of its open ground: `<p>-ground`;
- the dwellings of a structure `s`: `<s>-dwelling-1`, `<s>-dwelling-2` and so on, in the order given, and the holding of a dwelling `d`: `<d>-holding`;
- the establishments of a lot whose parcel is `p`: `<p>-establishment-1`, `<p>-establishment-2` and so on, those on its open ground first and then those in its buildings, in the order given;
- the entry of the gazetteer that names a street: the street's identifier, naming all its segments in order; the entry that names a wall: the wall's identifier, naming its sides or parts; and the entry that names a lot, a building, a gate, a gateway, water or an authored feature `f`: `<f>-name`.

Every identifier must follow the rules of the document's identifiers and must not have the generated form ([the city document](document.md#generated-identifiers)), since a later generation could make it, and no identifier may be used twice, even if one of the two features is a building that is left out, or is in one or on a lot that is.

## Building and writing

Building a town lays it out and gives the contents of every layer file of its document, by path, in the canonical form. It uses nothing but the description: no clock and no order of a hash table, and the only random draws are those that choose the lots of a [block cut from a mix](#blocks-cut-from-a-mix) and those that share out the lots of a [quarter](#quarters), whose seeds are in the description, so the same description always gives the same bytes. A description that cannot be laid out is refused with what is wrong with it.

A town can also be loaded into the layers of a place, as tests that need the place rather than the files do, and written as a city directory. Writing saves through [the city directory](directory.md), creating the directory if it is missing: files whose contents are unchanged are left alone, and layer files of the directory the town does not have are removed, so writing a changed description over a town leaves exactly the new town.

## The curved street

`crates/tenure-gen/examples/curved-street.rs` describes an invented place of one street, about 200 m long, that runs straight, curves and goes on at a slant, with a strip of lots on each side. It validates the place against the High Medieval France ruleset and draws its map:

```
cargo run -p tenure-gen --features test-support --example curved-street -- curved-street.svg
```

## The street junctions

`crates/tenure-gen/examples/street-junctions.rs` describes an invented place where four streets meet. A lane crosses the high street at a slant, a second lane ends part-way along the high street, and a third forks from it at a sharp angle. The high street narrows past the crossing. Strips of lots line the streets and stop short of one another. It validates the place against the High Medieval France ruleset and draws its map as the curved street does:

```
cargo run -p tenure-gen --features test-support --example street-junctions -- street-junctions.svg
```

## The walled town

`crates/tenure-gen/examples/walled-town.rs` describes an invented small town with a wall of no regular shape, partly curved, and a gate for each of its three roads. The road to the east goes on from its gate over a bridge across a river. Strips of lots line the streets inside the wall and the roads outside it, and stop short of the wall and the river. It validates the town against the High Medieval France ruleset and draws its map as the others do:

```
cargo run -p tenure-gen --features test-support --example walled-town -- walled-town.svg
```

## The block lots

`crates/tenure-gen/examples/block-lots.rs` describes an invented quarter of six blocks among curved streets, each cut from one mix: a triangle, a block with a corner turned in, a sliver between two lanes, one deep enough to have open ground in the middle, and two others. It validates the quarter against the High Medieval France ruleset and draws its map as the curved street does:

```
cargo run -p tenure-gen --features test-support --example block-lots -- block-lots.svg
```

## The yard buildings

`crates/tenure-gen/examples/yard-buildings.rs` describes an invented place whose lots have several buildings: cottages behind houses, houses with a wing in the yard, and yards with a barn, a bakehouse and a cottage. There is a strip of them on one side of a curved street. On the other is a block cut from a mix of them, with barns on the open ground in its middle. It validates the place against the High Medieval France ruleset, draws its map as the curved street does, and lists the buildings that their lots had no room for:

```
cargo run -p tenure-gen --features test-support --example yard-buildings -- yard-buildings.svg
```

## The two quarters

`crates/tenure-gen/examples/two-quarters.rs` describes an invented town of twelve blocks: an old quarter of four among bent streets, and beside it a new one of eight on a sloped grid. The high street of the old quarter goes on as the broad street of the new, and one street of the grid goes on to a corner of the old quarter. The old quarter leaves open ground where its lots leave a street, and the new one fills it with gardens. It validates the town against the High Medieval France ruleset, prints what each block was given, and draws its map as the others do:

```
cargo run -p tenure-gen --features test-support --example two-quarters -- two-quarters.svg
```

## The towns checked in

Reference towns are checked in as city directories under `cities/`, each a town of one of the rulesets under `rulesets/`. Their descriptions are in `crates/tenure-gen/src/reference_town/towns/`, and `reference_town::towns::CHECKED_IN` lists them, each with the name of its directory, the name of its ruleset and the number of its dwellings, so that another crate's tests can load one from its files or build it from its description.

A test builds each town and compares it with its directory byte for byte, and fails if a layer file is missing, differs or should not be there. To rewrite the directories after a change to a description or to the builder, run:

```
TENURE_UPDATE_FIXTURES=1 cargo test -p tenure-gen --all-features --test cities
```

Other tests check that each directory loads and saves back with no change, that it validates against its ruleset with no findings, and that the figures below hold. Others check that the town has what its ruleset's rules need. They do not show that a run applies those rules:

- a holding whose tenure is held of a kind of actor, or owes a due that is paid to the superior, has such a superior;
- a due laid by a kind of actor has one with jurisdiction wherever the tenure or the crop it is charged on is found. A due that names no tenure, as a tithe or a champart does, is charged on single holdings, and a [holding](upper-layers.md#holdings) has no field that names its dues, so the check shows only who would lay it;
- an establishment with recipes can get the inputs of one of them, from the land, from an outside market or from a recipe worked in the town;
- each need of each class present has a good that can be had;
- a building, fortification or bridge kept from a fund or a toll has an actor of the kind with jurisdiction over it;
- carts can reach the market hall, the market place and each establishment that takes goods in bulk from every gateway. The [street graph](validation.md#the-street-graph) that validation checks joins streets of every kind, so this check follows only the kinds of street that the ruleset's carts use. An establishment takes goods in bulk if it is a grain shop, or if a worker at one of its recipes uses up more in ten hours than a porter carries at once, not counting water.

To show that validation measures these towns, tests break a copy of each in memory and expect a finding from every tier of [validation](validation.md):

- geometry: `ring-clockwise`, with the ring of a city block reversed;
- topology: `street-graph-disconnected`, with the street from a gateway stopping short of the rest of the streets;
- plausibility: `class-share-unusual`, with every holding that gives a class given the class `destitute`;
- balance: `food-short-of-land` for a town of `high-medieval-france`, with a hundredth of its region's land and at least 2,000 homes, since outside markets can feed a smaller town; and `water-short` for a town of `imperial-rome`, with no water, since outside markets there sell wheat without limit.

### high-medieval-france

The market town of [the High Medieval France sketch](../rulesets/high-medieval-france.md), small: a walled commune under the Crown, with a royal prévôté, a weekly market and its hall, a parish church, a small priory and a hospital. It is generic, with no facts of any real town. Its kind of settlement is `commune`.

- It has 100 dwellings, of one household each. At the start of a [run](run-state.md#filling-a-run), its households average 4 people, servants included. With 8 in the priory and 12 in the hospital, that is about 420 people on the 4 ha inside its wall. Of them, 52 are servants and ploughmen who live with those they work for, and about 196 are burgesses. The ruleset's share of burgesses in a commune, half the people at its midpoint, is out of reach in most runs, even with every adult who can be a burgess made one. Servants and the members of the priory and the hospital count among the people, but are not given the status. The document's own households and persons are the exceptional few.
- It has 98 parcels, 91 buildings, a market place, a cemetery and 30 establishments.
- Two public wells stand in its streets, or one to about 210 people. The commune keeps them, with the wall, its towers and gates, the market hall and the market place, although the lord owns the ground of the market. The town's description sums what upkeep costs each actor against its revenue.
- Its households are in the classes of a market town in the sketch's proportions, and the smallholders, the substantial peasants and some of the labourers work the fields.
- A holding of a lot is that of the household that lives there, unless its owner lets it. A dwelling has a holding of its own where a tenant has it: a room let in an artisan's house, a house let whole or in rooms, or a bed in the lodging house.
- Five villages of 240 households and the town's own fields feed it, through its west and east gates. They grow wheat, rye, oats, peas and beans, barley for ale and grapes for wine, and keep animals on their pasture and pigs in their woods. The town's description sums the grain as the sketch does, with oats, peas and beans as part of the peasants' food. The ruleset's peasants bake their bread from rye and then from wheat, and not from oats, peas or beans. So in a run they eat more of the wheat, and less of it is left for the town, which depends more on grain from outside.
- The lots of the townspeople are held of the lord's manor of the town's fields, and the peasants' land of the manor of their village. The lord of the town holds two of the villages, and another lord the other three. Each village is a parish, though the document cannot say which holdings owe it a tithe. The Crown's jurisdiction is the whole region and the town's gateways.

Its plan is that of a town that was not laid out at one time, with no grid. Market Street, paved and 10 m wide, runs from the West Gate to the East Gate with bends on the way. Church Street leaves it and comes back to it, and the market place and its hall are between the two, with the parish church across Church Street. Water Street, to the south, and Priory Street, to the north, run along the far sides of the blocks beside Market Street, and lanes join them to it at different places and angles. Beyond Priory Street, North Street curves round the farms, the priory and the gardens. The plots of the townspeople are 6 to 10 m wide with a garden behind the house, as in the sketch, and are laid out by [listing them](#blocks-cut-into-listed-lots) for each block. The wall is about 741 m round, with ten towers. It follows the outline of the outer streets, about 5 m behind them, except in the south, where the mill stream is between them. The mill stream comes in under the wall in the south-west, turns the mill below Water Street, passes behind the yard of the tannery and leaves in the south-east.

It has no bridge, no leper house and nothing else outside its wall. Its smallholders are partly in small houses, and none are in back-yard cottages. The sketch's carpenters and masons have no establishments, since the ruleset has no kind for them.

### high-medieval-france-large

The market town of [the High Medieval France sketch](../rulesets/high-medieval-france.md) at the size the sketch gives it. It has the same actors as the small town, with a castle and its garrison, a third lordship, a leper house, a bridge, and homes outside its wall. It is generic, with no facts of any real town.

- It has 700 dwellings, of one household each. At the 4 people an urban household averages, with 12 in the priory, 24 in the hospital, 12 in the leper house and 21 in the garrison, it houses about 2,870 people, of whom about 2,690 are on the 24 ha inside its wall. That is about 111 a hectare, where the sketch has 100 to 200.
- It has 732 parcels, 609 buildings, a market place, a cemetery and 125 establishments.
- Its households are in the classes of a market town in the sketch's proportions. Houses are 46.6% of its buildings and small houses 26.1%, so they are 1.6 and 1.1 points above the least of the ruleset's ranges, 45 to 60% and 25 to 40%. Validation allows about 4 points more at each end for a town of this size.
- Its bakers, butchers, smiths, shoemakers and taverns are as many as the sketch gives for each 1,000 people. It has four roofers and four plasterers. The numbers of its other trades are guesses.
- 42 cottages stand in yards behind houses, let to smallholders, labourers and the destitute, and 12 farms have a barn at the back. That there are 12 barns is a guess.
- Ten public wells stand in its streets, or one to about 290 people, and 142 lots have a well of their own, or 19%, where the sketch has 10 to 30% of houses.
- 42 of its homes are outside the wall: farms, small houses and cottages along the west and north roads, and three yards of tanners and fullers and a few cottages on the lane to the mill. That there are 42 is a guess.
- Every building is in one of the town's five districts, so a [mechanism](mechanisms.md) that a ruleset applies to each district, such as private building, reaches all of its homes. One is the ground inside the wall, which is where the commune has its charter. The others are suburbs: 26 homes on the west road, 10 on the north road, 6 on the lane to the mill, and the leper house beyond the bridge. They are in the jurisdiction of the Crown, the lord and the parish, but not the commune. Where each suburb ends is a guess.
- The bridge is kept from its own toll. In the sketch the lord or the town holds the bridge of a market town, but the ruleset gives the toll of every bridge to the Crown, and the town follows the ruleset. The toll pays for the bridge if some 50 carts cross in a year. The villages beyond the river have winter corn to spare for about 190, which is a guess at the traffic. The town's description sums what upkeep costs each actor against its revenue, with the bridge's against its toll.
- 35 villages of 1,680 households and the town's own fields feed it, through a gateway on each of its four roads. The land for each household is that of the small town's region. The lord of the town holds 14 of the villages, and two other lords 12 and 9. How many villages there are, and how far off, are guesses.

Its old part, north of Great Street, has bent lanes and small blocks round the parish church and the castle. Great Street, paved and 10 m wide, bends from the West Gate to the market place. There it widens to 15 m, with the place, about 0.7 ha, open beside it, and the market hall at the back of the place on Market Row. South of Great Street are straighter streets with deeper blocks, laid out by listing their junctions, and east of the market place is a new quarter on a [sloped grid](#sloped-grids). The houses are given by [quarter](#quarters), and only what is one of a kind is placed by hand. Their plots are 6 to 10 m wide, as the sketch has them in such a town, but for a brewery's of 5.8 m. The streets have more frontage than the homes need, and the rest is gardens. The wall is about 1.9 km round, with a gate on each of the four roads, and is about 5 m behind the outer streets. The river, 18 m wide, is outside it to the south. Its width is a guess. The south road crosses the river by a bridge, and a lane leads along its bank to the mill. The plan is a guess.

The ruleset has no kind of institution for a leper house, so the leper house has the household of a hospital, which takes in and discharges the sick. The sketch gives a town a castle or a prévôté, and this one has both, so that it has a building for its garrison and one for the Crown's officer. Its carpenters and masons have no establishments, since the ruleset has no kind for them.

### imperial-rome

A small self-governing town of Italy about AD 79, of the kind [the Imperial Rome sketch](../rulesets/imperial-rome.md) takes Pompeii as its example of: a grid inside a wall, two main streets that cross from four gates, and a council and magistrates. It is generic, with no building or person of any real town. Its kind of settlement is `other-settlement`.

- It has 100 dwellings, of one household each: 59 of smallholders, 17 of shopkeepers, 13 of labourers, seven of notables and rich traders, and four of the destitute. At the start of a [run](run-state.md#filling-a-run), its households average 4 people, slaves included. With four slaves of the town, that is about 405 people on the 3.4 ha inside its wall. A fifth of them, 81, are slaves, and an eighth, 50, are freed. The seven households of notables and rich traders average about 10 people, of whom about 6 are slaves. The document's own households and persons are the exceptional few: two magistrates, a freedman who deals in grain, and the town's slaves.
- It has 96 parcels, 92 buildings, a forum, three gardens and 19 establishments: two bakeries, three taverns, four weaving shops, a fullery, a shoemaker's shop, a pottery, a smithy, a carpenter's shop, a builder's yard, a grain shop, a shop that deals in salt and salt fish, a bank and a tax office, which farms the market dues and the gate toll. At the start of a run, one post for a baker and two for clerks are empty. The fullery stands beside the palaestra.
- The forum has a temple, a portico and a basilica on the main street, and a market hall, a council house, a hall of the Augustales, a latrine and a shrine behind it. The town also has baths, with a palaestra, and a warehouse.
- Atrium houses stand among houses with shops on the main street. Two insulae let shops, flats and rooms, mostly to labourers, eleven shopkeepers and smallholders rent their houses, and a lodging house by the South Gate lets beds. Another 20 houses belong to the first magistrate, who lets each with a farm to a smallholder. Every other household owns the lot it lives on.
- The 20 households pay no money for these houses, which they hold on a [tenure](ruleset.md#tenures) that no levy is due on, `farm-home-lease`. The third of the harvest that they pay for a farm is taken to cover the house as well. This is a simplification: nothing in a run ties a house to a farm, so a household may have one of the houses and farm other land. That there are 20 is a guess.
- An aqueduct from a spring in the hills feeds a distribution tank inside the North Gate. The tank feeds the baths and a water tower, and the tower feeds three street fountains and two private pipes. With two public wells in the streets, which the town keeps, no house is more than 80 m from water. That takes more fountains to a resident than the sketch gives a larger town. Each atrium house has a well.
- Three villages with 150 households between them, seven farms, an estate and the town's own fields feed it, through a gateway at each gate. The estate is the first magistrate's, and has no households: 22 slaves live on it and do all its work, a number worked out from the labour that its land, animals, quarry and bread need. Smallholders own some of the land and rent some from the magistrates and the grain dealer, for a third of the harvest. The town owns two fifths of the pasture and woods outside the estate and lets them, and smallholders own the rest. The town's 59 households of smallholders work its fields, of which 30 are the first magistrate's tenants. Seven more of the first magistrate's tenants live on their farms outside the town, which are a rural unit of their own, with a garden, and a wood for their fuel. The estate has a quarry of one hectare, which supplies the stone that the upkeep of the town's buildings and works takes. The town's description sums the estate's labour, the grain, the wine, the wool, the stone and the work of its trades.
- Its gateways are of the kind `road-gate`. The ruleset brings migrants from outside the map through them in proportion to the number of its people, about four a year for 405, besides those who come from its villages. It keeps `rome-gate`, with a fixed number of arrivals, for the roads to Rome itself. The slaves it buys can come through a gateway of any kind.
- The emperor is seated outside the map, with jurisdiction over the town and its territory for his taxes on inheritances, manumissions and sales of slaves. Everything else is the municipality's.

It has no tombs, which stood on the roads outside the gates, since every lot lies in the grid and the wall surrounds it. It has no theatre or amphitheatre, which would hold several times its people. Its 14 shops and workshops, beside the bakeries and taverns, are about as many as the demand of the town and its villages supports, though several give less than a living. They would give a tanner too little work, so it has no tannery and buys its leather from outside. It has no butchery, since households prefer other foods to fresh meat, and what is bought for the town's games, by its chest and its two chief magistrates, would give a butcher between half and nine tenths of a living. It has no fish works, since nothing in its region supplies fresh fish. It has no cisterns, since the ruleset has no kind of water for them, and no villa, since the document gives a rural unit no buildings.

### imperial-rome-large

A self-governing country town of Italy about AD 79, at the size [the Imperial Rome sketch](../rulesets/imperial-rome.md) gives its reference town. It has the same actors as the small town. It is generic: neither its plan nor any building or person in it is that of a real town.

- It has 2,140 dwellings, of one household each, in shares of the classes within the sketch's for a country town. At the start of a run, its households average 4 people, slaves included. With 40 slaves of the town, that is about 8,600 people on the 65 ha inside its wall, or 132 a hectare, where the sketch has 120 to 180. A fifth of them, about 1,720, are slaves. The 140 households of notables and rich traders average about 10 people, of whom about 7 are slaves.
- It has 1,315 buildings and a forum: 140 atrium houses, 440 houses with a shop, of which about half are rented, 580 houses of smallholders, 100 insulae, eight lodging houses near the gates and 47 public buildings. They are eight temples, a basilica, a council house, a market hall, a hall of the Augustales, three baths, two palaestrae, four porticoes, three latrines, three warehouses and 20 street shrines. The numbers of the public buildings are guesses.
- It has 368 establishments, among them 30 bakeries and 120 taverns, or 3.5 and 14 for each 1,000 people, where the sketch has about three and over ten. It has 218 others, or 25 for each 1,000, where the sketch has a few dozen. The town's description sets the numbers of weaving shops, tanneries, shoemakers' shops and builders' yards beside what the town and its villages use. The 99 weaving shops can make more than twice the cloth that the town and the slaves of the estates want, and they and the 21 builders' yards are more for each 1,000 people than the ruleset expects. The numbers of the butcheries, grain shops, banks and tax offices are guesses.
- There are ten each of the fulleries, potteries, smithies and carpenters' shops, which is the ruleset's least for a town of 10,000 people and not what demand gives. Demand gives the smiths, potters and carpenters 140 to 180 days of work a year. The ruleset lets a shop work for part of the year: its posts are as many as its output needs, its keeper fills them first, and the hours that the shop doesn't need can be hired out.
- An aqueduct comes in beside the North Gate to a distribution tank. The tank feeds the three baths and twelve water towers, and the towers feed 40 street fountains, or one to about 215 people, and the houses of 40 notables, each from the nearest tower. No house is more than 80 m from a fountain, but for two that rely on a public well. Each atrium house has a well.
- Along six roads are 20 villages of 50 households, 20 estates worked by 1,331 slaves, and six tracts of fields that the town's smallholders work, on 226 square kilometres. Notables own the estates, and let some of the land of the villages and the tracts. The town owns about half of the pasture and woods and lets them, which brings about 222,000 HS a year, and 13 of the estates have a quarry.
- The region grows about 79% of the town's grain, with what the villages and estates eat taken off. The other 358 t a year comes by sea from the Campanian market, for about 161,000 HS, and the region has about 853 t of wine to spare, which would bring about 469,000 HS there. The grain is four shiploads and the wine nine, well within what the gateway passes. The town's description gives the sums, with those of the slaves' work, the cloth, the stone and the trades. The ruleset's rules for wine let its owners send it out.
- The sea lies along the whole southern edge of the map, about 260 m from the wall. It has the harbour's kind of water, since the ruleset has none for the sea. The gateway by sea is a `sea-port`, at the end of the road from the Harbour Gate, beside a basin in the shore with 100 m of harbour works. The sketch supplies the reference town by sea but doesn't describe a shore or a harbour, so both are guesses.
- These numbers are guesses too: how many villages and estates there are and how far away, that the town owns half of the pasture and woods, that about half of the houses with shops are rented, that each of 40 notables' houses has a pipe, and the 50 km of sea that the grain is taken to cross.

Its plan is a guess, from the sketch's account of an irregular old centre with regular blocks beside it. The old town is in the middle, with bent streets round the forum, and a quarter on a [sloped grid](#sloped-grids) is to each side of it, at an angle of about 12° to each other. Forum Street, 9 m wide, runs from the West Gate to the East Gate, with the basilica, the market hall and a temple along it, and Cross Street from the Harbour Gate to the North Gate. The lots are given by [quarter](#quarters), and only the forum is laid out by hand. The ground that the lots leave is gardens, which take much of the side streets and the middle of each block. The wall is about 3.1 km round, with seven gates and 19 towers. It cuts straight across the stepped corners of the grids, and the ground between them and it is open and empty.

The lots of the atrium houses are about 30 m deep and 9.7 to 17.4 m wide, where the sketch has 25 to 40 m by 8 to 15 m. Three in 100 are wider than that and four in 100 are shallower. An insula covers 170 to 300 square metres, less than the 300 to 1,000 that the sketch gives those of Rome and Ostia.

It has no theatre, amphitheatre or tombs, but has room for them. The Theatre Garden, a block of the old town by the South Row, near the Arena Gate, and the Arena Field, in the south-eastern corner, are open public land, and the verges of the roads outside the gates are empty. Like the small town, it has no fish works, cisterns or villas.

## Drawing fixtures

Exercise the [drawing contract](presentation.md) with the loaded place and additional city fixtures for geometry beyond rectangular lots. Use valid anticlockwise structure rings. Test reversed winding only in the isolated generator.

- Put a five-sided house on a setback at a bend, partly hidden by a second house. Check the first piece at the bend, the split shared interval, one unpaved street and one paved. Reverse chunk arrival order. Give a `centre` span hits on both sides. A left entrance must ignore a nearer right wall.
- Compare a two-storey lane limit with an actual three-storey breach. Populate the house and verify identical wall openings and model choice. Check a new design that exceeds its usable capacity.
- Straddle a chunk boundary with a sloping plot, two ranges at different datums and one shared gate. Ruin one range. Check the other range's roof elevation at both detail levels and in the distant mesh, and restoration of courtyard paving. Reorder reusable models, then change the pinned revision. Verify the first preserves the selection and the second restores independent drawing. Check the [shared gate example](presentation.md#shared-gate-example) without assets, including the 51 m² allocation.
- Try a dedicated bridge segment over water and a crossing with an incompatible second anchor. Fail a gate while leaving its route open. Reorder two identical point works with different conditions. Deliver two chunks containing the same paved bridge and both points. Expect one bridge, one paving surface and two separate point works after either chunk unloads.
- Reload a snapshot under the same city key. Compare both material overrides independently with the distant worker offline from the asset package. Replace the palette and check the ancestor tiles. Reject a stale binding.
