mod config;

use std::{collections::BTreeMap, fs, path::Path};
use config::{Config, Lock};

fn main() {
    let config_str = fs::read_to_string("./Config.toml").unwrap();
    let config: Config = toml::from_str(&config_str).unwrap();

    let mut lock = if fs::exists("./Lock.toml").unwrap() {
        let lock_str = fs::read_to_string("./Lock.toml").unwrap();
        let lock = toml::from_str(&lock_str).unwrap();

        lock
    } else {
        let files = fs::read_dir(&config.from_dir).unwrap();
        let map: BTreeMap<String, bool> = files.into_iter().map(|file| {
            (file.unwrap().file_name().into_string().unwrap(), false)
        }).collect();

        Lock {
            files: map,
        } 
    };

    for (i, (file, done)) in lock.files.clone().iter().enumerate() {
        if *done {
            println!("[{}/{}] skipping {file}", i + 1, lock.files.len());
            continue;
        }

        let suffix = "/".to_owned() + file;
        let from_path_str = config.from_dir.clone() + &suffix;
        let to_path_str = config.to_dir.clone() + &suffix;
        let from_path = Path::new(&from_path_str);
        let to_path = Path::new(&to_path_str);

        println!("from: {from_path_str}, to: {to_path_str}");

        fs::copy(from_path, to_path).unwrap();
        *lock.files.entry(file.clone()).or_insert(false) = true;
        println!("[{}/{}] copied {file}", i + 1, lock.files.len());

        let lock_str = toml::to_string(&lock).unwrap();
        fs::write("./Lock.toml", lock_str).unwrap();
    }
}
