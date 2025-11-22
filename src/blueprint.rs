use serde::Deserialize;
use serde_json::json;

#[derive(Deserialize)]
pub struct BlueprintRequest {
    pub brand_name: String,
    pub industry: String,
    pub product_type: String,
    pub tone: String, // premium, bold, friendly
    pub target_audience: String,
}

pub fn generate_blueprint_structure(req: BlueprintRequest) -> serde_json::Value {
    let tone_instruction = match req.tone.as_str() {
        "premium" => "Use elegant, minimalist language. Focus on exclusivity and quality.",
        "bold" => "Use punchy, confident language. Focus on disruption and power.",
        "friendly" => "Use warm, conversational language. Focus on trust and community.",
        _ => "Use professional, clear language.",
    };

    json!({
        "homepage": {
            "hero": {
                "title": format!("The Ultimate {} for {}", req.product_type, req.target_audience),
                "sub": format!("Experience the future of {}. {}.", req.industry, tone_instruction),
                "bullets": [
                    "Benefit 1: High impact result",
                    "Benefit 2: Unique technology/ingredient",
                    "Benefit 3: Trust/Social proof"
                ]
            },
            "who_is_this_for": [
                format!("People who love {}", req.industry),
                format!("{} looking for quality", req.target_audience),
                "Those tired of [Competitor Pain Point]"
            ],
            "why_us": [
                "Reason 1: Superior Quality",
                "Reason 2: Ethical Sourcing",
                "Reason 3: Customer Obsession"
            ],
            "how_it_works": [
                "Step 1: Order Online",
                "Step 2: Fast Delivery",
                "Step 3: Enjoy Results"
            ],
            "comparison_block": {
                "us": ["Premium Materials", "24/7 Support", "Lifetime Warranty"],
                "others": ["Cheap Plastic", "No Support", "30 Day Warranty"]
            },
            "faq_questions": [
                format!("Is {} suitable for beginners?", req.product_type),
                "What is your return policy?",
                "How long does shipping take?",
                format!("Why is {} better than the rest?", req.brand_name),
                "Do you offer international shipping?"
            ]
        },
        "product_page": {
            "what_it_is": format!("A revolutionary {} designed to improve your life.", req.product_type),
            "how_to_use": [
                "Unbox carefully",
                "Apply/Use as directed",
                "See results instantly"
            ],
            "ingredients_materials": [
                "Material A: For durability",
                "Material B: For comfort",
                "Material C: For style"
            ],
            "benefits": [
                "Saves time",
                "Saves money",
                "Looks great"
            ],
            "faq": [
                "How do I clean it?",
                "Is it durable?"
            ]
        },
        "blog_page": {
            "recommended_topics": [
                format!("Top 10 {} Trends in 2025", req.industry),
                format!("How to Choose the Best {} for {}", req.product_type, req.target_audience),
                format!("The Science Behind {}", req.product_type),
                format!("Why {} is the Industry Leader", req.brand_name),
                "Customer Success Stories"
            ]
        }
    })
}
