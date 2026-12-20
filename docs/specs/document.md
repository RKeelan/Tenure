# The city document

A city is a directory of text files, readable, editable and comparable in git ([Design](../Design.md), "The city document"). The document is made of layers, each a collection of features of one kind with a fixed schema. This document specifies the frame every layer shares: the envelope every feature has, the rules for identifiers, where each feature is stored, the scheme that names generated features, the exact form of each line, and how the files are read and loaded into the place. Each layer's own fields are specified with the layer. The code is in `crates/tenure-core/src/document.rs` and `crates/tenure-core/src/document/`.

A city block here is a block of the cadastre: the land enclosed by streets, divided into parcels. The storage blocks of the place's tables are a different thing and do not appear in the document.

## Features

Every feature has an envelope and a record. The envelope is the same in every layer:

- `id`: the feature's identifier.
- `status`: `canon`, `placeholder` or `generated`. A canon feature is authored and true of the setting. A placeholder is authored to stand in until something better is known. A generated feature was made by `tenure-gen`.
- `external`: optional. A reference to something outside the game, such as a floor plan file or a row in the setting's own tables. The game stores it and reports it but does not interpret it. It is any non-empty string.

The record is the rest of the feature, with the fields of its layer. A layer's record uses none of the envelope's keys, `id`, `layer`, `status` and `external`, and has no fields beyond its schema: an unknown field is an error, not something to carry along.

## Identifiers

An identifier is kebab-case:

- one or more segments joined by single hyphens, where each segment is one or more lowercase ASCII letters and digits;
- at most 128 bytes;
- not `aux`, `con`, `nul`, `prn`, or `com` or `lpt` followed by one digit. Windows reserves these names for devices, whatever the extension, and a city block's identifier names a file.

So `forum`, `house-17` and `17-rue-saint-denis` are identifiers, and `House`, `rue_st`, `-forum`, `rue--st` and `café` are not.

An identifier is unique across the whole document, not only within its layer, and is never reused, even after its feature is removed. A field that refers to another feature holds that feature's identifier, and since a feature refers only to its own layer and the layers beneath it, the field's schema says which layer it refers to.

Identifiers are ordered by their bytes. For the characters an identifier may contain, that is `-`, then `0` to `9`, then `a` to `z`, so `house` < `house-10` < `house-9` < `house-a` < `house0`. The order does not read numbers as numbers.

A feature of the document is keyed for random draws by the stable hash of its identifier (`random::text_key`).

