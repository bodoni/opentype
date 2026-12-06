# Writing for subsetting and incremental font transfer

## Goal

Write every table that a subsetter or an encoder of incremental font transfer
(IFT) with table-keyed patches has to produce, at most at the size of the
original tables, and deterministically, so that patches between font states
stay small.

## Status

Serialization via an object graph in `bytewise` is complete for the tables
built from linked subtables:

- `GSUB`, `GPOS`, and `GDEF`, including contextual lookups, are written via the
  graph, with identical subtables shared across each table.
- `COLR` is written via a hand-written graph, including the clip list, with
  paints shared by their original offsets.
- `cmap` is written via the graph, with identical encodings shared. Format 14
  stays a single object written by hand, since its length covers the sequence
  tables it refers to.
- `name` is written with its strings stored once each, also within longer ones.
- `kern` and the table directory are written from flat tables.
- The module `offset` with `arrange` is gone.

Sizes in bytes of tables written after reading, against the original ones:

| Font                 | `GPOS`        | `GSUB`        | `COLR`            |
| -------------------- | ------------- | ------------- | ----------------- |
| Adobe VF Prototype   | 45236 / 45236 | 1160 / 1160   |                   |
| Crimson Text         | 10388 / 10388 | 1858 / 1858   |                   |
| Gingham              | 2438 / 2438   | 68 / 68       |                   |
| Kalnia Glaze         | 15622 / 15622 | 1018 / 1018   | 30172 / 30172     |
| Kaushan Script       | 24060 / 24236 | 472 / 494     |                   |
| Londrina Solid       | 11412 / 11920 | 12 / 10       |                   |
| Noto Color Emoji     |               | 28894 / 28894 | 1078260 / 1078260 |
| Noto Serif Bengali   | 62682 / 62682 | 11356 / 11356 |                   |
| Open Sans            | 42 / 56       | 818 / 966     |                   |
| Source Serif Pro     | 24308 / 24440 | 2344 / 2762   |                   |

`GDEF` is written at its original size for all fonts. The `GSUB` of Londrina
Solid has null lists, which are read as empty ones with
`ignore-incomplete-directories` and written as such. The `name` tables of all
fixtures are written at most at their original sizes, for instance 1389 bytes
against 1518 for Open Sans.

The changes are in `bytewise` 0.8.1 (published), `postscript` 0.25.0,
`truetype` 0.54.0, and `opentype` 0.45.0 (unpublished).

## Glyph identifiers

According to the specification of IFT, table-keyed patches (6.2) say nothing
about glyph identifiers, so an encoder using only them can renumber glyphs as
a regular subsetter does. Glyph-keyed patches (6.3) refer to the existing glyph
indices, and, when both kinds are used, table-keyed patches must not change the
assignment of glyphs to identifiers (7.1, not normative). In addition, a font
should not contain table-keyed patches modifying `glyf` or `loca` if they are
transformed as in WOFF2 (5.1).

The goal is to support both. Encodings mixing both kinds of patches keep glyph
identifiers. Encodings with table-keyed patches alone renumber glyphs, so that
the initial font is a true subset without placeholder entries for the glyphs
left out, which is smaller for fonts with many glyphs, such as CJK ones. Every
table indexed by glyph or referring to glyphs then has to be rewritten rather
than copied.

## Steps

1. Verify that writing is deterministic: writing the same table repeatedly and
   across builds gives the same bytes. Done in `tests/write.rs`, which reads
   `GSUB`, `GPOS`, `GDEF`, `COLR`, `cmap`, and `name` of every fixture four
   times on separate threads and checks that the written bytes are identical.
   The graph orders objects by distance and then by the order of closing, and
   its only hash map, keyed by a digest with fixed keys, is used for lookups
   alone, as is the one in `name`, so no output depends on the order of hash
   maps.
2. Measure the time of writing `GSUB`, `GPOS`, and `COLR`, which an encoder
   does once per subset. Done in `benches`, which read and write the tables of
   fixtures in memory. Writing takes from 3 to 10 times as long as reading:

   | Table  | Font               | Reading  | Writing  |
   | ------ | ------------------ | -------- | -------- |
   | `COLR` | Kalnia Glaze       | 0.14 ms  | 0.76 ms  |
   | `COLR` | Noto Color Emoji   | 13.3 ms  | 47.0 ms  |
   | `GPOS` | Adobe VF Prototype | 0.63 ms  | 1.74 ms  |
   | `GPOS` | Source Serif Pro   | 0.57 ms  | 0.14 ms  |
   | `GSUB` | Noto Color Emoji   | 0.06 ms  | 0.60 ms  |
   | `GSUB` | Source Serif Pro   | 0.006 ms | 0.04 ms  |

   Only `COLR` of Noto Color Emoji is in the range where many subsets add up
   to seconds, which is to be revisited if an encoder finds it too slow. A
   profile of it points at the ordering in `bytewise`, which builds a list of
   members for each of its 92088 objects even without attachments; at hashing
   objects with SipHash and keeping a vector per hash when closing them; at
   the B-tree maps keyed by paint offsets in `COLR`; and at small tables
   written on their own, each building a graph of one object.
