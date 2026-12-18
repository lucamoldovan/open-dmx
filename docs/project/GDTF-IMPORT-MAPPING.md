# GDTF Import Mapping

**Last updated:** 2026-12-18  
**Status:** First-pass converter implemented; not full GDTF support.

The importer lives in `crates/fixture-import` and uses the `gdtf` 0.3 parser behind a separate boundary. It returns canonical profiles plus warnings. A successful archive parse does not imply every GDTF feature was imported.

## Currently mapped
| GDTF source | Canonical destination | Notes |
|---|---|---|
| FixtureType UUID | FixtureProfile ID suffix | Stable identity within the source fixture type |
| Manufacturer | FixtureProfile manufacturer | Empty value falls back to “Unknown manufacturer” |
| LongName / ShortName | FixtureProfile model | ShortName used if LongName is empty |
| DataVersion | ProfileSource data version | Recorded as parser-formatted version string |
| DMXMode | FixtureMode | Name retained |
| DMXChannel with DMXBreak 1 | FixtureChannel | Other breaks and Overwrite are skipped with warnings |
| DMXChannel Name | FixtureChannel name | Geometry/attribute name is retained as a flattened channel name |
| DMXChannel Offset | FixtureChannel offsets | One-based GDTF relative addresses become zero-based canonical offsets |
| 1 offset / 2 offsets | 8-bit / 16-bit resolution | Other widths are skipped with warnings |
| LogicalChannel Attribute | FixtureLogicalChannel attribute | Multiple logical channels on one physical channel are retained |
| First logical function Default | Logical channel default value | Converted to the physical channel resolution |
| ChannelFunction DMXFrom | ChannelFunction minimum | Converted to channel resolution |
| Next ChannelFunction DMXFrom minus one | Previous function maximum | Last function ends at channel resolution maximum |
| ChannelFunction Name | ChannelFunction name | Attribute/function ordinal fallback when absent |

Channel name is obtained from the parser's GDTF channel-name method, which includes its geometry/attribute identity. The geometry tree itself is not imported yet.

## Explicitly unsupported or partially mapped
The importer emits warnings for:
- Multiple DMX breaks and Overwrite channels.
- Channel widths other than 8-bit and 16-bit.
- Geometry tree structure, multi-beam/sub-fixture relationships and physical positioning.
- Relations and fixture macros.
- Channel sets and sub-channel sets.
- Snap, MIB fade and DMX change-time metadata.
- Highlight values.
- Channel-function custom names, physical resources, wheels, emitters, filters, color spaces, gamuts, DMX profiles and mode masters.
- Fixture thumbnails, models, physical descriptions and other GDTF package resources.

Explicit initial-function selection is also warned because the current canonical model does not yet retain it. Unsupported content must never be silently represented as complete. A profile that fails canonical validation is skipped and reported.

## Import acceptance tests still required
- A curated fixture corpus from multiple manufacturers and fixture categories.
- Simple dimmer, RGB/RGBW, moving head, zoom, gobo, prism, multi-beam and multi-break examples.
- Compare imported footprints, offsets, logical attributes, defaults and function ranges against the source XML and known-good console behavior.
- Validate malformed ZIPs, missing description files, duplicate offsets, invalid DMX values and unusual but valid GDTF encodings.
- Decide which unsupported features block import versus allow a partial profile with prominent warnings.

## Important limitation
The `gdtf` crate documentation describes its parser as fairly lax and focused on close-to-spec object representation. Open DMX must validate its own canonical output and must not treat successful parsing as full standards conformance.
