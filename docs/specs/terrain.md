# Terrain

Terrain is authored as terraces, spot heights and breaklines. The game bakes it into a height grid with 4 m cells, in integer arithmetic, so the same terrain always bakes to the same grid on every platform. A scenario map can supply a height image in place of authored terrain. This document specifies the authored inputs, the grid, the bake and the height image exactly enough to reimplement them. The code is in `crates/tenure-core/src/height_grid.rs` and `crates/tenure-core/src/layers/terrain.rs`.

## Units

Positions are whole decimetres on the city's plane, with x east and y north, like every other coordinate in the city document.

Heights are whole centimetres in an `i32`, and every height, authored or baked, lies within 1,000,000 cm (10 km) of zero. Decimetres would be too coarse: a street graded at 1 in 200 to drain falls 2 cm across a 4 m cell, and at decimetre resolution most cells along it would come out level, so water would have no direction to run. Centimetres resolve a fall of 1 in 400 between neighbouring cells. Ten kilometres either way covers the absolute elevation of any settlement on Earth, with ample room for relief of a few hundred metres.

## Authored terrain

- A spot height is a point and the height of the ground there.
- A breakline is a polyline of two or more vertices, each with a height. The ground follows the line, varying linearly along each segment, and no interpolation reaches across it, so the slope of the ground can change abruptly there. Ridges, valley floors, riverbanks, and the tops and feet of banks are breaklines. A breakline whose last vertex is its first is closed.
- A terrace is a level platform: a simple polygon, in either winding, and a height. The ground inside the polygon is flat at that height, and the polygon's edge is a breakline at that height.

The inputs carry no identifiers or status of their own; the city document's terrain layers wrap them as features ([The physical layers](layers.md)). Errors name a feature by its kind and its index among the features of that kind, and the terrain layers name it by its identifier instead.

The ground does not step. A wall, cliff or terrace face is authored as two breaklines close together, one along the top at the upper height and one along the foot at the lower, which at 4 m cells gives a step between neighbouring cells. Terraces do not nest. A lower platform with a higher one standing on it is a closed breakline around the lower platform's edge and another around the foot of the upper platform's face, both at the lower height, with the upper platform a terrace: the ground between the two closed breaklines is flat because every vertex around it is at the same height.

## The plane

No document says how large the city's plane is. It is worked out from the features when a run starts, and is then fixed for the whole run, whatever is built or removed. The code is in `crates/tenure-core/src/plane.rs`.

- The bounds of the city are the box around every point that a physical feature gives: the vertices of rings, lines and terrain, points, street nodes, and the works on parcels. The width of a line does not count, and a fortification that is placed on another has no point. The bounds are rounded outwards to whole multiples of 40 dm. A city with no features has bounds with no area, at (0, 0).
- The plane goes 250 cells, or 1 km, beyond the bounds on each side, for what is built later.
- If the plane would then have more than 4,096 cells across from west to east, or from south to north, the margin on both of those sides is the largest number of whole cells with which it has not.
- A side that would go past the coordinate limit ends at the last multiple of 40 dm within it.

A city whose bounds have more than 4,096 cells on a side, or reach past the last multiple of 40 dm within the limit, has no plane, and a run cannot start in it. A run can start in a city without terrain, and its ground is level at a height of 0.

A street may be built beyond the plane. The ground there has the height of the nearest cell.

## The grid

The grid covers the plane from its south-west corner in square cells of 40 dm.

- The origin is the plane's south-west corner. There are `ceil(width / 40)` columns and `ceil(height / 40)` rows, so a plane that is not a whole number of cells across is rounded up, and the grid's extent, from the origin to `origin + 40 × (columns, rows)`, reaches past the plane's north and east edges.
- Cell `(column, row)` covers the half-open square from `origin + 40 × (column, row)` to `origin + 40 × (column + 1, row + 1)`. Row 0 is the southernmost and column 0 the westernmost.
- Each cell's height is the height of the ground at its centre, `origin + 40 × (column, row) + (20, 20)`, which is a whole number of decimetres.
- A plane must have positive width and height, at most 4,096 cells on a side (16.4 km), and an extent within the geometry module's coordinate limit.

In memory the grid is a `Vec<i32>` of heights by row from the south, west to east within a row: 4 bytes a cell. A plane 10 km on a side has 2,500 × 2,500 = 6.25 million cells, which take 25 MB of the 96 MB allotted to grids and terrain. Sixteen-bit heights would halve that but would need either a range of only 327 m in centimetres or a per-city offset; the saving is not needed yet.

## Baking

