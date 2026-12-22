use clap::Parser;
use json_colorizer::{FormatOptions, format_json};
use reqwest::StatusCode;
use serde_json::json;
use url::Url;

use crate::{
    DEFAULT_AUTHCAT_HOST, DEFAULT_DATACAT_HOST, authcat::get_access_token, files::get_selected_app,
};

#[derive(Parser, Debug)]
#[command(about = "Get information about the selected app.", long_about = None)]
pub struct Get {
    #[arg(short, long)]
    datacat_host: Option<String>,
}

impl Get {
    pub fn get(self) {
        let datacat_host = Url::parse(
            &self
                .datacat_host
                .unwrap_or(String::from(DEFAULT_DATACAT_HOST)),
        )
        .unwrap()
        .join("api/apps/auth")
        .unwrap();

        let app = get_selected_app();
        let auth_header = String::from("Basic ") + &app.id.to_string() + ":" + &app.apiKey;

        let client = reqwest::blocking::Client::new();
        let response = client
            .get(datacat_host.clone())
            .header("Authorization", auth_header)
            .send()
            .unwrap();

        if response.status() == StatusCode::OK {
            println!(
                "{}",
                format_json(
                    &serde_json::from_str(&response.text().unwrap()).unwrap(),
                    &FormatOptions::default()
                )
            );
        } else {
            eprintln!(
                "{} responded with {}",
                datacat_host.to_string(),
                response.status().to_string()
            );
        }
    }
}
