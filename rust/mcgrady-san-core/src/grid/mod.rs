//! Pointy-Top 六邊形：地圖用 Odd-R 偏移座標儲存，運算轉成 Axial／Cube。

mod path;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

pub use path::{MoveQuery, Path, Reach, find_path, reachable};

/// Odd-R 偏移座標，和資料檔的 `[x, y]` 相同。排序是由上到下、由左到右。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Cell {
    pub y: i32,
    pub x: i32,
}

impl Cell {
    pub const fn new(x: i32, y: i32) -> Self {
        Self { y, x }
    }

    pub fn hex(self) -> Hex {
        Hex {
            q: self.x - (self.y - (self.y & 1)) / 2,
            r: self.y,
        }
    }

    pub fn step(self, d: Direction) -> Self {
        self.hex().step(d).cell()
    }

    pub fn distance(self, other: Self) -> u32 {
        self.hex().distance(other.hex())
    }
}

impl<'de> Deserialize<'de> for Cell {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let [x, y] = <[i32; 2]>::deserialize(d)?;
        Ok(Self::new(x, y))
    }
}

impl Serialize for Cell {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        [self.x, self.y].serialize(s)
    }
}

/// Axial 座標；Cube 的第三軸 `s = -q - r`。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Hex {
    pub q: i32,
    pub r: i32,
}

impl Hex {
    pub fn s(self) -> i32 {
        -self.q - self.r
    }

    pub fn cell(self) -> Cell {
        Cell::new(self.q + (self.r - (self.r & 1)) / 2, self.r)
    }

    pub fn step(self, d: Direction) -> Self {
        let (dq, dr) = d.axial();
        Self {
            q: self.q + dq,
            r: self.r + dr,
        }
    }

    pub fn distance(self, other: Self) -> u32 {
        let dq = self.q.abs_diff(other.q);
        let dr = self.r.abs_diff(other.r);
        let ds = self.s().abs_diff(other.s());
        dq.max(dr).max(ds)
    }
}

/// 6 個方向，順序與 `constants.json` 的 `battle.directions` 相同（逆時針）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Deserialize, Serialize)]
pub enum Direction {
    E,
    #[serde(rename = "NE")]
    Ne,
    #[serde(rename = "NW")]
    Nw,
    W,
    #[serde(rename = "SW")]
    Sw,
    #[serde(rename = "SE")]
    Se,
}

impl Direction {
    pub const ALL: [Self; 6] = [Self::E, Self::Ne, Self::Nw, Self::W, Self::Sw, Self::Se];

    pub const fn axial(self) -> (i32, i32) {
        match self {
            Self::E => (1, 0),
            Self::Ne => (1, -1),
            Self::Nw => (0, -1),
            Self::W => (-1, 0),
            Self::Sw => (-1, 1),
            Self::Se => (0, 1),
        }
    }

    pub const fn opposite(self) -> Self {
        match self {
            Self::E => Self::W,
            Self::Ne => Self::Sw,
            Self::Nw => Self::Se,
            Self::W => Self::E,
            Self::Sw => Self::Ne,
            Self::Se => Self::Nw,
        }
    }

    /// 兩個方向差幾格，0（同向）到 3（相反）。
    pub fn steps_to(self, other: Self) -> u32 {
        let d = (self as u32).abs_diff(other as u32);
        d.min(6 - d)
    }
}
