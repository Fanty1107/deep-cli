use deep_trl::{USAGE, get_api_key, make_request, parse_args, tokenizer_args};
use std::{error::Error, process::exit};
use tokio;

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let args = tokenizer_args();
    if args.help {
        println!("{}", USAGE);
        exit(0);
    }
    let payload = parse_args(args.clone());
    let api_key = match get_api_key() {
        Ok(value) => value,
        Err(e) => {
            eprintln!("Error: {}", e);
            std::process::exit(1);
        }
    };
    let data = make_request(&api_key, &payload)
        .await
        .expect("[Error] in making request");

    if args.verbose {
        for trans in data.translations {
            println!(
                "Detected Language: {}\nText: {}",
                trans.detected_source_language, trans.text
            );
        }
    } else {
        for translate in data.translations {
            println!("{}", translate.text);
        }
    }
    Ok(())
}
