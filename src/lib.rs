use serde::{Deserialize, Serialize};
use std::{env, error::Error, fs};

pub const USAGE: &str = "./deep-cli [text] -l[lang] modes[-v: --verbose, -h: --help]";

#[derive(Serialize, Debug)]
pub struct TranslateRequest {
    text: Vec<String>,
    target_lang: String,
}
#[derive(Deserialize, Debug)]
pub struct Translation {
    pub detected_source_language: String,
    pub text: String,
}
#[derive(Deserialize, Debug)]
pub struct TranslateResponse {
    pub translations: Vec<Translation>,
}
#[derive(Clone)]
pub struct Arguments {
    text: Vec<String>,
    lang: String,
    pub verbose: bool,
    pub help: bool,
}

//Read the env shell variable or read a config file
pub fn get_api_key() -> Result<String, Box<dyn Error>> {
    let content = fs::read_to_string(".env")?;
    Ok(content.trim().to_string())
}
pub fn tokenizer_args() -> Arguments {
    let mut texts: Vec<String> = Vec::new();
    let mut lang = String::from("PT-BR");
    let mut verb = false;
    let mut helper = false;

    for arg in env::args().skip(1) {
        if arg == "-v" || arg == "--verbose" {
            verb = true;
        } else if arg == "-h" || arg == "--help" {
            helper = true;
        } else if let Some(l) = arg.strip_prefix("-l") {
            if !l.is_empty() {
                lang = l.to_string();
            }
        } else {
            texts.push(arg);
        }
    }

    Arguments {
        text: texts,
        lang: lang,
        verbose: verb,
        help: helper,
    }
}
pub fn parse_args(args: Arguments) -> TranslateRequest {
    TranslateRequest {
        text: args.text,
        target_lang: args.lang,
    }
}
pub async fn make_request(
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
