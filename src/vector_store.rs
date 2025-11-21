use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VectorEntry {
    pub id: String,
    pub url: String,
    pub chunk: String,
    pub chunk_type: String,
    pub embedding: Vec<f32>,
}

pub struct VectorStore {
    vectors: HashMap<String, VectorEntry>,
    counter: usize,
}

impl VectorStore {
    pub fn new() -> Self {
        Self {
            vectors: HashMap::new(),
            counter: 0,
        }
    }
    
    pub fn add(&mut self, url: String, chunk: String, chunk_type: String, embedding: Vec<f32>) -> String {
        self.counter += 1;
        let id = format!("vec_{}", self.counter);
        
        let entry = VectorEntry {
            id: id.clone(),
            url,
            chunk,
            chunk_type,
            embedding,
        };
        
        self.vectors.insert(id.clone(), entry);
        id
    }
    
    pub fn get(&self, id: &str) -> Option<&VectorEntry> {
        self.vectors.get(id)
    }
    
    pub fn all(&self) -> Vec<&VectorEntry> {
        self.vectors.values().collect()
    }
    
    pub fn count(&self) -> usize {
        self.vectors.len()
    }
    
    pub fn clear(&mut self) {
        self.vectors.clear();
        self.counter = 0;
    }
    
    pub fn get_sample_vectors(&self, limit: usize) -> Vec<serde_json::Value> {
        self.vectors
            .values()
            .take(limit)
            .map(|entry| {
                serde_json::json!({
                    "id": entry.id,
                    "url": entry.url,
                    "chunk": entry.chunk,
                    "chunk_type": entry.chunk_type,
                    "vector_preview": &entry.embedding[0..10.min(entry.embedding.len())],
                })
            })
            .collect()
    }
}
