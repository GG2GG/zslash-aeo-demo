use anyhow::Result;
use scraper::{Html, Selector, ElementRef};

#[derive(Debug, Clone)]
pub struct PageContent {
    pub url: String,
    pub title: String,
    pub headings: Vec<String>,
    pub paragraphs: Vec<String>,
    pub lists: Vec<String>,
}

pub async fn crawl_website(url: &str) -> Result<PageContent> {
    // Fetch HTML
    let response = reqwest::get(url).await?;
    let html = response.text().await?;
    
    // Parse HTML
    let document = Html::parse_document(&html);
    
    // Remove noise elements before extraction
    let cleaned_doc = clean_document(&document);
    
    // Extract title
    let title = extract_title(&cleaned_doc);
    
    // Extract headings from semantic areas only
    let headings = extract_headings(&cleaned_doc);
    
    // Extract paragraphs (filtered)
    let paragraphs = extract_paragraphs(&cleaned_doc);
    
    // Extract lists
    let lists = extract_lists(&cleaned_doc);
    
    Ok(PageContent {
        url: url.to_string(),
        title,
        headings,
        paragraphs,
        lists,
    })
}

fn clean_document(document: &Html) -> Html {
    // Note: scraper doesn't support mutation, so we work with the original
    // But we'll be selective in our extraction
    document.clone()
}

/// Check if an element or its ancestors should be excluded
fn should_exclude(element: &ElementRef) -> bool {
    // Check element's own tag
    let tag = element.value().name();
    if matches!(tag, "nav" | "footer" | "header" | "script" | "style" | "aside") {
        return true;
    }
    
    // Check for noise classes/ids
    if let Some(class) = element.value().attr("class") {
        let class_lower = class.to_lowercase();
        if class_lower.contains("nav") 
            || class_lower.contains("footer")
            || class_lower.contains("header")
            || class_lower.contains("cookie")
            || class_lower.contains("banner")
            || class_lower.contains("advertisement")
            || class_lower.contains("sidebar")
            || class_lower.contains("menu") {
            return true;
        }
    }
    
    if let Some(id) = element.value().attr("id") {
        let id_lower = id.to_lowercase();
        if id_lower.contains("nav") 
            || id_lower.contains("footer")
            || id_lower.contains("header")
            || id_lower.contains("cookie")
            || id_lower.contains("sidebar") {
            return true;
        }
    }
    
    false
}

fn extract_title(document: &Html) -> String {
    let selector = Selector::parse("title").unwrap();
    document
        .select(&selector)
        .next()
        .map(|el| el.text().collect::<String>().trim().to_string())
        .unwrap_or_else(|| "Untitled".to_string())
}

fn extract_headings(document: &Html) -> Vec<String> {
    let mut headings = Vec::new();
    
    // Prioritize headings from main content areas
    let content_selectors = vec![
        "main h1, main h2, main h3",
        "article h1, article h2, article h3",
        ".content h1, .content h2, .content h3",
        ".post h1, .post h2, .post h3",
        "h1, h2, h3",  // Fallback to all headings
    ];
    
    for selector_str in content_selectors {
        if let Ok(selector) = Selector::parse(selector_str) {
            for element in document.select(&selector) {
                if !should_exclude(&element) {
                    let text = element.text().collect::<String>().trim().to_string();
                    if !text.is_empty() && !is_noise_text(&text) {
                        if !headings.contains(&text) {
                            headings.push(text);
                        }
                    }
                }
            }
            if !headings.is_empty() {
                break;  // Stop if we found headings in semantic areas
            }
        }
    }
    
    headings
}

fn extract_paragraphs(document: &Html) -> Vec<String> {
    let mut paragraphs = Vec::new();
    
    // Prioritize paragraphs from main content
    let selectors = vec![
        "main p",
        "article p",
        ".content p",
        ".post p",
        "p",
    ];
    
    for selector_str in selectors {
        if let Ok(selector) = Selector::parse(selector_str) {
            for element in document.select(&selector) {
                if !should_exclude(&element) {
                    let text = element.text().collect::<String>().trim().to_string();
                    // Filter: must be substantial and not noise
                    if text.len() > 30 && !is_noise_text(&text) {
                        if !paragraphs.contains(&text) {
                            paragraphs.push(text);
                        }
                    }
                }
            }
            if !paragraphs.is_empty() {
                break;
            }
        }
    }
    
    paragraphs
}

fn extract_lists(document: &Html) -> Vec<String> {
    let selector = Selector::parse("main li, article li, .content li, li").unwrap();
    document
        .select(&selector)
        .filter(|el| !should_exclude(el))
        .map(|el| el.text().collect::<String>().trim().to_string())
        .filter(|text| !text.is_empty() && !is_noise_text(text))
        .collect::<Vec<_>>()
        .into_iter()
        .collect::<std::collections::HashSet<_>>()  // Deduplicate
        .into_iter()
        .collect()
}

/// Detect and reject common noise patterns
fn is_noise_text(text: &str) -> bool {
    let lower = text.to_lowercase();
    
    // Reject if contains noise keywords
    if lower.contains("cookie") 
        || lower.contains("subscribe")
        || lower.contains("newsletter")
        || lower.contains("sign up")
        || lower.contains("log in")
        || lower.contains("login")
        || lower.contains("©")
        || lower.contains("copyright")
        || lower.contains("all rights reserved")
        || lower.starts_with("skip to")
        || lower.starts_with("menu") {
        return true;
    }
    
    // Reject if mostly special characters
    let alpha_count = text.chars().filter(|c| c.is_alphabetic()).count();
    if alpha_count < text.len() / 2 {
        return true;
    }
    
    false
}