3. Test overflow resolution on a table whose 16-bit offsets overflow even with
   sharing, such as an artificial `GPOS` with many large subtables, since a
   subset can be laid out differently from the original and overflow where the
   original does not. Done. Attaching subtables to their lookups resolves a
   `GPOS` of 80 KB with four lookups, but not one of 144 KB with eight, whose
   lookups cannot all be reached from the lookup list. `bytewise` 0.8.2 reports
   such offsets via `error::Overflow`, upon which `GSUB` and `GPOS` are written
   again with the last lookups turned into extensions, doubling their number
   until the table fits. Both cases are tested for `GSUB` and `GPOS`.
4. Model `GDEF` (versions 1.0, 1.2, and 1.3) and the directory of `GSUB` and
   `GPOS` (versions 1.0 and 1.1) as enumerations of complete tables, following
   the rule that multiple versions are always an enumeration, so that the
   breaking change ships in the same release. Done, with accessors such as
   `scripts`, `features`, and `lookups` (and their mutable counterparts) on
   the enumerations, and with versions named `Version1_0`, `Version1_2`, and so
   on, since they share their major version.
5. Renumber glyphs, given a mapping from the identifiers kept to new ones:
   - `glyf` and `loca` in `truetype`, rewriting the glyph identifiers of
     components in composite glyphs;
   - `hmtx` and `hhea`, reordering metrics and minimizing `numberOfHMetrics`;
   - `maxp` and `OS/2`, which only need writing enabled, including the
     embedding flags of the latter, with `numGlyphs` and the ranges of
     characters updated;
   - `post` of version 2, reordering glyph names;
   - `gvar` and `CFF`, reordering the data of glyphs;
   - `cmap`, `GSUB`, `GPOS`, `GDEF`, `kern`, and `COLR`, remapping the glyph
     identifiers they refer to, including coverages and class definitions, which
     have to be rebuilt since their order follows the identifiers. Done for all
     six via `Mapping`, which keeps or renumbers glyphs in their order, and
     `Remap`, which prunes and remaps at once, both in `truetype::glyph` next to
     `ID`, re-exported as `GlyphID`. `cmap` rebuilds formats 4, 12, and 14 and
     adjusts 0 and 6 in place; `kern` filters the pairs of format 0 and keeps
     other formats only if identifiers are kept; `COLR` drops the base glyphs,
     glyph paints, and clips of dropped glyphs, keeps the layers of the base
     glyphs kept, and renumbers the glyphs of layers and paints, whereas its
     layer list and the paints reachable only from it are kept. In `GSUB`,
     `GPOS`, and `GDEF`, class definitions extend over the glyphs not kept, and
     the classes of no glyph kept are dropped from pair adjustments and contexts
     in format 2 together with their records and rules. Pruning to the closure
     of printable ASCII takes `GPOS` of Noto Serif Bengali from 62682 to 4056
     bytes, that of Source Serif Pro from 24308 to 14568, and `GSUB` of Noto
     Serif Bengali from 11356 to 818. The item variation store of `GDEF` is
     pruned to the delta sets that `GDEF` and `GPOS` still refer to via
     `GlyphDefinition::prune_variations`, which renumbers their references,
     taking `GDEF` of Noto Serif Bengali from 24610 to 252 bytes.
6. Update `webtype`, `font`, and `inctype` to `bytewise` and the changed
   interfaces: `offsets.version`, `record.encoding`, typed offsets in layout
   tables, the enumeration of `CPAL`, and counts prefixed with what they count.
   Done against `bytewise` 0.8.2, `truetype` 0.54, and `opentype` 0.46, with
   `font` relying on the accessors of directories and treating null class
   definitions in chained contexts as empty.

## Not needed for subsetting

- Writing `CPAL` and `fvar`, which are copied. Writing `CPAL` via `table!`
  would need `#[count]` on offsets to arrays in `bytewise`.
- Sharing identical sequence tables among the selectors of `cmap` format 14,
  which is rare and small.
- Positions of objects from `build`, unless patches have to refer to them,
  which table-keyed patches do not, since they replace whole tables.

## Risks

- Writing time may matter for an encoder producing many subsets.
- Cyclic paints in `COLR` are rejected on writing, which the specification
  forbids anyway.
- Overflow resolution is tested on artificial tables only, and turning lookups
  into extensions copies subtables shared across them, as HarfBuzz does.
