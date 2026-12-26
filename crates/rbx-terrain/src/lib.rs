//! Roblox SmoothTerrain format v3: Region3int16 voxel grids, occupancy 0-255, materials.
//!
//! Format: 12-byte Region3int16 header (minX, minY, minZ, maxX, maxY, maxZ as i16 each),
//! followed by voxel data (material u8 + occupancy u8 per voxel), zstd-compressed.
//!
//! 4x4x4 stud voxels; 16x16x16 voxel chunks per Region3int16 unit.

use std::collections::BTreeMap;

pub mod serialize;

/// Material IDs for terrain voxels.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(u8)]
pub enum Material {
    Air = 0,
    Grass = 1,
    Stone = 2,
    Water = 3,
    Sand = 4,
    Brick = 5,
    Mud = 6,
    Basalt = 7,
    Asphalt = 8,
    Concrete = 9,
    Glacier = 10,
    Cracked = 11,
}

impl Material {
    pub fn from_u8(v: u8) -> Self {
        match v {
            0 => Material::Air,
            1 => Material::Grass,
            2 => Material::Stone,
            3 => Material::Water,
            4 => Material::Sand,
            5 => Material::Brick,
            6 => Material::Mud,
            7 => Material::Basalt,
            8 => Material::Asphalt,
            9 => Material::Concrete,
            10 => Material::Glacier,
            11 => Material::Cracked,
            _ => Material::Air,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }
}

/// Voxel in terrain: material + occupancy (0-255).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Voxel {
    pub material: Material,
    pub occupancy: u8,
}

impl Voxel {
    pub fn new(material: Material, occupancy: u8) -> Self {
        Voxel { material, occupancy }
    }

    pub fn air() -> Self {
        Voxel {
            material: Material::Air,
            occupancy: 0,
        }
    }
}

/// Region3int16: axis-aligned bounding box in voxel coordinates (i16 range).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Region3int16 {
    pub min_x: i16,
    pub min_y: i16,
    pub min_z: i16,
    pub max_x: i16,
    pub max_y: i16,
    pub max_z: i16,
}

impl Region3int16 {
    pub fn new(min_x: i16, min_y: i16, min_z: i16, max_x: i16, max_y: i16, max_z: i16) -> Self {
        Region3int16 {
            min_x,
            min_y,
            min_z,
            max_x,
            max_y,
            max_z,
        }
    }

    pub fn width(&self) -> usize {
        (self.max_x - self.min_x + 1) as usize
    }

    pub fn height(&self) -> usize {
        (self.max_y - self.min_y + 1) as usize
    }

    pub fn depth(&self) -> usize {
        (self.max_z - self.min_z + 1) as usize
    }

    pub fn size(&self) -> usize {
        self.width() * self.height() * self.depth()
    }
}

/// Terrain grid: region bounds + voxel data indexed [y][z][x] for spatial locality.
#[derive(Clone, Debug)]
pub struct TerrainGrid {
    pub region: Region3int16,
    pub voxels: Vec<Voxel>,
}

impl TerrainGrid {
    pub fn new(region: Region3int16) -> Self {
        let size = region.size();
        TerrainGrid {
            region,
            voxels: vec![Voxel::air(); size],
        }
    }

    /// Index into flat voxel array: y-major for cache efficiency.
    fn index(&self, x: i16, y: i16, z: i16) -> Option<usize> {
        if x < self.region.min_x || x > self.region.max_x
            || y < self.region.min_y || y > self.region.max_y
            || z < self.region.min_z || z > self.region.max_z
        {
            return None;
        }
        let dx = (x - self.region.min_x) as usize;
        let dy = (y - self.region.min_y) as usize;
        let dz = (z - self.region.min_z) as usize;
        let w = self.region.width();
        let d = self.region.depth();
        Some(dy * d * w + dz * w + dx)
    }

    pub fn get(&self, x: i16, y: i16, z: i16) -> Option<Voxel> {
        self.index(x, y, z).map(|i| self.voxels[i])
    }

    pub fn set(&mut self, x: i16, y: i16, z: i16, voxel: Voxel) -> bool {
        if let Some(i) = self.index(x, y, z) {
            self.voxels[i] = voxel;
            true
        } else {
            false
        }
    }

    /// Fill axis-aligned box with material + max occupancy.
    pub fn fill_box(&mut self, min: (i16, i16, i16), max: (i16, i16, i16), material: Material) {
        let (x1, y1, z1) = min;
        let (x2, y2, z2) = max;
        for y in y1.min(y2)..=y1.max(y2) {
            for z in z1.min(z2)..=z1.max(z2) {
                for x in x1.min(x2)..=x1.max(x2) {
                    let _ = self.set(x, y, z, Voxel::new(material, 255));
                }
            }
        }
    }