Baking triangulates the terrain by the constrained Delaunay triangulation and interpolates linearly within each triangle. This is the standard way to build a surface from survey points and breaklines. It reproduces planes exactly, keeps terraces flat and honours breaklines by construction, depends only on the terrain and not on the order of its features, and can be computed exactly in integers.

### Validation

Before baking, the terrain is checked, and the first failure, in this order, is reported, unless the bake [runs out of steps](#cost) first:

- There is at least one feature.
- Each feature in turn, terraces first, then spot heights, then breaklines, each kind in index order, passes these checks:
    - Each of its vertices, in order, lies in the plane, edges included, and its height is within the limit.
    - A terrace's ring is a simple polygon of at least three vertices, as the geometry module's ring check defines it, except that a clockwise ring is accepted.
    - A breakline has at least two vertices and no two consecutive vertices at the same point.
- Vertices at the same point have the same height. Vertices at one point merge into one.
- No vertex lies on a breakline segment or terrace edge other than at the segment's ends. Two segments that overlap along a stretch fail this check, since an end of one lies inside the other.
- No two breakline segments or terrace edges cross at a point inside both.
- No vertex lies strictly inside a terrace.

Segments are compared by their ends, so the same segment in two features, such as a breakline along a terrace edge, is one segment.

### Vertices, constraints and the hull

The vertices are the distinct points of every spot height, breakline vertex and terrace vertex, each with its height. The constraints are the distinct breakline segments and terrace edges.

The hull is the convex hull of the vertices: a convex polygon, or a segment if they are collinear, or a single point if there is one. Its boundary is divided at every vertex that lies on it, and each piece between consecutive vertices is also a constraint, so that what lies outside the hull cannot change the triangulation inside it.

### Edge points

The extent of the grid usually reaches beyond the hull. To cover it, the triangulation also has edge points on the boundary of the extent:

- its four corners;
- on the south and north sides, the points whose x is the origin's plus a positive multiple of 2,560 dm (256 m, 64 cells) and less than the east side's;
- on the west and east sides, likewise in y.

An edge point at the same place as a vertex is that vertex. An edge point on the hull's boundary is left out. Every other edge point gets the height of the nearest point to it on the hull's boundary, which is unique because the hull is convex:

- If the hull is a single point, its height.
- Otherwise, for the nearest piece, from `a` to `b` with heights `ha` and `hb`, let `L = |b − a|²` and `t = (p − a) · (b − a)`. If `t ≤ 0` the height is `ha`, if `t ≥ L` it is `hb`, and otherwise it is `ha·L + t·(hb − ha)` divided by `L` and rounded as below. Which piece is nearest is decided by exact squared distance; where two pieces are equally near they share the nearest point and give the same height.

So beyond the hull the ground levels out towards the heights at the hull's edge rather than continuing its slopes, which on a plane much larger than the city could otherwise run far above or below anything authored.

### The triangulation

The triangulation is the constrained Delaunay triangulation of the vertices and the edge points that are kept, with the constraints. Its outer boundary is the extent of the grid. Every constraint is an edge, since validation leaves no vertex inside a constraint, and every other edge is locally Delaunay: for an edge `uv` between triangles `uvp` and `vuq`, `q` does not lie inside the circle through `u`, `v` and `p`.

Whether `d` lies inside the circle through the counter-clockwise triangle `a`, `b`, `c` is decided exactly. With each point's coordinates taken relative to `d`, so that `a' = a − d` and so on, and `|a'|² = a'x² + a'y²`, the determinant

```
|a'|² (b'x c'y − c'x b'y) + |b'|² (c'x a'y − a'x c'y) + |c'|² (a'x b'y − b'x a'y)
```

is positive when `d` is inside, negative when outside, and zero when the four points are cocircular. Each term is below 2<sup>103</sup> within the coordinate limit, so the sum is exact in 128-bit integers.

Cocircular points are common in authored terrain, since the corners of any rectangle are cocircular, and an unresolved tie would leave the triangulation to the order of insertion. Ties are resolved by symbolic perturbation. Lift each point `p` to the paraboloid at height `|p|²`, then raise it by a symbolic amount that is larger the earlier the point comes in order of x and then y, each amount infinitely larger than the next; `d` is inside when its lifted point lies below the plane through the other three. When the determinant is zero, the earliest of the four points decides:

- if it is `d`, then `d` is outside;
- if it is `a`, then `d` is inside exactly when `d` is strictly to the left of the directed line from `b` to `c`;
- if it is `b`, exactly when `d` is strictly to the left of the line from `c` to `a`;
- if it is `c`, exactly when `d` is strictly to the left of the line from `a` to `b`.

No three distinct cocircular points are collinear, so this always decides. For four cocircular points in convex position it chooses the diagonal that does not touch the earliest of them. With the perturbation no four lifted points are coplanar, so the constrained Delaunay triangulation is unique, and any algorithm that computes it exactly yields the same triangles. Tenure inserts the points incrementally with Lawson's flips, inserts each constraint by Sloan's flipping, and finishes with a pass that flips every edge that is neither constrained nor locally Delaunay.

### Interpolation

A cell's centre `p` lies in at least one triangle, edges included. For the triangle with counter-clockwise corners `a`, `b`, `c` and heights `ha`, `hb`, `hc`, let `cross(o, u, v) = (u − o) × (v − o)`, and

- `D = cross(a, b, c)`, which is positive;
- `wa = cross(b, c, p)`, `wb = cross(c, a, p)` and `wc = cross(a, b, p)`, each at least zero;
- `N = ha·wa + hb·wb + hc·wc`.

The exact height is `N / D`, and the cell's height is that rounded to the nearest centimetre with halves rounded up: `floor((2N + D) / (2D))`, with floor division. The arithmetic is exact in 128-bit integers. A centre on an edge shared by two triangles gets the same exact value, and so the same height, from either.

Inside a terrace every triangle has all three corners on the terrace's ring, so the ground there is exactly the terrace's height. Three spot heights on a plane bake to that plane, to the nearest centimetre, inside their triangle.

### What this interpolation gives up

The surface is continuous but its slope changes at every edge of the triangulation, not only at breaklines. Where spot heights are sparse the ground is a few large flat facets with creases between them, and there is no curvature: a rounded hill needs enough spot heights or contour-like breaklines to look round. Smoothing schemes such as natural-neighbour or spline interpolation avoid the facets, but they are much harder to specify exactly in integers, and they blur the terraces and breaklines that authored city terrain is mostly made of.

### Cost

Triangulating takes time roughly in proportion to the number of vertices and constraint segments, and the bake then visits each cell once, solving for the run of cells in each row of a triangle and stepping the numerator along it. A 10 km plane with tens of thousands of spot heights bakes in well under a second in a release build.

Terrain can be made that takes far longer, since at worst each edge is compared with every other, and each constraint crosses most of the triangles. Tenure therefore counts the steps of a bake and refuses terrain that takes more than 100,000,000. A step is a comparison of an edge or a vertex with an edge or a place in the spatial index, a triangle walked through or turned past, an edge examined for a flip, or a row of cells in a triangle. The count is the same on every platform and for the features in any order.

This is a limit of the implementation, and not of the interpolation: another that meets this specification may count otherwise. Whatever changes the terrain of a city has to refuse a change that takes it past the limit, as it does one that breaks a rule of [validation](#validation), so that the city can be loaded again.

## The height image

A scenario map can supply the grid as a PNG image instead of authored terrain, with a height scale given alongside it.

- The image is greyscale without alpha, with 16 bits a sample. Interlaced images are accepted. Gamma, significant-bit and other ancillary chunks are ignored: the sample values are read as they are stored.
- It has one pixel for each cell: its width is the grid's columns and its height the grid's rows. Pixel `(x, y)`, with `y` counted down from the top, is cell `(x, rows − 1 − y)`, so the top row of pixels is the northernmost row of cells.
- The scale is an offset and a step, in centimetres. Grey level `v` is the height `offset + v × step`. The step must be positive, and the heights of levels 0 and 65,535 must both be within the limit. A step of 1 cm spans 655 m; a step of 5 cm spans 3.3 km.

The image is rejected if it cannot be decoded, is not greyscale without alpha, does not have 16-bit samples, or is not the grid's size. The checks are made in the order: the plane, the step, the range of the scale, decoding the header, the colour type, the bit depth, the size, and decoding the pixels.

## Errors

Baking reports:

- that the plane is empty, too large, or beyond the coordinate limit;
- that there is no terrain;
- that the terrain is too complex, which is that the bake would take more [steps](#cost) than it may;
- a vertex outside the plane;
- a height beyond the limit;
- a terrace whose ring is not a simple polygon, with the ring check's reason;
- a breakline with fewer than two vertices, or a repeated consecutive vertex;
- two features giving different heights at one point, naming the lesser feature first;
- a vertex on a segment between its ends, naming the lesser feature with that vertex and the feature with the segment;
- two crossing segments, naming the features of the lesser and the greater segment, where segments are ordered by their lesser end and then their greater;
- a vertex strictly inside a terrace.

Features are ordered terraces, then spot heights, then breaklines, each by index. Reading a height image reports the plane errors above, a step that is not positive, a scale that reaches beyond the limit, an image that cannot be decoded, one that is not greyscale, one without 16-bit samples, and one of the wrong size, with the sizes expected and found.
