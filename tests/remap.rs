use std::collections::BTreeSet;
use std::io::Cursor;
use std::path::PathBuf;

use opentype::layout::context::{ChainedRecord, Record as Context};
use opentype::layout::correction::{self, Visit};
use opentype::layout::{Class, Directory};
use opentype::tables::glyph::definition::Table as Definition;
use opentype::tables::glyph::positioning::{Type as Positioning, adjustment};
use opentype::tables::glyph::substitution::Type as Substitution;
use opentype::tables::{ColorGlyphs, GlyphDefinition, GlyphPositioning, GlyphSubstitution};
use opentype::truetype::GlyphID;
use opentype::truetype::glyph::{Mapping, Remap};
use opentype::truetype::tables::CharacterMapping;
use opentype::value::{Read, Write};
use opentype::{File, Table};

macro_rules! ok(($result:expr) => ($result.unwrap()));

// A delta set with the regions it applies to and the size of its deltas.
type Deltas = (Vec<u16>, u16, Vec<u8>);

// Glyphs of a table paired with the identifiers to report them by.
type Glyphs = [(GlyphID, GlyphID)];

#[test]
fn color_glyphs() {
    let mut count = 0;
    for path in fixtures() {
        let Some(table) = take::<ColorGlyphs>(&path) else {
            continue;
        };
        let Some(glyph_ids) = request(&path, (0x20..0x7f).chain(0x1f600..0x1f650)) else {
            continue;
        };
        let closure = table.closure(&glyph_ids);
        for mapping in mappings(&closure) {
            let mut other = table.clone();
            assert!(other.remap(&mapping));
            round_trip(&table, &other);
            let map = |glyph_ids: &BTreeSet<GlyphID>| {
                glyph_ids
                    .iter()
                    .filter_map(|glyph_id| mapping.get(*glyph_id))
                    .collect::<BTreeSet<_>>()
            };
            assert_eq!(other.closure(&map(&glyph_ids)), map(&closure), "{path:?}");
            // The layers and the clip boxes of the glyphs kept stay.
            let layers = |table: &ColorGlyphs, glyph_id| {
                table
                    .glyphs
                    .iter()
                    .find(|record| record.glyph_id == glyph_id)
                    .map(|record| {
                        let start = record.layer_index as usize;
                        table.layers[start..start + record.layer_count as usize]
                            .iter()
                            .map(|layer| (layer.glyph_id, layer.palette_index))
                            .collect::<Vec<_>>()
                    })
            };
            let clip = |table: &ColorGlyphs, glyph_id| {
                table.clips.as_ref().and_then(|clips| {
                    clips
                        .records
                        .iter()
                        .find(|record| {
                            record.start_glyph_id <= glyph_id && glyph_id <= record.end_glyph_id
                        })
                        .map(|record| format!("{:?}", *record.clip_box))
                })
            };
            // The paints of the glyphs kept stay, expanded through the layers.
            for (glyph_id, other_glyph_id) in mapping.iter() {
                assert_eq!(
                    paints(&other, other_glyph_id, &|glyph_id| glyph_id),
                    paints(&table, glyph_id, &|glyph_id| mapping
                        .get(glyph_id)
                        .unwrap_or(0)),
                    "{path:?}",
                );
            }
            for (glyph_id, other_glyph_id) in mapping.iter() {
                let expected = layers(&table, glyph_id).map(|values| {
                    values
                        .into_iter()
                        .map(|(glyph_id, index)| (mapping.get(glyph_id).unwrap_or(0), index))
                        .collect::<Vec<_>>()
                });
                assert_eq!(layers(&other, other_glyph_id), expected, "{path:?}");
                assert_eq!(
                    clip(&other, other_glyph_id),
                    clip(&table, glyph_id),
                    "{path:?}",
                );
            }
        }
        count += 1;
    }
    assert!(count > 0);
}

