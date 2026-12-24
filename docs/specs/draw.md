# Drawing

`tenure-draw` draws the flat maps of a city as SVG, from the city document alone, without the server or the simulation ([Design](../Design.md), "The shape of the system" and "Modes"). There are two:

- the review sheet, a true-scale drawing of the place with every feature labelled by its identifier, for checking a city document by eye;
- the map, drawn for people reading about the setting.

This document specifies the scale and the page, what each sheet draws and in what order, how features are styled and labelled, what makes the output deterministic, and the `tenure draw` command. The code is in `crates/tenure-draw/src/` and `crates/tenure/src/commands/draw.rs`.

Both sheets draw the physical layers ([The physical layers](layers.md)). The upper layers are not drawn yet.

## Scale and page

A sheet is drawn at a stated scale, 1:N, so that 1 mm on paper is N mm on the ground. N is a whole number from 100 to 1,000,000, and is 1000 unless another is asked for. The SVG's `width` and `height` are given in millimetres and its `viewBox` in decimetres on the ground, so a sheet printed at its own size can be measured with a ruler and the measurement multiplied by N.

The page is laid out in whole millimetres on paper:

- The bounds are the rectangle every physical feature covers, including those a sheet does not draw, so both sheets of a city at one scale cover the same ground. A street is widened by half its width in every direction, since its ends are round. Water and fortifications drawn as lines are widened by half their widths to either side of each segment, since their ends are square. Points, rings and the other lines are taken as they are.
- The map is the bounds divided by N and rounded up to whole millimetres, and no smaller than 120 mm wide, so that the footer fits beneath it, and 40 mm high. The bounds are centred in it, rounded down to the millimetre on the ground. A city with no features is drawn as a map of the least size centred on the origin.
- Around the map is a margin of 10 mm, and below it a footer 25 mm high, so the page is the map's width plus 20 mm across and its height plus 45 mm down.
- A page may be at most 1,000,000 mm, a kilometre, on either side. A city that would need a larger page at the scale asked for is refused, with the size it would need; it can be drawn at a smaller scale. The size is computed in 128-bit integers, so no city overflows it.

The plane's x runs east and y north. SVG's y runs down the page, so a point `(x, y)` of the plane is drawn at `(x, −y)` in the `viewBox`, and north is up.

Lengths that are fixed on paper, such as line widths, type sizes and the radius of a well, are converted to the ground at the sheet's scale and rounded to the nearest millimetre on the ground.

### The footer

Both sheets have the same footer, along the bottom of the map:

- A scale bar at the left. Its length is the longest of 1, 2 and 5 times a power of ten metres that is no longer than 50 mm on paper: 50 m at 1:1000, 100 m at 1:2500. It is divided into alternate black and white parts, four for a length that starts with a 2 and five otherwise, and labelled with 0 at its left end and its length at its right end, in metres below a kilometre and in kilometres from one.
- The scale, as "Scale 1:N", beneath the bar.
- A north arrow 10 mm in from the right of the map.

The review sheet's footer also has a key to the statuses, 70 mm from the left of the map, and the number of overlapping labels beneath the scale, if there are any.

## The review sheet

The review sheet draws every physical feature at its true size, with its status shown, and labels each by its identifier. The page is white with a line round the map. The features are drawn in this order, each layer's features in identifier order except where the list says otherwise:

