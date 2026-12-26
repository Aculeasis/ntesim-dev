# Studio file and link formats

See [Studio behavior](spec.md) for restoring a workspace and handling failed imports.

## Script names

A standalone `#@name="Akane Rin · Stain"` comment before the first command carries a name with the source. Read the first valid nonempty JSON string. Treat names as plain text of at most 120 Unicode code points. Replace angle brackets, control and formatting characters with spaces and collapse whitespace. Use JSON escaping when updating an existing tag.

## Portable report container v1

Use `YYYY-MM-DD_HH-mm-ss-report` with `.json`, `.nter` or `.png`. JSON is pretty printed. The compressed formats use compact UTF-8 JSON with the same exact digits.

Capture the current Results layout at one raster pixel per CSS pixel after fonts, artwork and layout settle. Both dimensions must be positive safe integers ≤32,767 and area ≤32,000,000 pixels. Abort if results change. Keep the original PNG because image processing can strip metadata.

The standalone `.nter` file and PNG attachment use the same container with unsigned little-endian integers.

| Offset | Bytes | Meaning |
|---|---:|---|
| 0 | 8 | ASCII `NTESIMRP` |
| 8 | 1 | Version `1` |
| 9 | 1 | Codec `1`: Zstandard, encoded at level 9 |
| 10 | 2 | Reserved flags, zero |
| 12 | 4 | Decoded UTF-8 JSON byte length, nonzero and at most 100,000,000 |
| 16 | 32 | SHA-256 of decoded JSON bytes (integrity only) |
| 48 | Remaining | Exactly one ordinary Zstandard frame |

Check wide fields before codec initialization. Require a known size matching the container and a window within the decoded limit. Reject dictionaries, reserved encodings, skippable or concatenated frames, malformed blocks or checksum framing and trailing bytes. Bound output to the checked size, verify length and digest, then validate strict UTF-8, JSON and the report.

[PNG export](../../../web/src/infrastructure/storage/report-png.ts) writes one private `ntEr` chunk immediately before `IEND` with the raw container bytes. Import validates signature, structure, big-endian lengths, CRC-32 over type and payload, unique attachment and final `IEND` without trailing bytes. It skips pixel and metadata decompression.

## Share links

Studio builds links from the current origin and page path and handles the
fragment locally. `#t/<id>` loads the current selectable catalog entry for
the stable ID in `presets/studio/index.json`. Script snapshots use unpadded Base64URL.

**Full** (`#s/`) stores byte `0x01`, a 32-byte SHA-256 digest of the original UTF-8 bytes and one known-size Zstandard frame. It preserves comments, line endings and any leading BOM.

**Short** omits layout and comments including `#@name`. [Formatting](../../../web/src/domain/script-format.ts) restores spacing, indentation and line breaks and checks that token boundaries survive. The shortest body wins.

| Prefix | Checksum tag | Body |
| --- | --- | --- |
| `#b/` | `0x02` | Binary token stream |
| `#c/` | `0x42` | Context-coded token stream |
| `#z/` | `0x82` | Binary token stream in one known-size Zstandard frame |

Append the first four bytes of SHA-256 over the tag followed by the body. The prefix supplies the tag, so the payload contains only the body and checksum. Older Short links under `#s/` include their tag in the payload.

The [version 2 dictionary](../../../web/src/infrastructure/storage/script-dictionary.ts) is frozen independently of the catalog. In the [binary stream](../../../web/src/infrastructure/storage/script-binary.ts), bytes 0–239 index token sequences directly. Bytes 240–246 consume a low byte for index `240 + (tag - 240) * 256 + low`. Within sequences `@` repeats the last actor name. Other tags encode individual tokens.

| Tag | Payload |
| --- | --- |
| 247 | Two symbols per byte, high nibble first, indexed in `0123456789.smu`. End with 15 and pad with 15 if needed. An initial byte `0xE0`–`0xEF` references the first 16 explicit decimals by low nibble. |
| 248 | One-byte index into the first 256 literal entries, starting at zero. |
| 249–251, 252–254 | One to three ordered partner IDs in double or single quotes respectively, joined by commas. IDs follow the actor list then `xiaozhen`. |
| 255 | UTF-8 literal with an unsigned LEB128 byte length of up to three bytes. |

[Byte-aligned rANS](../../../web/src/infrastructure/storage/script-rans.ts) codes a whole dictionary index as one symbol. Tags 247–255 follow the dictionary in order. The previous symbol selects a row of [frozen frequencies](../../../web/src/infrastructure/storage/script-frequencies.ts). The initial context follows the tags. Decimal bytes pass through directly. Other suffix bytes use distributions for references, partners and text. Start decoding with a three-byte big-endian state. Finish when the state returns to 65,536 and the input is exhausted.

The full script URL is limited to 8,192 characters. Original and restored UTF-8, decoded binary stream and Zstandard window are each bounded at 262,144 bytes. Short also limits formatting to the [lexer](../../../crates/content/src/dsl/lexer.rs) budget of 200,000 UTF-16 code units. Check frame size and window before codec allocation and bound token and indentation expansion. Oversized scripts can use `Save script`.

Each link opens the source as a temporary editor draft. `Save as local draft`
adds a local copy and clears the share fragment. Opening the Studio entry without a
share fragment restores the local draft. Running the loaded source requires a
separate `Run` action.
