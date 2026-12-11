use serde::{Deserialize, Serialize};
use std::{env, error::Error, fs};
use tokio;

const USAGE: &str = "./exe [text] -l[lang]";

#[derive(Serialize, Debug)]
struct TranslateRequest {
    text: Vec<String>,
    target_lang: String,
}
#[derive(Deserialize, Debug)]
struct Translation {
    detected_source_language: String,
    text: String,
}
#[derive(Deserialize, Debug)]
struct TranslateResponse {
    translations: Vec<Translation>,
}
fn get_api_key() -> Result<String, Box<dyn Error>> {
    let content = fs::read_to_string(".env")?;
    Ok(content.trim().to_string())
}
fn tokenizer_args(args: &[String]) -> (Vec<String>, String) {
    let mut texts: Vec<String> = Vec::new();
    let lang = String::new();
    for arg in args {
        todo!("Actualy parse the args and errors like wrong lang");
        texts.push(arg.clone());
        if arg == "-" {
            break;
        }
    }

    (texts, lang)
}
fn parse_args(args: &[String]) -> TranslateRequest {
    let tran_request: (Vec<String>, String) = tokenizer_args(args);

    TranslateRequest {
        text: tran_request.0,
        target_lang: tran_request.1,
    }
}
async fn make_request(
    api_key: &String,
    payload: &TranslateRequest,
) -> Result<TranslateResponse, Box<dyn Error>> {
    let url = "https://api-free.deepl.com/v2/translate";
    let client = reqwest::Client::new();
    let res = client
        .post(url)
        .header("Authorization", format!("DeepL-Auth-Key {api_key}"))
        .json(&payload)
        .send()
        .await?
        .error_for_status()?;
    let data: TranslateResponse = res.json().await?;
    Ok(data)
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = env::args().collect();
    let trans_request = parse_args(&args);
    println!("{:?}", trans_request);
    let api_key = get_api_key()?;
    let payload = TranslateRequest {
        text: vec!["Hello, world".to_string()],
        target_lang: "PT-BR".to_string(),
    };
    let data = make_request(&api_key, &payload)
        .await
        .expect("Error in making request");
    for trans in data.translations {
        println!("{}:{}", trans.detected_source_language, trans.text);
    }
    Ok(())
}
