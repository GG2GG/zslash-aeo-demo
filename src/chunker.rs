use crate::crawler::PageContent;

#[derive(Debug, Clone)]
pub struct Chunk {
    pub content: String,
    pub chunk_type: ChunkType,
    pub source_url: String,
}

#[derive(Debug, Clone)]
pub enum ChunkType {
    Title,
    Heading,
    Paragraph,
    List,
}

const MIN_CHUNK_SIZE: usize = 60;
const TARGET_MIN_SIZE: usize = 200;
const TARGET_MAX_SIZE: usize = 400;

pub fn chunk_content(page: &PageContent) -> Vec<Chunk> {
    let mut chunks = Vec::new();
    
    // Add title as a chunk (always keep)
    if !page.title.is_empty() && !is_noise_chunk(&page.title) {
        chunks.push(Chunk {
            content: page.title.clone(),
            chunk_type: ChunkType::Title,
            source_url: page.url.clone(),
        });
    }
    
    // Add headings as individual chunks (H1/H2/H3 are semantic markers)
    for heading in &page.headings {
        if !is_noise_chunk(heading) && heading.len() >= MIN_CHUNK_SIZE {
            chunks.push(Chunk {
                content: heading.clone(),
                chunk_type: ChunkType::Heading,
                source_url: page.url.clone(),
            });
        }
    }
    
    // Smart grouping for paragraphs: combine until 200-400 chars
    let paragraph_chunks = group_paragraphs(&page.paragraphs, &page.url);
    chunks.extend(paragraph_chunks);
    
    // Add quality list items (combined if needed)
    let list_chunks = group_lists(&page.lists, &page.url);
    chunks.extend(list_chunks);
    
    chunks
}

/// Group paragraphs into chunks of 200-400 characters
fn group_paragraphs(paragraphs: &[String], url: &str) -> Vec<Chunk> {
    let mut chunks = Vec::new();
    let mut current_group = String::new();
    
    for para in paragraphs {
        if is_noise_chunk(para) {
            continue;
        }
        
        // If adding this paragraph would exceed max, save current and start new
        if !current_group.is_empty() && current_group.len() + para.len() > TARGET_MAX_SIZE {
            if current_group.len() >= MIN_CHUNK_SIZE {
                chunks.push(Chunk {
                    content: current_group.trim().to_string(),
                    chunk_type: ChunkType::Paragraph,
                    source_url: url.to_string(),
                });
            }
            current_group = String::new();
        }
        
        // Add separator if not first item
        if !current_group.is_empty() {
            current_group.push(' ');
        }
        current_group.push_str(para);
        
        // If we've reached a good size, save it
        if current_group.len() >= TARGET_MIN_SIZE {
            chunks.push(Chunk {
                content: current_group.trim().to_string(),
                chunk_type: ChunkType::Paragraph,
                source_url: url.to_string(),
            });
            current_group = String::new();
        }
    }
    
    // Save any remaining content
    if current_group.len() >= MIN_CHUNK_SIZE {
        chunks.push(Chunk {
            content: current_group.trim().to_string(),
            chunk_type: ChunkType::Paragraph,
            source_url: url.to_string(),
        });
    }
    
    chunks
}

/// Group list items smartly
fn group_lists(lists: &[String], url: &str) -> Vec<Chunk> {
    let mut chunks = Vec::new();
    let mut current_group = Vec::new();
    let mut current_length = 0;
    
    for item in lists {
        if is_noise_chunk(item) {
            continue;
        }
        
        // If adding would exceed max, save current
        if current_length + item.len() > TARGET_MAX_SIZE && !current_group.is_empty() {
            let combined = current_group.join("; ");
            if combined.len() >= MIN_CHUNK_SIZE {
                chunks.push(Chunk {
                    content: combined,
                    chunk_type: ChunkType::List,
                    source_url: url.to_string(),
                });
            }
            current_group.clear();
            current_length = 0;
        }
        
        current_group.push(item.clone());
        current_length += item.len();
        
        // If we've reached a good size, save it
        if current_length >= TARGET_MIN_SIZE {
            let combined = current_group.join("; ");
            chunks.push(Chunk {
                content: combined,
                chunk_type: ChunkType::List,
                source_url: url.to_string(),
            });
            current_group.clear();
            current_length = 0;
        }
    }
    
    // Save remaining
    if !current_group.is_empty() && current_length >= MIN_CHUNK_SIZE {
        let combined = current_group.join("; ");
        chunks.push(Chunk {
            content: combined,
            chunk_type: ChunkType::List,
            source_url: url.to_string(),
        });
    }
    
    chunks
}

/// Detect noise in chunks - reject low-quality content
fn is_noise_chunk(text: &str) -> bool {
    let lower = text.to_lowercase();
    
    // Explicit noise patterns
    if lower.contains("cookie") 
        || lower.contains("subscribe")
        || lower.contains("©")
        || lower.contains("login")
        || lower.contains("sign up")
        || lower.contains("newsletter") {
        return true;
    }
    
    // Too short
    if text.len() < MIN_CHUNK_SIZE {
        return true;
    }
    
    // Mostly non-alphabetic
    let alpha_count = text.chars().filter(|c| c.is_alphabetic()).count();
    if alpha_count < text.len() / 3 {
        return true;
    }
    
    false
}