#[test]
fn glyph_definition() {
    let mut count = 0;
    for (path, glyph_ids) in requests() {
        let Some(table) = take::<GlyphDefinition>(&path) else {
            continue;
        };
        for mapping in mappings(&glyph_ids) {
            let mut other = table.clone();
            assert!(other.remap(&mapping));
            round_trip(&table, &other);
            // The classes of the glyphs kept stay.
            let class = |table: &GlyphDefinition, glyph_id| {
                table
                    .glyph_class()
                    .map(|class| class.get(glyph_id))
                    .unwrap_or(0)
            };
            for (glyph_id, other_glyph_id) in mapping.iter() {
                assert_eq!(
                    class(&other, other_glyph_id),
                    class(&table, glyph_id),
                    "{path:?}",
                );
            }
        }
        count += 1;
    }
    assert!(count > 0);
}

#[test]
fn glyph_positioning() {
    let mut count = 0;
    for (path, glyph_ids) in requests() {
        let Some(table) = take::<GlyphPositioning>(&path) else {
            continue;
        };
        for mapping in mappings(&glyph_ids) {
            let mut other = table.clone();
            assert!(other.remap(&mapping));
            round_trip(&table, &other);
            // The adjustments of the pairs of glyphs kept stay.
            let lookups = table.lookups().records.iter();
            for (one, another) in lookups.zip(other.lookups().records.iter()) {
                for (glyph1_id, other_glyph1_id) in mapping.iter() {
                    for (glyph2_id, other_glyph2_id) in mapping.iter() {
                        assert_eq!(
                            adjust(&another.tables, other_glyph1_id, other_glyph2_id),
                            adjust(&one.tables, glyph1_id, glyph2_id),
                            "{path:?}",
                        );
                    }
                }
            }
            // The rules of the contexts stay for the glyphs kept.
            assert_eq!(
                rules(&other, &identity(&mapping), positioning),
                rules(&table, &mapping.iter().collect::<Vec<_>>(), positioning),
                "{path:?}",
            );
        }
        count += 1;
    }
    assert!(count > 0);
}

#[test]
fn glyph_substitution() {
    let mut count = 0;
    for (path, glyph_ids) in requests() {
        let Some(table) = take::<GlyphSubstitution>(&path) else {
            continue;
        };
        // The closure over the table pruned to the closure of a request equals the closure over
        // the original table, with glyphs renumbered as the mapping prescribes.
        let closure = table.closure(&glyph_ids);
        for mapping in mappings(&closure) {
            let mut other = table.clone();
            assert!(other.remap(&mapping));
            round_trip(&table, &other);
            let map = |glyph_ids: &BTreeSet<GlyphID>| {
                glyph_ids
                    .iter()
                    .filter_map(|glyph_id| mapping.get(*glyph_id))
                    .collect::<BTreeSet<_>>()
            };
            assert_eq!(other.closure(&map(&glyph_ids)), map(&closure), "{path:?}");
            // The rules of the contexts stay for the glyphs kept.
            assert_eq!(
                rules(&other, &identity(&mapping), substitution),
                rules(&table, &mapping.iter().collect::<Vec<_>>(), substitution),
                "{path:?}",
            );
        }
        count += 1;
    }
    assert!(count > 0);
}

#[test]
fn variations() {
    let mut count = 0;
    for (path, glyph_ids) in requests() {
        let (Some(definition), Some(positioning)) = (
            take::<GlyphDefinition>(&path),
            take::<GlyphPositioning>(&path),
        ) else {
            continue;
        };
        if !matches!(&definition, Definition::Version1_3(table) if table.variations.is_some()) {
            continue;
        }
        for mapping in mappings(&glyph_ids) {
            let mut definition = definition.clone();
            let mut positioning = positioning.clone();
            definition.remap(&mapping);
            positioning.remap(&mapping);
            // The delta sets referred to stay the same.
            let before = deltas(&mut definition, &mut positioning);
            let size = store(&definition).len();
            definition.prune_variations(Some(&mut positioning));
            assert_eq!(
                deltas(&mut definition, &mut positioning),
                before,
                "{path:?}",
            );
            assert!(store(&definition).len() <= size, "{path:?}");
            round_trip(&definition, &definition.clone());
            round_trip(&positioning, &positioning.clone());
        }
        count += 1;
    }
    assert!(count > 0);
}

