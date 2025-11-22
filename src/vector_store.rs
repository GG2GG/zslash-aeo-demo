use rusqlite::{params, Connection, Result};
use serde::{Deserialize, Serialize};
use std::sync::Mutex;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Site {
    pub id: i64,
    pub name: Option<String>,
    pub domain: String,
    pub logo_url: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Page {
    pub id: i64,
    pub site_id: i64,
    pub url: String,
    pub last_scanned_at: String,
    pub aeo_score: u32,
    pub low_confidence: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VectorEntry {
    pub id: i64,
    pub page_id: i64, // Changed from project_id
    pub url: String,
    pub chunk: String,
    pub chunk_type: String,
    pub embedding: Vec<f32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnalysisRecord {
    pub id: i64,
    pub page_id: i64, // Changed from project_id
    pub score: u32,
    pub breakdown: String, // JSON
    pub details: String,
    pub created_at: String,
}

pub struct VectorStore {
    conn: Mutex<Connection>,
}

impl VectorStore {
    pub fn new() -> Self {
        let db_path = "aeo_v3_2_data.db"; // Updated DB file for logo_url
        let conn = Connection::open(db_path).expect("Failed to open SQLite database");

        let store = Self {
            conn: Mutex::new(conn),
        };
        store.init_schema().expect("Failed to initialize schema");
        store
    }

    fn init_schema(&self) -> Result<()> {
        let conn = self.conn.lock().unwrap();

        // Sites table - Added logo_url
        conn.execute(
            "CREATE TABLE IF NOT EXISTS sites (
                id INTEGER PRIMARY KEY,
                name TEXT,
                domain TEXT NOT NULL UNIQUE,
                logo_url TEXT,
                created_at TEXT NOT NULL
            )",
            [],
        )?;

        // Pages table
        conn.execute(
            "CREATE TABLE IF NOT EXISTS pages (
                id INTEGER PRIMARY KEY,
                site_id INTEGER NOT NULL,
                url TEXT NOT NULL,
                last_scanned_at TEXT NOT NULL,
                aeo_score INTEGER DEFAULT 0,
                low_confidence BOOLEAN DEFAULT 0,
                FOREIGN KEY(site_id) REFERENCES sites(id)
            )",
            [],
        )?;

        // Vectors table
        conn.execute(
            "CREATE TABLE IF NOT EXISTS vectors (
                id INTEGER PRIMARY KEY,
                page_id INTEGER NOT NULL,
                url TEXT NOT NULL,
                chunk TEXT NOT NULL,
                chunk_type TEXT NOT NULL,
                embedding BLOB NOT NULL,
                FOREIGN KEY(page_id) REFERENCES pages(id)
            )",
            [],
        )?;

        // Analysis history table - Added details column
        conn.execute(
            "CREATE TABLE IF NOT EXISTS analyses (
                id INTEGER PRIMARY KEY,
                page_id INTEGER NOT NULL,
                score INTEGER NOT NULL,
                breakdown TEXT NOT NULL,
                details TEXT,
                created_at TEXT NOT NULL,
                FOREIGN KEY(page_id) REFERENCES pages(id)
            )",
            [],
        )?;

        Ok(())
    }

    pub fn get_or_create_site(
        &self,
        domain: &str,
        name: Option<String>,
        logo_url: Option<String>,
    ) -> Result<Site> {
        let conn = self.conn.lock().unwrap();
        // Try to get existing
        let mut stmt = conn.prepare(
            "SELECT id, name, domain, logo_url, created_at FROM sites WHERE domain = ?1",
        )?;
        let site_iter = stmt.query_map(params![domain], |row| {
            Ok(Site {
                id: row.get(0)?,
                name: row.get(1)?,
                domain: row.get(2)?,
                logo_url: row.get(3)?,
                created_at: row.get(4)?,
            })
        })?;

        if let Some(site) = site_iter.last() {
            return site;
        }

        // Create new
        let created_at = chrono::Local::now().to_rfc3339();
        conn.execute(
            "INSERT INTO sites (name, domain, logo_url, created_at) VALUES (?1, ?2, ?3, ?4)",
            params![name, domain, logo_url, created_at],
        )?;

        let id = conn.last_insert_rowid();
        Ok(Site {
            id,
            name,
            domain: domain.to_string(),
            logo_url,
            created_at,
        })
    }

    pub fn get_or_create_page(&self, site_id: i64, url: &str) -> Result<Page> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare("SELECT id, site_id, url, last_scanned_at, aeo_score, low_confidence FROM pages WHERE site_id = ?1 AND url = ?2")?;
        let page_iter = stmt.query_map(params![site_id, url], |row| {
            Ok(Page {
                id: row.get(0)?,
                site_id: row.get(1)?,
                url: row.get(2)?,
                last_scanned_at: row.get(3)?,
                aeo_score: row.get(4)?,
                low_confidence: row.get(5)?,
            })
        })?;

        if let Some(page) = page_iter.last() {
            return page;
        }

        // Create new
        let created_at = chrono::Local::now().to_rfc3339();
        conn.execute(
            "INSERT INTO pages (site_id, url, last_scanned_at, aeo_score, low_confidence) VALUES (?1, ?2, ?3, 0, 0)",
            params![site_id, url, created_at],
        )?;
        let id = conn.last_insert_rowid();
        Ok(Page {
            id,
            site_id,
            url: url.to_string(),
            last_scanned_at: created_at,
            aeo_score: 0,
            low_confidence: false,
        })
    }

    pub fn update_page_stats(&self, page_id: i64, score: u32, low_confidence: bool) -> Result<()> {
        let conn = self.conn.lock().unwrap();
        let now = chrono::Local::now().to_rfc3339();
        conn.execute(
            "UPDATE pages SET aeo_score = ?1, low_confidence = ?2, last_scanned_at = ?3 WHERE id = ?4",
            params![score, low_confidence, now, page_id],
        )?;
        Ok(())
    }

    pub fn add_vector(
        &self,
        page_id: i64,
        url: &str,
        chunk: &str,
        chunk_type: &str,
        embedding: &[f32],
    ) -> Result<()> {
        let conn = self.conn.lock().unwrap();
        let embedding_bytes: Vec<u8> = embedding
            .iter()
            .flat_map(|f| f.to_le_bytes().to_vec())
            .collect();

        conn.execute(
            "INSERT INTO vectors (page_id, url, chunk, chunk_type, embedding) VALUES (?1, ?2, ?3, ?4, ?5)",
            params![page_id, url, chunk, chunk_type, embedding_bytes],
        )?;
        Ok(())
    }

    pub fn get_sites(&self) -> Result<Vec<Site>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn
            .prepare("SELECT id, name, domain, logo_url, created_at FROM sites ORDER BY created_at DESC")?;
        let site_iter = stmt.query_map([], |row| {
            Ok(Site {
                id: row.get(0)?,
                name: row.get(1)?,
                domain: row.get(2)?,
                logo_url: row.get(3)?,
                created_at: row.get(4)?,
            })
        })?;

        let mut sites = Vec::new();
        for s in site_iter {
            sites.push(s?);
        }
        Ok(sites)
    }

    pub fn get_site(&self, id: i64) -> Result<Option<Site>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt =
            conn.prepare("SELECT id, name, domain, logo_url, created_at FROM sites WHERE id = ?1")?;
        let site_iter = stmt.query_map(params![id], |row| {
            Ok(Site {
                id: row.get(0)?,
                name: row.get(1)?,
                domain: row.get(2)?,
                logo_url: row.get(3)?,
                created_at: row.get(4)?,
            })
        })?;

        if let Some(site) = site_iter.last() {
            Ok(Some(site?))
        } else {
            Ok(None)
        }
    }

    pub fn get_site_pages(&self, site_id: i64) -> Result<Vec<Page>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare("SELECT id, site_id, url, last_scanned_at, aeo_score, low_confidence FROM pages WHERE site_id = ?1 ORDER BY last_scanned_at DESC")?;
        let page_iter = stmt.query_map(params![site_id], |row| {
            Ok(Page {
                id: row.get(0)?,
                site_id: row.get(1)?,
                url: row.get(2)?,
                last_scanned_at: row.get(3)?,
                aeo_score: row.get(4)?,
                low_confidence: row.get(5)?,
            })
        })?;

        let mut pages = Vec::new();
        for p in page_iter {
            pages.push(p?);
        }
        Ok(pages)
    }

    pub fn get_page_vectors(&self, page_id: i64) -> Result<Vec<VectorEntry>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare(
            "SELECT id, page_id, url, chunk, chunk_type, embedding FROM vectors WHERE page_id = ?1",
        )?;

        let vector_iter = stmt.query_map(params![page_id], |row| {
            let embedding_bytes: Vec<u8> = row.get(5)?;
            let embedding: Vec<f32> = embedding_bytes
                .chunks_exact(4)
                .map(|chunk| {
                    let bytes: [u8; 4] = chunk.try_into().unwrap();
                    f32::from_le_bytes(bytes)
                })
                .collect();

            Ok(VectorEntry {
                id: row.get(0)?,
                page_id: row.get(1)?,
                url: row.get(2)?,
                chunk: row.get(3)?,
                chunk_type: row.get(4)?,
                embedding,
            })
        })?;

        let mut vectors = Vec::new();
        for v in vector_iter {
            vectors.push(v?);
        }
        Ok(vectors)
    }

    pub fn clear_page_vectors(&self, page_id: i64) -> Result<()> {
        let conn = self.conn.lock().unwrap();
        conn.execute("DELETE FROM vectors WHERE page_id = ?1", params![page_id])?;
        Ok(())
    }

    pub fn save_analysis(
        &self,
        page_id: i64,
        score: u32,
        breakdown: &str,
        details: &str,
    ) -> Result<()> {
        let conn = self.conn.lock().unwrap();
        let created_at = chrono::Local::now().to_rfc3339();

        conn.execute(
            "INSERT INTO analyses (page_id, score, breakdown, details, created_at) VALUES (?1, ?2, ?3, ?4, ?5)",
            params![page_id, score, breakdown, details, created_at],
        )?;
        Ok(())
    }

    pub fn get_latest_analysis(&self, page_id: i64) -> Result<Option<AnalysisRecord>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare(
            "SELECT id, page_id, score, breakdown, details, created_at FROM analyses WHERE page_id = ?1 ORDER BY created_at DESC LIMIT 1"
        )?;

        let analysis_iter = stmt.query_map(params![page_id], |row| {
            Ok(AnalysisRecord {
                id: row.get(0)?,
                page_id: row.get(1)?,
                score: row.get(2)?,
                breakdown: row.get(3)?,
                details: row.get(4).unwrap_or_default(),
                created_at: row.get(5)?,
            })
        })?;

        if let Some(analysis) = analysis_iter.last() {
            Ok(Some(analysis?))
        } else {
            Ok(None)
        }
    }

    pub fn get_analysis_history(&self, page_id: i64) -> Result<Vec<AnalysisRecord>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare(
            "SELECT id, page_id, score, breakdown, created_at FROM analyses WHERE page_id = ?1 ORDER BY created_at DESC"
        )?;

        let analysis_iter = stmt.query_map(params![page_id], |row| {
            Ok(AnalysisRecord {
                id: row.get(0)?,
                page_id: row.get(1)?,
                score: row.get(2)?,
                breakdown: row.get(3)?,
                details: row.get(4).unwrap_or_default(),
                created_at: row.get(5)?,
            })
        })?;

        let mut history = Vec::new();
        for a in analysis_iter {
            history.push(a?);
        }
        Ok(history)
    }

    pub fn get_site_vectors(&self, site_id: i64) -> Result<Vec<VectorEntry>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare(
            "SELECT v.id, v.page_id, v.url, v.chunk, v.chunk_type, v.embedding 
             FROM vectors v
             JOIN pages p ON v.page_id = p.id
             WHERE p.site_id = ?1",
        )?;

        let vector_iter = stmt.query_map(params![site_id], |row| {
            let embedding_bytes: Vec<u8> = row.get(5)?;
            let embedding: Vec<f32> = embedding_bytes
                .chunks_exact(4)
                .map(|chunk| {
                    let bytes: [u8; 4] = chunk.try_into().unwrap();
                    f32::from_le_bytes(bytes)
                })
                .collect();

            Ok(VectorEntry {
                id: row.get(0)?,
                page_id: row.get(1)?,
                url: row.get(2)?,
                chunk: row.get(3)?,
                chunk_type: row.get(4)?,
                embedding,
            })
        })?;

        let mut vectors = Vec::new();
        for v in vector_iter {
            vectors.push(v?);
        }
        Ok(vectors)
    }

    pub fn delete_site(&self, site_id: i64) -> Result<()> {
        let conn = self.conn.lock().unwrap();
        // Cascade delete (manually since SQLite FK cascade might not be enabled by default or needs PRAGMA)
        // Get pages
        let mut stmt = conn.prepare("SELECT id FROM pages WHERE site_id = ?1")?;
        let page_ids: Vec<i64> = stmt
            .query_map(params![site_id], |row| row.get(0))?
            .filter_map(Result::ok)
            .collect();

        for pid in page_ids {
            conn.execute("DELETE FROM vectors WHERE page_id = ?1", params![pid])?;
            conn.execute("DELETE FROM analyses WHERE page_id = ?1", params![pid])?;
        }
        conn.execute("DELETE FROM pages WHERE site_id = ?1", params![site_id])?;
        conn.execute("DELETE FROM sites WHERE id = ?1", params![site_id])?;
        Ok(())
    }

    pub fn get_sample_vectors(&self, limit: usize) -> Vec<serde_json::Value> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare(
            "SELECT id, url, chunk, chunk_type, embedding FROM vectors ORDER BY id DESC LIMIT ?1"
        ).unwrap();

        let rows = stmt
            .query_map(params![limit], |row| {
                let embedding_bytes: Vec<u8> = row.get(4)?;
                let embedding: Vec<f32> = embedding_bytes
                    .chunks_exact(4)
                    .map(|chunk| {
                        let bytes: [u8; 4] = chunk.try_into().unwrap();
                        f32::from_le_bytes(bytes)
                    })
                    .collect();

                Ok(serde_json::json!({
                    "id": row.get::<_, i64>(0)?,
                    "url": row.get::<_, String>(1)?,
                    "chunk": row.get::<_, String>(2)?,
                    "chunk_type": row.get::<_, String>(3)?,
                    "vector_preview": &embedding[0..10.min(embedding.len())],
                }))
            })
            .unwrap();

        rows.filter_map(Result::ok).collect()
    }
}
