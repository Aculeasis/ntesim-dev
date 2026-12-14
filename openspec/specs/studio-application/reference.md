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
the stable ID in `presets/studio/index.json`. `#s/<payload>` carries a snapshot
of the exact editor source. The unpadded Base64URL payload contains a one-byte
format version (`1`), the 32-byte SHA-256 digest of the decoded source, and one
ordinary Zstandard frame with a known decoded size. The digest checks content
integrity. Source uses UTF-8 and retains whitespace, line endings and any
leading BOM.

The full script URL is limited to 8,192 characters. Decoded source and the
Zstandard window are each bounded at 262,144 bytes, including checks before
codec allocation. Scripts above the sharing limits can use `Save script`.

Either link opens the source as a temporary editor draft. `Save as local draft`
adds a local copy and clears the share fragment. Opening the Studio entry without a
share fragment restores the local draft. Running the loaded source requires a
separate `Run` action.
