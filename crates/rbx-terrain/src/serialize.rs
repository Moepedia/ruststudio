//! Terrain serialization: Region3int16 format with zstd compression.

use crate::{Material, Region3int16, Terrain, TerrainGrid, Voxel};

pub struct TerrainError(pub String);

impl std::fmt::Display for TerrainError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl std::fmt::Debug for TerrainError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "TerrainError({})", self.0)
    }
}

struct Writer {
    data: Vec<u8>,
}

impl Writer {
    fn new() -> Self {
        Writer { data: Vec::new() }
    }

    fn i16(&mut self, v: i16) {
        self.data.extend_from_slice(&v.to_le_bytes());
    }

    fn u8(&mut self, v: u8) {
        self.data.push(v);
    }

    fn finish(self) -> Vec<u8> {
        self.data
    }
}

struct Cursor<'a> {
    data: &'a [u8],
    pos: usize,
}

impl<'a> Cursor<'a> {
    fn new(data: &'a [u8]) -> Self {
        Cursor { data, pos: 0 }
    }

    fn remaining(&self) -> usize {
        self.data.len().saturating_sub(self.pos)
    }

    fn take(&mut self, n: usize) -> Result<&'a [u8], TerrainError> {
        if self.pos + n > self.data.len() {
            return Err(TerrainError(format!(
                "unexpected EOF at offset {} (needed {} bytes)",
                self.pos, n
            )));
        }
        let s = &self.data[self.pos..self.pos + n];
        self.pos += n;
        Ok(s)
    }

    fn i16(&mut self) -> Result<i16, TerrainError> {
        Ok(i16::from_le_bytes(self.take(2)?.try_into().unwrap()))
    }

    fn u8(&mut self) -> Result<u8, TerrainError> {
        Ok(self.take(1)?[0])
    }
}

/// Encode terrain grid to Region3int16 format with zstd compression.
pub fn encode_grid(grid: &TerrainGrid) -> Result<Vec<u8>, TerrainError> {
    let mut w = Writer::new();

    // Header: 12 bytes (6 i16s)
    w.i16(grid.region.min_x);
    w.i16(grid.region.min_y);
    w.i16(grid.region.min_z);
    w.i16(grid.region.max_x);
    w.i16(grid.region.max_y);
    w.i16(grid.region.max_z);

    // Voxel data: material (u8) + occupancy (u8) per voxel
    for voxel in &grid.voxels {
        w.u8(voxel.material.as_u8());
        w.u8(voxel.occupancy);
    }

    let uncompressed = w.finish();

    // Compress with zstd
    let compressed = zstd::encode_all(&uncompressed[..], 3)
        .map_err(|e| TerrainError(format!("zstd compression failed: {}", e)))?;

    Ok(compressed)
}

/// Decode Region3int16 format with zstd decompression.
pub fn decode_grid(data: &[u8]) -> Result<TerrainGrid, TerrainError> {
    // Decompress
    let uncompressed =
        zstd::decode_all(data).map_err(|e| TerrainError(format!("zstd decompression failed: {}", e)))?;

    let mut c = Cursor::new(&uncompressed);

    // Header
    let min_x = c.i16()?;
    let min_y = c.i16()?;
    let min_z = c.i16()?;
    let max_x = c.i16()?;
    let max_y = c.i16()?;
    let max_z = c.i16()?;

    let region = Region3int16::new(min_x, min_y, min_z, max_x, max_y, max_z);
    let expected_size = region.size();

    // Voxel data
    let mut voxels = Vec::with_capacity(expected_size);
    for _ in 0..expected_size {
        let material = Material::from_u8(c.u8()?);
        let occupancy = c.u8()?;
        voxels.push(Voxel::new(material, occupancy));
    }

    if c.remaining() != 0 {
        return Err(TerrainError(format!(
            "trailing {} bytes after voxel data",
            c.remaining()
        )));
    }

    Ok(TerrainGrid { region, voxels })
}

/// Encode entire terrain to concatenated Region3int16 chunks.
pub fn encode_terrain(terrain: &Terrain) -> Result<Vec<u8>, TerrainError> {
    let mut result = Vec::new();

    // Number of grids (u32 LE)
    result.extend_from_slice(&(terrain.grids.len() as u32).to_le_bytes());

    for grid in terrain.grids.values() {
        let encoded = encode_grid(grid)?;
        // Size prefix (u32 LE) + data
        result.extend_from_slice(&(encoded.len() as u32).to_le_bytes());
        result.extend_from_slice(&encoded);
    }

    Ok(result)
}

/// Decode entire terrain from concatenated chunks.
pub fn decode_terrain(data: &[u8]) -> Result<Terrain, TerrainError> {
    let mut c = Cursor::new(data);

    let mut grid_count = [0u8; 4];
    grid_count.copy_from_slice(c.take(4)?);
    let count = u32::from_le_bytes(grid_count) as usize;

    let mut terrain = Terrain::new();

    for _ in 0..count {
        let mut size_bytes = [0u8; 4];
        size_bytes.copy_from_slice(c.take(4)?);
        let size = u32::from_le_bytes(size_bytes) as usize;

        let grid_data = c.take(size)?;
        let grid = decode_grid(grid_data)?;

        let key = (
            grid.region.min_x,
            grid.region.min_y,
            grid.region.min_z,
        );
        terrain.grids.insert(key, grid);
    }

    Ok(terrain)
}