- districts, outlined in purple;
- terraces, outlined and lightly filled in brown;
- breaklines, as brown lines;
- water: areas filled and edged, and lines at their widths, in the colour of their kind;
- city blocks, filled and outlined;
- parcels, filled and outlined more lightly;
- street segments, each a line at its width with round ends and joins, over a casing 0.3 mm wider on either side, all the casings first, and both in [the order of streets](#the-order-of-streets);
- street nodes, as small dark discs;
- frontages, as green lines along the edge of the street, half its width to the side the span names;
- structures, filled in the colour of their kind and outlined, in [the order of structures](#the-order-of-structures);
- entrances, as green discs on the edge of the street, half its width to the side the position names;
- fortifications: lines at their widths, then areas, then points as discs, so that a tower shows over the wall it stands on and a gate over the wall it stands in;
- points of water, such as wells, as discs, above the cadastre and structures they stand among;
- spot heights, as small brown discs;
- the lines from the labels that are moved to what they label;
- the labels;
- the dots at the ends of those lines;
- the line round the map, and the footer.

A fortification placed on another is drawn at the point its position names along the other's line: a wall's centreline, a tower's edge taken round from its first vertex, or a tower's point. A position, span or placement on a side is moved half the feature's width to that side, and one on the centre is on the line. Distances along a line are Euclidean, from its first vertex, and a distance beyond the end is taken at the end. A fortification placed on one that is itself placed on another, a position or span along a line of no length, and a reference to a feature that is not in the place are not drawn. Static validation reports them.

### Status

A feature's status is shown by the outline of an area and by the colour of its label:

- canon: a solid outline and a black label;
- placeholder: a dashed outline, 1.5 mm on and 0.75 mm off, and an orange label;
- generated: a dotted outline, 0.4 mm on and 0.6 mm off, and a grey label.

Lines drawn at their widths and points show their status only by their labels.

### Labels

Every feature is labelled with its identifier, in 1.8 mm sans-serif type with a white halo, after everything else is drawn, in the order the features were drawn. A terrace's and a spot height's labels add the height in metres, as `church-platform 12.5 m`. The usual place of a label is:

- for a district or a city block, starting just inside the top-left corner of the box that bounds it;
- for a parcel, centred one line above the centre of the box that bounds it, so that it clears the label of a structure on it;
- for any other area, centred on the centre of the box that bounds it;
- for a line, centred on the point halfway along it;
- for a street node, a point of water or a spot height, centred just above its disc;
- for a fortification drawn as a point, centred just below its disc, since a street node through a gate is labelled above.

A label that would be partly outside the map there is moved just within it, and that is its usual place.

Labels are placed so that they don't overlap. A place is free if the label's box and halo there are clear of the labels already placed, and of the discs of the street nodes, spot heights, points of water and fortifications drawn as points.

- Each label whose usual place is free goes there, in the order that the features are drawn.
- Each of the others, in the same order, then goes to the nearest free place within the map, up to 20 mm away on paper. Places are tried at every half line, 1.15 mm apart, in both directions. Of two places equally near, the lower is taken, and then the one on the left.
- A label that is moved and doesn't cover the point it is placed by, such as the centre of a parcel or a well, has a thin line to it, in the colour of the label, that ends there in a dot of radius 0.25 mm. The line of a district or a city block ends at the vertex nearest to the corner where its label usually starts.
- A moved label is kept clear of the ends of other lines if there is a free place that is. The dots are drawn above the labels, so that they show where there is none.
- A label with no free place stays at its usual place, over the others, so that every feature is labelled. The footer gives the number of these, as "Overlapping labels: 12". A larger scale leaves more room.

The box is as high as the type, and 0.6 of that wide for each character. The width is an estimate, since the font is the viewer's own: it is generous for most sans-serif fonts, but labels can still touch in an unusually wide one.

## The map

The map draws the place as a reader would want to see it, without identifiers, statuses or the parts of the document that only matter for checking it. The page is the colour of the ground, with a line round the map. The features are drawn in this order, each layer's features in identifier order except where the list says otherwise:

- terraces, as a slightly darker ground;
- water: areas filled and edged, and lines at their widths;
- city blocks, filled;
- parcels, as fine lines;
- street segments, at their widths with round ends and joins, over casings, in [the order of streets](#the-order-of-streets);
- structures, filled in the colour of their kind and finely outlined, in [the order of structures](#the-order-of-structures);
- fortifications: lines at their widths, then areas, then points;
- points of water;
- the line round the map, and the footer.

The map does not draw districts, breaklines, spot heights, street nodes, frontages or entrances, and has no labels.

## The order of streets

Street segments on water, of the kinds `canal` and `river`, are drawn first, so that a street that crosses a canal lies over it. The rest are drawn after them, from the narrowest to the widest, so that where a narrow street ends on a wide one its round end lies beneath the wide street. The segments on water are ordered by width in the same way, and segments of one width are in identifier order.

## The order of structures

Structures are drawn from the largest footprint to the smallest, so that a building shows on the open ground it stands on. Structures of one area are in identifier order.

## Styles

The kinds of water, fortification, street segment and structure, and street ranks, are ruleset keys that the document stores unresolved. The sheets style them by a small built-in table keyed on the keys' text, in which any key the table does not list takes its kind's default. The ruleset's tileset is to supply these styles. The table:

- Water: `channel`, `leat` and `drain` are mid blue; `pond`, `fishpond` and `lake` pale blue; `well`, `spring`, `fountain` and `cistern` dark blue; anything else, such as `river`, light blue. Areas and points of water are edged in a darker blue.
- Fortifications: `tower` and `bastion` are dark brown; `gate` red; `ditch` and `moat` blue; anything else, such as `wall`, grey-brown.
- Street segments: a segment of kind `canal` or `river` is the colour of a canal; of kind `footpath`, buff; of rank `main` or `high`, yellow; anything else light grey, so that a street of a kind the table does not list still reads as a street. Every segment has a grey-brown casing.
- Open ground, which is any structure of height 0: `market-place` is the colour of sandstone, as paving; `cemetery` and `churchyard` green; anything else a pale yellow-green.
- Other structures: `church`, `cathedral`, `chapel` and `abbey` are deep red-brown; `guildhall`, `hall`, `town-hall` and `market-hall` brown; `house`, `row-house` and `town-house` tan; `shed`, `barn`, `stable` and `store` grey-tan; anything else a light brown.

## Names

The names of streets and places belong to the gazetteer, an upper layer. Until the gazetteer exists, the review sheet labels features by identifier and the map has no labels. When it exists:

- the review sheet keeps its identifiers, which are what an agent or a builder checks against the files, and may add a feature's name beside them;
- the map draws a group of labels last, before the line round the map, with each named feature's name placed as the review sheet places a label, and a street's name along its line;
- the city's own name, if the gazetteer gives one, is written in the footer.

All text is escaped for SVG (`&`, `<`, `>`, `"` and `'`), so names may hold any character.

## Determinism

The same physical layers at the same scale give the same bytes, on every platform:

- Coordinates and lengths are whole millimetres on the ground, written as decimetres with at most two decimals and no trailing zeros, so a coordinate of the document is written as the same whole number, negated for y.
- The only arithmetic that is not on integers is in finding points along lines, for positions, spans and the labels of lines. It uses `f64` addition, subtraction, multiplication, division and square roots, which IEEE 754 rounds correctly, and rounds each point to the nearest millimetre on the ground.
- Features are drawn layer by layer in a fixed order, and within a layer in identifier order, except for [street segments](#the-order-of-streets) and [structures](#the-order-of-structures), which have orders of their own.
- The output holds no time, path or other fact about the run that drew it.

Every element is written on a line of its own, and each layer is drawn in a group whose `id` names it, such as `parcels` or `street-casings`, so a change to the document shows as a change to a few lines.

## The command

```
tenure draw <sheet> <city> --output <file> [--scale <N>]
```

- `<sheet>` is `review-sheet` or `map`.
- `<city>` is the city directory, which is read and loaded as [the city document](document.md) says, and as described under Reading the city.
- `--output`, or `-o`, is the SVG file to write. It is created or replaced.
- `--scale` is N, of the scale 1:N, from 100 to 1,000,000, and 1000 if not given. A scale out of range is an error in the command line, with status 2.

The result names the sheet, the file written, the scale, the page's size in millimetres and the length of the file in bytes:

```
{"sheet":"review-sheet","output":"town.svg","scale":1000,"page":{"width_mm":220,"height_mm":245},"bytes":9876}
```

With `--format text` it is one line, such as `Wrote the review sheet at 1:1000 on a page 220 mm by 245 mm to town.svg`.

Errors are printed on standard error with status 1:

- `invalid-city`: the city directory cannot be read or loaded, or a save of it is unfinished. The message is the loading error, which names the file and line, or names `.tenure/journal`.
- `page-too-large`: the page would be larger than a kilometre on a side at the scale asked for. The message gives the size it would need.
- `write`: the output cannot be written. The message names the file and gives the operating system's reason.

Nothing is written if the command fails.

### Reading the city

Drawing only reads the city directory, so it does not open it through the city directory's lock ([The city directory](directory.md)). The lock would make `tenure draw` fail whenever a server holds the city, and opening would write the directory's state files. Instead it reads the layer files without the lock, and refuses the city if `.tenure/journal` exists, which it checks before and after reading them. From the moment a save commits its journal until it removes it, the layer files are a mix of old and new, and the next opening of the directory finishes the save. A journal's temporary file alone means the layer files were not touched, and does not stop it.

A save that commits and finishes entirely while the files are being read is not detected, so a city saved by a server at that moment can still be read as a mix of old and new files; only the lock would prevent that. The queries read a city in the same way.
