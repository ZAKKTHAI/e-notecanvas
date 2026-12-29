use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Block {
    Text { id: String, content: String },
    Math { id: String, latex: String },
}

impl Block {
    pub fn id(&self) -> &str {
        match self {
            Self::Text { id, .. } | Self::Math { id, .. } => id,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Document {
    pub title: String,
    pub blocks: Vec<Block>,
}

impl Default for Document {
    fn default() -> Self {
        Self {
            title: "Untitled note".to_owned(),
            blocks: vec![
                Block::Text {
                    id: uuid::Uuid::new_v4().to_string(),
                    content: "ここからノートを書き始めましょう。".to_owned(),
                },
                Block::Math {
                    id: uuid::Uuid::new_v4().to_string(),
                    latex: r"\int_0^\infty e^{-x^2} dx = \frac{\sqrt{\pi}}{2}".to_owned(),
                },
            ],
        }
    }
}
