use dotenv::dotenv;
use reqwest::Response;
use scraper::Html;
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::collections::HashMap;
use std::env;
use std::fs;
use std::io::{self, Write};

#[derive(Debug, Serialize, Deserialize)]
struct Selectors {
    title: String,
    body: String,
    links: String,
    paragraphs: String,
    headings: String,
    cards: String,
    job_link: Option<String>,  // Selector to find the job link within a card
    job_title: Option<String>, // Selector to find the job title within a card
    company: Option<String>,   // Selector to find the company name within a card
}

#[derive(Debug, Serialize, Deserialize)]
struct Website {
    name: String,
    url: String,
    selectors: Selectors,
    keywords: Vec<String>,
}

async fn ai_summarize(content: &str) -> Result<String, Box<dyn std::error::Error>> {
    dotenv().ok();
    let api_key = env::var("OPEN_ROUTER_API_KEY").expect("OPEN_ROUTER_API_KEY not set");
    let api_key = api_key.trim();
    let client = reqwest::Client::new();
    let response = client
        .post("https://openrouter.ai/api/v1/chat/completions")
        .header("Authorization", format!("Bearer {}", api_key))
        .json(&json!({
            "model": "gpt-3.5-turbo",
            "messages": [{"role": "user", "content": format!("Please provide a brief summary of this webpage content: {}", content)}]
        }))
        .send()
        .await?
        .json::<serde_json::Value>()
        .await?;

    Ok(response["choices"][0]["message"]["content"]
        .as_str()
        .unwrap_or("Failed to get summary")
        .to_string())
}

#[derive(Debug, Serialize, Deserialize)]
struct Config {
    websites: Vec<Website>,
}

#[derive(Debug)]
struct JobCard {
    title: String,
    company: String,
    link: String,
}

#[derive(Debug)]
struct ScrapedContent {
    title: String,
    body: String,
    links: Vec<String>,
    paragraphs: Vec<String>,
    headings: Vec<String>,
    job_cards: Vec<JobCard>,
}

async fn fetch_data(url: &str) -> Result<String, reqwest::Error> {
    let client = reqwest::Client::new();
    let response = client.get(url).send().await?;
    response.text().await
}

fn extract_content(html: &str, selectors: &Selectors) -> ScrapedContent {
    let document = Html::parse_document(html);

    let title = document
        .select(&scraper::Selector::parse(&selectors.title).unwrap())
        .next()
        .map_or("".to_string(), |el| el.text().collect::<String>());

    let body = document
        .select(&scraper::Selector::parse(&selectors.body).unwrap())
        .map(|el| el.text().collect::<String>())
        .collect::<String>();

    let links = document
        .select(&scraper::Selector::parse(&selectors.links).unwrap())
        .filter_map(|el| el.value().attr("href"))
        .map(String::from)
        .collect();

    let paragraphs = document
        .select(&scraper::Selector::parse(&selectors.paragraphs).unwrap())
        .map(|el| el.text().collect::<String>())
        .collect();

    let headings = document
        .select(&scraper::Selector::parse(&selectors.headings).unwrap())
        .map(|el| el.text().collect::<String>())
        .collect();

    // Extract job cards if the selector is present
    let mut job_cards = Vec::new();
    if let Ok(cards_selector) = scraper::Selector::parse(&selectors.cards) {
        for card in document.select(&cards_selector) {
            let job_title = selectors
                .job_title
                .as_ref()
                .and_then(|selector| scraper::Selector::parse(selector).ok())
                .and_then(|selector| card.select(&selector).next())
                .map_or("Unknown Title".to_string(), |el| {
                    el.text().collect::<String>()
                });

            let company = selectors
                .company
                .as_ref()
                .and_then(|selector| scraper::Selector::parse(selector).ok())
                .and_then(|selector| card.select(&selector).next())
                .map_or("Unknown Company".to_string(), |el| {
                    el.text().collect::<String>()
                });

            let link = selectors
                .job_link
                .as_ref()
                .and_then(|selector| scraper::Selector::parse(selector).ok())
                .and_then(|selector| card.select(&selector).next())
                .and_then(|el| el.value().attr("href"))
                .map(String::from)
                .unwrap_or_else(|| {
                    // Fallback: try to find any link in the card
                    card.select(&scraper::Selector::parse("a").unwrap())
                        .filter_map(|el| el.value().attr("href"))
                        .next()
                        .map(String::from)
                        .unwrap_or_else(|| "No link found".to_string())
                });

            job_cards.push(JobCard {
                title: job_title.trim().to_string(),
                company: company.trim().to_string(),
                link,
            });
        }
    }

    ScrapedContent {
        title,
        body,
        links,
        paragraphs,
        headings,
        job_cards,
    }
}

async fn process_website(website: &Website) -> Result<(), Box<dyn std::error::Error>> {
    println!("\nProcessing website: {}", website.name);

    let html = fetch_data(&website.url).await?;
    let content = extract_content(&html, &website.selectors);

    println!("Title: {}", content.title);

    // Display job cards if any were found
    if !content.job_cards.is_empty() {
        println!("\nFound {} job listings:", content.job_cards.len());
        for (index, job) in content.job_cards.iter().enumerate() {
            println!("\nJob #{}", index + 1);
            println!("Title: {}", job.title);
            println!("Company: {}", job.company);
            println!("Link: {}", job.link);
        }
    }

    // Combine all text content for keyword search
    let full_text = format!(
        "{}\n{}\n{}\n{}\n{}",
        content.title,
        content.body,
        content.headings.join("\n"),
        content.paragraphs.join("\n"),
        content
            .job_cards
            .iter()
            .map(|job| format!("{}\n{}", job.title, job.company))
            .collect::<Vec<_>>()
            .join("\n")
    )
    .to_lowercase();

    // Check if any keywords are present
    let matching_keywords: Vec<&String> = website
        .keywords
        .iter()
        .filter(|keyword| full_text.contains(&keyword.to_lowercase()))
        .collect();

    if !matching_keywords.is_empty() {
        println!("\nFound keywords: {:?}", matching_keywords);

        // Get main content for AI summary, including job listings
        let main_content = format!(
            "{}\n\n\n{}\n\nRelevant keywords found: {:?}",
            content.title,
            content
                .job_cards
                .iter()
                .map(|job| format!("- {} at {}", job.title, job.company))
                .collect::<Vec<_>>()
                .join("\n"),
            matching_keywords
        );

        println!("\nGetting AI summary...");
        let summary = ai_summarize(&main_content).await?;
        println!("\nAI Summary:\n{}", summary);
    } else {
        println!("\nNo matching keywords found. Skipping AI summary.");
    }

    Ok(())
}

async fn get_site_data() -> Result<(), Box<dyn std::error::Error>> {
    let yaml_data = fs::read_to_string("site_info.yaml").expect("Failed to read YAML file");
    let config: Config = serde_yaml::from_str(&yaml_data).expect("Failed to parse YAML");

    for website in config.websites {
        if let Err(e) = process_website(&website).await {
            eprintln!("Error processing {}: {}", website.name, e);
        }
    }
    Ok(())
}
#[tokio::main]
async fn main() {
    if let Err(e) = get_site_data().await {
        eprintln!("Error: {}", e);
    }
}