For drawing, qualify the identifier by the [persistent city key](presentation.md#city-and-site-records). The city key and site reservations are design data. Neither is inferred from an external reference.

## Generated identifiers

A generated feature's identifier is derived from three things: its scope, which for a feature inside a city block is the city block; the scope's generation; and an index. It is

```
<scope>-g<generation>-<index>
```

with the generation and the index in decimal without leading zeros. The generation counts from 1 and the index from 0, and both fit in 32 bits unsigned. The 5th feature made by the 3rd generation of the city block `rue-saint-denis-4` is `rue-saint-denis-4-g3-4`.

An identifier has the generated form if its last two segments are `g` followed by a number from 1 and a number from 0, written as above, and the segments before them form an identifier, the scope. So `con-g1-0` is an identifier but does not have the generated form, since its scope would be a reserved name, and every scope, whether read from an identifier or given to make one, is an identifier and can name a file. The scope, generation and index are recovered by taking those two segments off the end, so distinct scopes, generations or indices always give distinct identifiers, even when a scope itself has the generated form.

The scope stores its generation counter, the number of its latest generation, which is 0 until it is first generated. Generating it again sets the counter to one more and numbers the new features from 0, in one sequence across every layer the generation makes. A generation therefore never makes an identifier an earlier one made, and regenerating a city block never reuses an identifier. The generator assigns indices in an order that depends only on its inputs, so the same inputs always give the same identifiers.

Every generated feature has an identifier of the generated form. An authored feature may have one too: a generated feature that a builder adopts and edits moves to the authored files with its status changed and its identifier kept, so that what refers to it still does. Authors should not otherwise write identifiers of the generated form, since a later generation could make the same one, and two features with one identifier are an error.

## Files

Each layer has a name, which follows the rules of an identifier. A city directory holds its layer files in three places:

```
<root>/
  authored/<layer>.jsonl
  generated/<layer>.jsonl
  generated/blocks/<city block>.jsonl
```

- `authored/<layer>.jsonl` holds the layer's canon and placeholder features.
- `generated/<layer>.jsonl` holds the generated features of a layer whose features do not lie inside city blocks.
- `generated/blocks/<city block>.jsonl` holds every generated feature of the city block, of every layer whose features lie inside city blocks. Each line of it also has a `layer` key giving the feature's layer, and each identifier in it has the generated form with that city block as its scope. Whether the city block exists is checked by the cadastre.

A feature is stored in exactly one of these files, which its status, its layer and its identifier decide. A file of authored features holds no generated feature, and a file of generated features holds only generated ones.

A layer with no file has no features of that kind. A file with no features is not written; saving the document gives the full set of layer files, and any layer file of the directory not in the set is removed. So regenerating a city block rewrites its one file, and clearing it removes the file.

Only files whose names end in `.jsonl` in these three directories are read. Other files there, other directories and the rest of the city directory are left alone, so temporary files written beside layer files while saving must not end in `.jsonl`. [The city directory](directory.md) specifies how saving writes the files. A `.jsonl` file whose name is not a layer of the document, or, in `generated/blocks`, not an identifier, is an error, as is a file for a layer inside city blocks in `generated` itself.

Paths in errors and in the code are relative to the city directory, with `/` between their parts.

## Lines

A layer file is UTF-8 JSON Lines: one feature to a line, each line a JSON object. Within each file the lines are in strictly ascending order of identifier.

### The canonical form

Saving writes every file in one canonical form, so that the same document always gives the same bytes and a change to one feature is a change to one line:

- Each line is one JSON object with no whitespace outside strings, ending in one line feed (`0x0A`). The file ends with the last line's line feed. There is no byte order mark and no blank line.
- The keys come in this order: `id`; `layer`, in a city block's file only; `status`; `external`, if the feature has one; then the record's fields in the order the layer's schema declares them. A record field whose value is its default may be omitted, as the layer's schema says.
- Strings are written as serde_json writes them: `"` and `\` are escaped as `\"` and `\\`; backspace, form feed, line feed, carriage return and tab as `\b`, `\f`, `\n`, `\r` and `\t`; every other character below U+0020 as `\u00XX` with lowercase hexadecimal digits. Every other character, including `/`, DEL and all non-ASCII characters, is written as itself in UTF-8.
- Numbers are integers in decimal, with a leading `-` if negative and no leading zeros or `+`. Records hold no floating-point numbers.

```
{"id":"guildhall","status":"canon","external":"plans/guildhall.pdf","city_block":"market-1","area":900}
{"id":"market-1-g2-0","layer":"parcels","status":"generated","city_block":"market-1","area":200}
```

A file in the canonical form reads and saves back to the same bytes.

### What reading accepts

Reading accepts any JSON object on a line: whitespace between tokens, keys in any order, escapes that need not be escapes, and a carriage return before the line feed. The last line need not end in a line feed. Saving writes such a file back in the canonical form. Reading rejects:

- text that is not UTF-8;
- a blank line;
- a line that is not one JSON object, or an object with a key twice;
- a missing `id` or `status`, or an `id`, `layer`, `status` or `external` that is not a string;
- an identifier that breaks a rule, a status other than the three, or an empty `external`;
- a feature in a file where it does not belong, as described under Files;
- an identifier that does not sort after the one on the line before.

## Loading

Loading reads every layer file, in order of path, each from its first line, and reports the first error it finds. When every file has been read it checks that no identifier is used twice anywhere in the document. Then each layer, from the bottom, types its records, which reports the first feature whose fields do not match the layer's schema, and builds its table.

A layer's table in the place is keyed by identifier, with the envelope's status and external reference in columns beside the layer's own. The layer's authored and generated features are inserted together in identifier order, so their rows occupy slots in identifier order and the table needs no reordering on load. Building a row from a record resolves each reference to another feature into a handle. A reference to a layer beneath resolves through that layer's table, which is already built. A reference within the layer, to a feature before or after it in identifier order, resolves to the handle that feature will have: rows are inserted in identifier order into a new table, so the feature at position n, counting from 0, takes slot n at the first generation, and the handle is known from the sorted identifiers before the table exists. A reference that does not resolve is an error naming the feature that makes it.

Saving reverses this: each row becomes a feature again, with its references written as identifiers, and every feature goes to the file where it belongs, sorted by identifier.

## Errors

Every error names where it is: a file and a line, as `authored/streets.jsonl line 4`, and an identifier where one is involved.

Reading reports:

- a file or directory that cannot be read, or a city directory that does not exist;
- a file that is not where a layer file belongs, that names a layer the document does not have, or that is a city block's file named by something other than an identifier;
- a line that reading rejects, with the reason;
- two features with one identifier, in one file or in two, naming both lines;
- a record whose fields do not match its layer's schema, with serde_json's message;
- a reference that does not resolve, or any other failure to build a feature's row, naming the feature.

Saving reports two features with one identifier, a generated feature without an identifier of the generated form, an empty external reference, and a record that does not serialise to a JSON object, has a field named like a key of the envelope, or has a field twice. So every line saving writes has an envelope that reading accepts.
