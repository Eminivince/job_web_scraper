# Web Scraper with AI Analysis

A Rust-based web scraper that combines web scraping with AI analysis to find and analyze job listings. (This is a minimal viable product - MVP - version.)

## Features

- Scrapes job listings from configured websites
- Uses AI to analyze and summarize job content
- Configurable through YAML files
- Keyword-based filtering
- Supports multiple job boards

## Setup

1. Clone the repository
2. Create a `.env` file with your OpenRouter API key:

```
OPEN_ROUTER_API_KEY=your-api-key-here
```

3. Configure your target websites in `site_info.yaml`:

```yaml
websites:
  - name: "Website Name"
    url: "https://example.com/jobs"
    keywords:
      - "developer"
      - "software engineer"
      - "programmer"
```

## Dependencies

Make sure you have Rust installed, then install the project dependencies:

```bash
cargo build
```

## Running the Scraper

```bash
cargo run
```

## Configuration

### YAML Structure

The `site_info.yaml` file controls which websites to scrape and what keywords to look for:

- `name`: Display name for the website
- `url`: The URL to scrape
- `keywords`: List of keywords to match in job listings

## Output

The scraper will:

1. Process each configured website
2. Extract relevant content
3. Use AI to analyze the content for job listings
4. Match against provided keywords
5. Output structured information about found jobs including:
   - Job titles
   - Company names
   - Salary information (if available)
   - Location/remote status
   - Key requirements

## Error Handling

The scraper includes robust error handling for:

- Network issues
- Invalid URLs
- API rate limits
- Parsing errors
