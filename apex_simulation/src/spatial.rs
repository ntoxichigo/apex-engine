use uuid::Uuid;
use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Point {
    pub x: f32,
    pub y: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl Rect {
    pub fn contains(&self, p: &Point) -> bool {
        p.x >= self.x && p.x < self.x + self.w &&
        p.y >= self.y && p.y < self.y + self.h
    }

    pub fn intersects(&self, other: &Rect) -> bool {
        !(other.x > self.x + self.w ||
          other.x + other.w < self.x ||
          other.y > self.y + self.h ||
          other.y + other.h < self.y)
    }
}

#[derive(Debug, Clone)]
pub struct SpatialItem<T> {
    pub id: Uuid,
    pub position: Point,
    pub data: T,
}

#[derive(Debug)]
pub struct QuadTree<T> {
    boundary: Rect,
    capacity: usize,
    points: Vec<SpatialItem<T>>,
    divided: bool,
    north_west: Option<Box<QuadTree<T>>>,
    north_east: Option<Box<QuadTree<T>>>,
    south_west: Option<Box<QuadTree<T>>>,
    south_east: Option<Box<QuadTree<T>>>,
}

impl<T: Clone> QuadTree<T> {
    pub fn new(boundary: Rect, capacity: usize) -> Self {
        Self {
            boundary,
            capacity,
            points: Vec::with_capacity(capacity),
            divided: false,
            north_west: None,
            north_east: None,
            south_west: None,
            south_east: None,
        }
    }

    pub fn insert(&mut self, item: SpatialItem<T>) -> bool {
        if !self.boundary.contains(&item.position) {
            return false;
        }

        if self.points.len() < self.capacity {
            self.points.push(item);
            return true;
        }

        if !self.divided {
            self.subdivide();
        }

        if self.north_west.as_mut().unwrap().insert(item.clone()) { return true; }
        if self.north_east.as_mut().unwrap().insert(item.clone()) { return true; }
        if self.south_west.as_mut().unwrap().insert(item.clone()) { return true; }
        if self.south_east.as_mut().unwrap().insert(item.clone()) { return true; }

        false // Should not happen if boundary check passed
    }

    fn subdivide(&mut self) {
        let x = self.boundary.x;
        let y = self.boundary.y;
        let w = self.boundary.w / 2.0;
        let h = self.boundary.h / 2.0;

        let nw = Rect { x, y, w, h };
        let ne = Rect { x: x + w, y, w, h };
        let sw = Rect { x, y: y + h, w, h };
        let se = Rect { x: x + w, y: y + h, w, h };

        self.north_west = Some(Box::new(QuadTree::new(nw, self.capacity)));
        self.north_east = Some(Box::new(QuadTree::new(ne, self.capacity)));
        self.south_west = Some(Box::new(QuadTree::new(sw, self.capacity)));
        self.south_east = Some(Box::new(QuadTree::new(se, self.capacity)));

        self.divided = true;
    }

    pub fn query(&self, range: &Rect) -> Vec<SpatialItem<T>> {
        let mut found = Vec::new();
        if !self.boundary.intersects(range) {
            return found;
        }

        for p in &self.points {
            if range.contains(&p.position) {
                found.push(p.clone());
            }
        }

        if self.divided {
            found.extend(self.north_west.as_ref().unwrap().query(range));
            found.extend(self.north_east.as_ref().unwrap().query(range));
            found.extend(self.south_west.as_ref().unwrap().query(range));
            found.extend(self.south_east.as_ref().unwrap().query(range));
        }

        found
    }
    
    pub fn clear(&mut self) {
        self.points.clear();
        self.divided = false;
        self.north_west = None;
        self.north_east = None;
        self.south_west = None;
        self.south_east = None;
    }
}
