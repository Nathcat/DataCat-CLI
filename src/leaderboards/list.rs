use clap::Parser;
use json_colorizer::{FormatOptions, format_json};
use reqwest::StatusCode;
use url::Url;

use crate::{DEFAULT_DATACAT_HOST, files::get_selected_app};

#[derive(Parser, Debug)]
#[command(about = "List the leaderboards attached to the selected app.", long_about = None)]
pub struct List {
    #[arg(short, long)]
    datacat_host: Option<String>,
}

impl List {
    pub fn list(self) {
        let datacat_host = Url::parse(
            &self
                .datacat_host
                .unwrap_or(String::from(DEFAULT_DATACAT_HOST)),
        )
        .unwrap()
        .join("api/leaderboards")
        .unwrap();

        let app = get_selected_app();

        println!(
            "{}",
            format_json(
                &serde_json::from_str(
                    &reqwest::blocking::Client::new()
                        .get(datacat_host)
                        .header("Authorization", format!("Basic {}:{}", app.id, app.apiKey))
                        .send()
                        .unwrap()
                        .text()
                        .unwrap()
                )
                .unwrap(),
                &FormatOptions::default()
            )
        )
    }
}