// Return the adjustment of a pair of glyphs by a lookup, which is that of the first subtable
// applying to the pair, with pair adjustments in format 1 not applying to the pairs they do not
// list.
fn adjust<T>(tables: &[T], one: GlyphID, other: GlyphID) -> Option<String>
where
    T: std::ops::Deref<Target = Positioning>,
{
    for table in tables {
        match unwrap(&**table) {
            Positioning::PairAdjustment(adjustment::Pair::Format1(table)) => {
                let Some(index) = table.coverage.get(one) else {
                    continue;
                };
                let records = &table.records[index as usize].records;
                if let Some(record) = records.iter().find(|record| record.glyph2_id == other) {
                    return Some(format!("{:?} {:?}", record.value1, record.value2));
                }
            }
            Positioning::PairAdjustment(adjustment::Pair::Format2(table)) => {
                if table.coverage.get(one).is_none() {
                    continue;
                }
                let class1 = table.class1.get(one) as usize;
                let class2 = table.class2.get(other) as usize;
                let record = &table.records[class1].records[class2];
                return Some(format!("{:?} {:?}", record.value1, record.value2));
            }
            _ => {}
        }
    }
    None
}

// Return the delta sets referred to by the corrections of the carets and the positioning, in
// order, with the regions they apply to.
fn deltas(
    definition: &mut GlyphDefinition,
    positioning: &mut GlyphPositioning,
) -> Vec<Option<Deltas>> {
    let Definition::Version1_3(table) = definition else {
        unreachable!();
    };
    let store = table.variations.clone().unwrap();
    let mut values = vec![];
    let mut function =
        |record: &mut correction::Record| {
            if let correction::Record::Variation(value) = record {
                values.push(store.get(value.outer_index, value.inner_index).map(
                    |(record, deltas)| {
                        (
                            record.region_indices.clone(),
                            record.word_delta_count,
                            deltas.to_vec(),
                        )
                    },
                ));
            }
        };
    if let Some(records) = table.ligatures.as_mut() {
        for record in records.records.iter_mut() {
            record.carets.visit(&mut function);
        }
    }
    positioning.visit(&mut function);
    values
}

// Expand the rules of a context in format 2 into the glyphs matched at each position.
fn expand(context: &Context, glyphs: &Glyphs) -> Vec<String> {
    let Context::Format2(table) = context else {
        return vec![];
    };
    let mut values = vec![];
    for (index, rules) in table.rules.iter().enumerate() {
        let Some(rules) = rules else {
            continue;
        };
        let first = first(glyphs, &table.coverage, &table.class, index as u16);
        if first.is_empty() {
            continue;
        }
        for rule in rules.records.iter() {
            let input = select(glyphs, Some(&table.class), &rule.indices);
            if input.iter().any(BTreeSet::is_empty) {
                continue;
            }
            values.push(format!("{first:?} {input:?} {:?}", rule.actions));
        }
    }
    values
}

