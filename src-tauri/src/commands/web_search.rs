use rquest;

pub async fn search_duckduckgo(query: &str) -> String {
    let client = rquest::Client::builder()
        .build()
        .unwrap_or_default();
    
    let url = format!("https://lite.duckduckgo.com/lite/");
    let body = format!("q={}", urlencoding::encode(query));

    match client.post(&url)
        .header("Content-Type", "application/x-www-form-urlencoded")
        .body(body)
        .send().await {
            Ok(res) => {
                match res.text().await {
                    Ok(html) => {
                        let doc = scraper::Html::parse_document(&html);
                        let text = doc.root_element().text().collect::<Vec<_>>().join(" ");
                        let clean: String = text.split_whitespace().collect::<Vec<_>>().join(" ");
                        clean.chars().take(4000).collect()
                    },
                    Err(e) => format!("Error reading response: {}", e)
                }
            }
            Err(e) => format!("Error searching web: {}", e)
        }
}

pub async fn fetch_url(url: &str) -> String {
    let client = rquest::Client::builder()
        .build()
        .unwrap_or_default();
    
    match client.get(url).send().await {
        Ok(res) => {
            match res.text().await {
                Ok(html) => {
                    let doc = scraper::Html::parse_document(&html);
                    let text = doc.root_element().text().collect::<Vec<_>>().join(" ");
                    let clean: String = text.split_whitespace().collect::<Vec<_>>().join(" ");
                    clean.chars().take(8000).collect()
                }
                Err(e) => format!("Error reading response: {}", e)
            }
        }
        Err(e) => format!("Error fetching URL: {}", e)
    }
}
