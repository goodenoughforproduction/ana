use uuid;

#[derive(Debug, Clone)]
pub struct GroupID {
    pub value: uuid::Uuid,
}

impl Default for GroupID {
    fn default() -> Self {
        Self {
            value: uuid::Uuid::now_v7(),
        }
    }
}

impl GroupID {
    pub fn new(value: uuid::Uuid) -> Self {
        Self { value }
    }
}
