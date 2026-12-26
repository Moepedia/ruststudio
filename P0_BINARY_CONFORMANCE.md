# P0 #1: Binary Format Conformance

**Goal**: Rewrite `write_binary()` to produce `.rbxl` files compatible with Roblox Studio 0.751.0.7511605.

## Current Issues

1. CFrame always identity rotation (should be 9 floats for full matrix)
2. Arrays/Tables encoded as string fallback
3. Missing property types (Rotation, Int64, SharedString, ProtectedString, Attributes)
4. SSTR (shared string table) empty; should deduplicate strings for compression
5. No zstd compression (Roblox modern format uses zstd; fallback to LZ4 OK but not optimal)
6. PRNT chunk parent refs not interleaved-varint encoded (simple i32 OK for v1)

## Roblox Binary Format v1 (0.751.0)

**Header (32 bytes)**:
```
0x00-0x0D: Magic "<roblox!\x89\xff\x0d\x0a\x1a\x0a" (14 bytes)
0x0E-0x0F: Version (u16 LE, = 0 for v1)
0x10-0x13: Class count (u32 LE)
0x14-0x17: Instance count (u32 LE)
0x18-0x1B: Reserved (u32, = 0)
0x1C-0x1F: Reserved (u32, = 0)
```

**Chunks (repeating)**:
```
Chunk header (12 bytes):
  0x00-0x03: Name [4 bytes, e.g. "INST", "PROP", "PRNT"]
  0x04-0x07: Compressed size (u32 LE, 0 = uncompressed)
  0x08-0x0B: Uncompressed size (u32 LE)
  0x0C+: Data (compressed if compressed_size > 0)

Chunks in order: META, SSTR, INST, PROP, PRNT, END
```

**Chunk Details**:

### META
Key-value metadata (place/model info). Simple format:
```
Per entry:
  string key (u32 len + bytes)
  string value (u32 len + bytes)
Sentinel: empty key (u32 = 0)
```

### SSTR
Shared string table (deduplicates strings, compress better):
```
u32 version (= 0)
u32 num_entries
Per entry:
  u8[16] md5_hash (of decompressed string bytes)
  u32 length
  u8[] bytes
```

### INST
Instance class definition (per class):
```
u32 class_id (0 = DataModel, 1+ for user classes)
string class_name
u8 object_format (0 = simple; 1+ = extensions)
u32 num_referents (instance count in this class)
Per referent:
  i32 referent (index into INST chunk, 0-based; or -1 = nil)
```

### PROP
Instance property values (per class per property):
```
u32 class_id (matches INST)
string property_name
u8 type_id (0x01-0x14, see table)
Per referent (in class):
  [type-specific encoding, see encode_value()]
```

### PRNT
Parent links (instance hierarchy):
```
u32 version (= 0)
Per instance (excluding DataModel):
  i32 parent_referent (-1 = no parent / DataModel)
```

### END
Terminator chunk (empty data).

## Property Type Encoding

| Type ID | Name | Encoding |
|---------|------|----------|
| 0x01 | String | u32 len + bytes |
| 0x02 | Bool | u8 (0/1) |
| 0x03 | Int32 | i32 (LE) |
| 0x04 | Float | f32 (LE) |
| 0x05 | Double | f64 (LE) |
| 0x06 | UDim | f32 scale + i32 offset |
| 0x07 | UDim2 | 2 × (f32 scale + i32 offset) |
| 0x08 | BrickColor | i32 (color id) |
| 0x09 | Color3 | f32 R + f32 G + f32 B |
| 0x0A | Vector2 | f32 X + f32 Y |
| 0x0B | Vector3 | f32 X + f32 Y + f32 Z |
| 0x0C | CFrame | **f32 X/Y/Z (pos) + 9 × f32 (rotation matrix)** |
| 0x0D | Enum | u32 (enum value) |
| 0x0E | Ref | i32 (referent, -1 = nil) |
| 0x10 | Vector3int16 | i16 X + i16 Y + i16 Z |
| 0x12 | NumberRange | f32 min + f32 max |
| 0x13 | Rect | 4 × f32 (x, y, width, height) |
| 0x14 | Rotation | f32 X + f32 Y + f32 Z (deprecated; use CFrame now) |

## Action Items

1. **Fix CFrame encoder**: 12 floats (3 pos + 9 rotation), not identity-only
   - Extract rotation matrix from `CFrame` Value (or use identity if unknown)
2. **Handle all types**: don't fallback string; use proper encoding
3. **Build SSTR**: collect unique strings, deduplicate, write hash + data
4. **Wire SSTR refs**: INST/PROP use string index from SSTR when available (optimization; can skip v1)
5. **Test roundtrip**: 
   - `cargo build --release`
   - Create place: `echo "new\ncreate Part Cube\nset Size 10\nsave test.rbxl\nexit" | ruststudio`
   - Open in Studio: does `test.rbxl` open? Do properties match?
6. **Add compression**: use zstd or keep LZ4; test both
7. **Conformance test**: load file RoundTrip (save → load → dump scene, verify same)

## Files to Modify

- `crates/rbx-formats/src/binary.rs`: `write_binary()`, `encode_value()`
- `crates/rbx-formats/src/lib.rs`: expose `write_binary_zstd` or `write_binary_lz4`
- `crates/rbx-cli/src/main.rs`: update `saveb` command to use new writer
- **NEW**: `crates/rbx-formats/tests/binary_conformance.rs`: roundtrip tests with real Studio files

## Success Criteria

✓ File opens in Roblox Studio  
✓ Properties display correctly  
✓ Scene tree matches  
✓ No warnings/errors in Studio output log  
✓ Roundtrip test: save → load → verify identical  

## References

- Current reader: `crates/rbx-formats/src/binary.rs` lines 136–780 (`parse_binary()`)
- CFrame spec: `crates/rbx-core/src/datatypes.rs` CFrame struct
- Value enum: `crates/rbx-core/src/value.rs`
