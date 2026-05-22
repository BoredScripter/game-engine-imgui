// Entity system — coming next
pub struct Vec2 {
    pub x: f32,
    pub y: f32,
}

pub struct Entity {
    pub name: String,
    pub position: Vec2, // I am using 2d position not 3d
    pub parent: Option<usize>,
}

impl Entity {
    pub fn new(name: &str, position: Vec2, parent: Option<usize>) -> Self {
        Entity {
            name: name.to_string(),
            position,
            parent,
        }
    }
}
