mod args;

#[cfg(feature = "notifications")]
mod notifications;

use std::{
    fs::File,
    io::{self, Read, Write},
};

use crate::args::Cli;
use chrono::Local;
use clap::Parser;
use dirs::home_dir;
use sha2::{Digest, Sha256};

fn main() {
    let cli = Cli::parse();
    let mut save_path = if let Some(home) = cli.path.or(home_dir()) {
        home
    } else {
        panic!("Could not determine save directory");
    };

    let mut buf = Vec::new();
    io::stdin().read_to_end(&mut buf).unwrap();

    let formatted_time = Local::now().format("%Y-%m-%d_%H-%M");
    let hash = hex::encode(&Sha256::digest(&buf)[..16]);

    save_path.push(format!("auto-save_{}_{}", formatted_time, hash));

    if let Some(file_type) = infer::get(&buf) {
        save_path.set_extension(file_type.extension());
    } else if std::str::from_utf8(&buf).is_ok() {
        // TODO: maybe try to infer programming language using treesitter?
        save_path.set_extension("txt");
    }

    println!("saving to {}...", save_path.to_string_lossy());

    let mut file = File::create(&save_path).unwrap();
    file.write_all(&buf).unwrap();

    #[cfg(feature = "notifications")]
    notifications::notify_saved(&save_path).ok();
}