    /// Fill sphere: distance-based occupancy for smooth edges.
    pub fn fill_sphere(&mut self, center: (f32, f32, f32), radius: f32, material: Material) {
        let (cx, cy, cz) = center;
        let r2 = radius * radius;
        let min_x = (cx - radius).ceil() as i16;
        let max_x = (cx + radius).floor() as i16;
        let min_y = (cy - radius).ceil() as i16;
        let max_y = (cy + radius).floor() as i16;
        let min_z = (cz - radius).ceil() as i16;
        let max_z = (cz + radius).floor() as i16;

        for y in min_y..=max_y {
            for z in min_z..=max_z {
                for x in min_x..=max_x {
                    let dx = x as f32 - cx;
                    let dy = y as f32 - cy;
                    let dz = z as f32 - cz;
                    let dist2 = dx * dx + dy * dy + dz * dz;
                    if dist2 <= r2 {
                        let occupancy = (255.0 * (1.0 - dist2 / r2)).min(255.0) as u8;
                        if occupancy > 0 {
                            let _ = self.set(x, y, z, Voxel::new(material, occupancy));
                        }
                    }
                }
            }
        }
    }

    /// Clear all voxels to air.
    pub fn clear(&mut self) {
        self.voxels.fill(Voxel::air());
    }
}

/// Terrain instance: collection of grids by region.
#[derive(Clone, Debug)]
pub struct Terrain {
    pub grids: BTreeMap<(i16, i16, i16), TerrainGrid>,
}

impl Terrain {
    pub fn new() -> Self {
        Terrain {
            grids: BTreeMap::new(),
        }
    }

    /// Get or create grid at region anchor.
    fn get_or_create(&mut self, min_x: i16, min_y: i16, min_z: i16) -> &mut TerrainGrid {
        let key = (min_x, min_y, min_z);
        self.grids.entry(key).or_insert_with(|| {
            TerrainGrid::new(Region3int16::new(min_x, min_y, min_z, min_x + 15, min_y + 15, min_z + 15))
        })
    }

    /// Set voxel, creating grid if needed.
    pub fn set_voxel(&mut self, x: i16, y: i16, z: i16, material: Material, occupancy: u8) {
        let grid_x = (x >> 4) << 4;
        let grid_y = (y >> 4) << 4;
        let grid_z = (z >> 4) << 4;
        let grid = self.get_or_create(grid_x, grid_y, grid_z);
        let _ = grid.set(x, y, z, Voxel::new(material, occupancy));
    }

    /// Get voxel.
    pub fn get_voxel(&self, x: i16, y: i16, z: i16) -> Voxel {
        let grid_x = (x >> 4) << 4;
        let grid_y = (y >> 4) << 4;
        let grid_z = (z >> 4) << 4;
        let key = (grid_x, grid_y, grid_z);
        self.grids
            .get(&key)
            .and_then(|g| g.get(x, y, z))
            .unwrap_or(Voxel::air())
    }

    pub fn fill_box(&mut self, min: (i16, i16, i16), max: (i16, i16, i16), material: Material) {
        let (x1, y1, z1) = min;
        let (x2, y2, z2) = max;
        for y in y1.min(y2)..=y1.max(y2) {
            for z in z1.min(z2)..=z1.max(z2) {
                for x in x1.min(x2)..=x1.max(x2) {
                    self.set_voxel(x, y, z, material, 255);
                }
            }
        }
    }

    pub fn fill_sphere(&mut self, center: (f32, f32, f32), radius: f32, material: Material) {
        let (cx, cy, cz) = center;
        let r2 = radius * radius;
        let min_x = (cx - radius).ceil() as i16;
        let max_x = (cx + radius).floor() as i16;
        let min_y = (cy - radius).ceil() as i16;
        let max_y = (cy + radius).floor() as i16;
        let min_z = (cz - radius).ceil() as i16;
        let max_z = (cz + radius).floor() as i16;

        for y in min_y..=max_y {
            for z in min_z..=max_z {
                for x in min_x..=max_x {
                    let dx = x as f32 - cx;
                    let dy = y as f32 - cy;
                    let dz = z as f32 - cz;
                    let dist2 = dx * dx + dy * dy + dz * dz;
                    if dist2 <= r2 {
                        let occupancy = (255.0 * (1.0 - dist2 / r2)).min(255.0) as u8;
                        if occupancy > 0 {
                            self.set_voxel(x, y, z, material, occupancy);
                        }
                    }
                }
            }
        }
    }

    pub fn clear(&mut self) {
        self.grids.clear();
    }
}

impl Default for Terrain {
    fn default() -> Self {
        Terrain::new()
    }
}