// Expand the rules of a chained context in format 2 as with other contexts.
fn expand_chained(context: &ChainedRecord, glyphs: &Glyphs) -> Vec<String> {
    let ChainedRecord::Format2(table) = context else {
        return vec![];
    };
    let mut values = vec![];
    for (index, rules) in table.rules.iter().enumerate() {
        let Some(rules) = rules else {
            continue;
        };
        let first = first(glyphs, &table.coverage, &table.class, index as u16);
        if first.is_empty() {
            continue;
        }
        for rule in rules.records.iter() {
            let backward = select(
                glyphs,
                table.backward_class.as_deref(),
                &rule.backward_indices,
            );
            let input = select(glyphs, Some(&table.class), &rule.indices);
            let forward = select(
                glyphs,
                table.forward_class.as_deref(),
                &rule.forward_indices,
            );
            if backward
                .iter()
                .chain(&input)
                .chain(&forward)
                .any(BTreeSet::is_empty)
            {
                continue;
            }
            values.push(format!(
                "{backward:?} {first:?} {input:?} {forward:?} {:?}",
                rule.actions,
            ));
        }
    }
    values
}

fn fixtures() -> Vec<PathBuf> {
    let mut paths = ok!(std::fs::read_dir("tests/fixtures"))
        .map(|entry| ok!(entry).path())
        .filter(|path| {
            matches!(
                path.extension().and_then(|value| value.to_str()),
                Some("otf" | "ttf"),
            )
        })
        .collect::<Vec<_>>();
    paths.sort();
    paths
}

// Return the glyphs covered and in a class, by the identifiers to report them by.
fn first(
    glyphs: &Glyphs,
    coverage: &opentype::layout::Coverage,
    class: &Class,
    index: u16,
) -> BTreeSet<GlyphID> {
    glyphs
        .iter()
        .filter(|(glyph_id, _)| coverage.get(*glyph_id).is_some())
        .filter(|(glyph_id, _)| class.get(*glyph_id) == index)
        .map(|(_, glyph_id)| *glyph_id)
        .collect()
}

// Return the new identifiers of a mapping paired with themselves.
fn identity(mapping: &Mapping) -> Vec<(GlyphID, GlyphID)> {
    mapping
        .iter()
        .map(|(_, glyph_id)| (glyph_id, glyph_id))
        .collect()
}

// Return the mappings keeping the glyphs with their identifiers and renumbering them, with the
// glyph zero always kept.
fn mappings(glyph_ids: &BTreeSet<GlyphID>) -> [Mapping; 2] {
    let glyph_ids = glyph_ids
        .iter()
        .copied()
        .chain([0])
        .collect::<BTreeSet<_>>();
    [
        Mapping::identity(glyph_ids.iter().copied()),
        Mapping::consecutive(glyph_ids),
    ]
}

// Describe the paint of a glyph, expanding the layers it refers to and mapping the glyphs.
fn paints(table: &ColorGlyphs, glyph_id: GlyphID, map: &dyn Fn(GlyphID) -> GlyphID) -> String {
    use opentype::tables::color::glyphs::{Header, paint};

    fn describe(
        table: &ColorGlyphs,
        offset: u32,
        layers: (u32, &[u32]),
        map: &dyn Fn(GlyphID) -> GlyphID,
    ) -> String {
        let Some(paint) = table.paints.get(&offset) else {
            return "?".into();
        };
        let children = paint
            .paint_offsets()
            .into_iter()
            .flatten()
            .map(|other| describe(table, offset + other, layers, map))
            .collect::<Vec<_>>();
        match paint {
            paint::Record::LayerReference(value) => {
                let start = value.layer_index as usize;
                let end = start + value.layer_count as usize;
                let values = layers.1[start..end]
                    .iter()
                    .map(|other| describe(table, layers.0 + other, layers, map))
                    .collect::<Vec<_>>();
                format!("Layers({values:?})")
            }
            paint::Record::Glyph(value) => format!("Glyph({}, {children:?})", map(value.glyph_id)),
            paint::Record::GlyphReference(value) => format!("Reference({})", map(value.glyph_id)),
            _ => format!("{paint:?} {children:?}"),
        }
    }

    let Header::Version1(header) = &table.header else {
        return String::new();
    };
    let layers = table
        .layer_paints
        .as_ref()
        .map(|value| &value.offsets[..])
        .unwrap_or(&[]);
    table
        .glyph_paints
        .iter()
        .flat_map(|value| value.records.iter())
        .find(|record| record.glyph_id == glyph_id)
        .map(|record| {
            describe(
                table,
                header.glyph_paint_offset + record.paint_offset,
                (header.layer_paint_offset, layers),
                map,
            )
        })
        .unwrap_or_default()
}

