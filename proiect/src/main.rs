use regex::Regex;
use serde_derive::Deserialize;
use std::collections::HashMap;
use std::fs::File;
use std::fs::OpenOptions;
use std::io::{BufReader, BufWriter, Read, Write};
use std::sync::{Arc, Mutex};
use std::thread;
use zip::ZipArchive;

#[derive(Debug, Deserialize, Clone)]
struct Article {
    id: String,
    title: String,
    text: String,
    #[serde(skip_deserializing)] 
    path: String,
}

fn main() {
    let file = File::open("cod.zip").unwrap();
    let reader = BufReader::new(file);

    let mut archive = ZipArchive::new(reader).unwrap();
    let mut articles: Vec<Article> = Vec::new();

    for i in 0..archive.len() {
        let mut file = archive.by_index(i).unwrap();
        let file_name = file.name().to_string();

        let mut contents = String::new();
        file.read_to_string(&mut contents).unwrap();

        let mut articles_in_file: Vec<Article> = match serde_json::from_str(&contents) {
            Ok(articles) => articles,
            Err(e) => {
                eprintln!("Failed to parse JSON: {}", e);
                continue;
            }
        };
        for article in &mut articles_in_file {
            article.path = file_name.clone();
        }

        articles.extend(articles_in_file);
        println!("Fisier procesat: {}", file_name);
    }

}