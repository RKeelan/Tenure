# Edits

An edit changes the city while it is in use: it adds, changes or removes one feature of [the city document](document.md). This document specifies the edits, how they are checked and what happens to one that is refused. The code is in `crates/tenure-core/src/edit.rs`.

Edits are made to the city in memory. Saving writes the city's files as [the city directory](directory.md#saving) specifies.

## The edits

The edits are those of the street graph, whose layers are `street-nodes` and `street-segments` ([The physical layers](layers.md)):

- `add-street-node` and `add-street-segment` add a feature. Its layer must not have one with its identifier.
- `change-street-node` and `change-street-segment` replace the status, the external reference and the record of a feature that its layer has. The identifier stays, so whatever names the feature still does.
- `remove-street-node` and `remove-street-segment` remove a feature that its layer has.

In JSON an edit is an object. Its key `edit` is one of these names, and `id` is the feature's identifier. A removal has no other keys. An addition or a change also has:

- `status`, one of the statuses of a feature;
- `external`, the external reference, left out if there is none;
- `record`, an object with the fields of the feature's record, as its layer specifies them.

```
{"edit":"add-street-segment","id":"mill-lane","status":"canon","record":{"from":"market-cross","to":"mill-end","kind":"road","width":30}}
```

An unknown key, a missing one, or a value of the wrong type is an error of reading, and no edit is made. As in a layer file, `external` cannot be null, and a null `gate` or `rank` is read as left out.

## Applying a list of edits

Edits are applied as a list, which is accepted or refused as a whole. A refused list leaves the city as it was.

Each edit is made to the city that the edits before it left, so a segment can end at a node that an earlier edit of the list adds. The city is checked once, after the last edit. Between two edits it may have errors that a later one puts right, as when a street is divided by adding a node, ending the street there and adding a second street from it.

To alter a street, change it. A feature that names a street refers to that street and not to whichever one has its identifier. If a list removes a street and adds another with the same identifier, a frontage or an entrance along the first refers to nothing, and the list is refused. The same holds for a node.

An edit cannot be made if it adds a feature its layer already has, or changes, removes or refers to one its layer does not have. The list is then refused, without checking the city.

## The check

A list is refused if the city it leaves has an error that the city did not have before. Errors are the findings of tiers 1 and 2 of [validation](validation.md#tiers), geometry and topology. Those tiers include every rule that loading enforces and an edit can break, so an accepted list leaves a city that can be saved and loaded if the city before it could be. The rules on ruleset keys are checked only when a ruleset is given.

A finding of tier 3 or 4, plausibility or balance, does not refuse a list, whatever its severity.

A city with errors can be edited, since only an added error refuses a list. An error is the same error before and after if it has the same code and the same features, even if its numbers differ, with these exceptions:

- An `unknown-ruleset-key` must have the same message too, since its features do not say which key is unknown.
- A `frontage-off-parcel-edge` is not added if the same span had a `span-beyond-end` before. A span is compared with its parcel's edge only once its street is long enough, so lengthening the street shows an error that was already there.
- `node-without-street` and `street-graph-disconnected` follow the rule below.

### Joining the streets

The two findings of [the street graph](validation.md#the-street-graph) are compared by how many parts the graph is in. The parts counted are those with a node that must be reached. A node of a gate or gateway that no street reaches is a part of its own, in a city with no streets too.

If the list leaves no more parts than there were, neither finding refuses it. So the streets of a town with several gateways can be drawn one at a time, although each street leaves the other gateways to be joined. A list that joins one part and cuts off another leaves as many parts as before, so it is accepted, which can happen only in a graph that is already broken.

If the list leaves more parts, it is refused for the findings of these two codes that the city then has, leaving out a `node-without-street` whose node had no street before. A list that leaves the city without either finding is not refused, such as one that removes a town's last streets.

### What is checked

The check is made of the city before and after the list, by the same code as validation, of these subjects only:

- each street node and street segment in the list, and any feature of another layer with the same identifier;
- each street segment that starts or ends at one of those nodes;
- each gateway at one of those nodes;
- each parcel with frontage, structure with an entrance, and flood tract with a work, on a street segment of either of the first two points;
- each entry of the gazetteer that names one of those street nodes or segments;
- the city as a whole, for the street graph.

No other feature has an error that depends on a street. Nothing is kept between one list and the next.

## A refused list

A refusal says why. In JSON it is an object whose key `reason` is one of:

- `already-exists`: an edit adds a feature that its layer already has.
- `not-found`: an edit changes, removes or refers to a feature that its layer does not have.
- `invalid`: the list adds errors to the city.

The first two have the keys `edit`, the index of the edit in the list, counting from 0; `layer`, the name of the layer; and `id`, the identifier. The last has the key `findings`, a list of every error added, in the format and the order of [validation's findings](validation.md#findings).

```
{"reason":"not-found","edit":1,"layer":"street-nodes","id":"mill-end"}
```

## What a removal leaves behind

A street segment can have frontages and entrances along it, flood tracts can name its works, and the gazetteer can name it. A street node can have segments, a gateway and a name. A removal that leaves something naming the removed feature is refused, with a `dangling-reference` for each feature that names it.

The consequences of a removal belong to the list that makes it. A list that removes a street node also removes the segments that end there, or ends them elsewhere. The parcels, structures, gateways, flood tracts and names of a street have no edits, so a street that one of them names cannot be removed.