fn positioning(table: &Positioning, glyphs: &Glyphs) -> Vec<String> {
    match unwrap(table) {
        Positioning::ContextualPositioning(table) => expand(table, glyphs),
        Positioning::ChainedContextualPositioning(table) => expand_chained(table, glyphs),
        _ => vec![],
    }
}

// Return the glyphs of the given characters of a fixture.
fn request<T: IntoIterator<Item = u32>>(path: &PathBuf, codes: T) -> Option<BTreeSet<GlyphID>> {
    let table = take::<CharacterMapping>(path)?;
    let mapping = table.select().ok()?.mapping::<u32>().ok()?;
    Some(
        codes
            .into_iter()
            .filter_map(|code| mapping.get(&code).copied())
            .collect(),
    )
}

// Return the glyphs of the printable ASCII characters of each fixture.
fn requests() -> Vec<(PathBuf, BTreeSet<GlyphID>)> {
    fixtures()
        .into_iter()
        .filter_map(|path| {
            let glyph_ids = request(&path, 0x20..0x7f)?;
            Some((path, glyph_ids))
        })
        .collect()
}

// Check that a remapped table can be written and read back the same and is not larger than the
// original one.
fn round_trip<T: Read + Write>(one: &T, other: &T) {
    let data = ok!(other.to_bytes());
    let another = ok!(T::read(&mut Cursor::new(&data)));
    assert_eq!(ok!(another.to_bytes()), data);
    assert!(data.len() <= ok!(one.to_bytes()).len());
}

// Expand the rules of the contexts of each lookup.
fn rules<T, F>(table: &Directory<T>, glyphs: &Glyphs, expand: F) -> Vec<Vec<String>>
where
    F: Fn(&T, &Glyphs) -> Vec<String>,
{
    table
        .lookups()
        .records
        .iter()
        .map(|record| {
            record
                .tables
                .iter()
                .flat_map(|table| expand(table, glyphs))
                .collect()
        })
        .collect()
}

// Return the glyphs in each of the given classes, by the identifiers to report them by, with all
// glyphs being in class zero when there is no class definition.
fn select(glyphs: &Glyphs, class: Option<&Class>, indices: &[u16]) -> Vec<BTreeSet<GlyphID>> {
    indices
        .iter()
        .map(|index| {
            glyphs
                .iter()
                .filter(|(glyph_id, _)| {
                    class.map(|class| class.get(*glyph_id)).unwrap_or(0) == *index
                })
                .map(|(_, glyph_id)| *glyph_id)
                .collect()
        })
        .collect()
}

// Return the item variation store of a table written on its own.
fn store(table: &GlyphDefinition) -> Vec<u8> {
    let Definition::Version1_3(table) = table else {
        unreachable!();
    };
    ok!(table.variations.as_ref().unwrap().to_bytes())
}

fn substitution(table: &Substitution, glyphs: &Glyphs) -> Vec<String> {
    match unwrap(table) {
        Substitution::ContextualSubstitution(table) => expand(table, glyphs),
        Substitution::ChainedContextualSubstitution(table) => expand_chained(table, glyphs),
        _ => vec![],
    }
}

fn take<T: Table + Read>(path: &PathBuf) -> Option<T> {
    let mut tape = ok!(std::fs::File::open(path));
    let file = ok!(File::read(&mut tape));
    file.fonts[0].take::<_, T>(&mut tape).ok()?
}

// Return the table of an extension or the table itself otherwise.
fn unwrap<T: opentype::layout::lookup::Type>(table: &T) -> &T {
    match table.extension() {
        Some((_, table)) => table,
        _ => table,
    }
}
