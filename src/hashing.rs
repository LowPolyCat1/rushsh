use sha2::Digest;
use std::fs::File;
use std::io::Read;

const BUFFER_SIZE: usize = 8192;

pub fn hash_data<D: Digest>(input: &[u8]) -> String {
    let mut hasher = D::new();
    Digest::update(&mut hasher, input);
    let result = hasher.finalize();

    hex::encode(result)
}

// I really dont like that this is duplicated but the blake3 crate has a different API and I dont want to add a dependency on the sha2 crate for blake3
pub fn hash_file_stream<D: Digest>(path: &str) -> String {
    match (|| -> std::io::Result<String> {
        let file = File::open(path)?;
        let mut reader = std::io::BufReader::new(file);
        let mut hasher = D::new();
        let mut buffer = [0; BUFFER_SIZE];

        loop {
            let bytes_read = reader.read(&mut buffer)?;
            if bytes_read == 0 {
                break;
            }
            Digest::update(&mut hasher, &buffer[..bytes_read]);
        }

        let result = hasher.finalize();
        Ok(hex::encode(result))
    })() {
        Ok(hash) => hash,
        Err(e) => {
            eprintln!("Error reading file: {}", e);
            String::new()
        }
    }
}

pub fn hash_file_blake3(path: &str) -> String {
    match (|| -> std::io::Result<String> {
        let file = File::open(path)?;
        let mut reader = std::io::BufReader::new(file);
        let mut hasher = blake3::Hasher::new();
        let mut buffer = [0; BUFFER_SIZE];

        loop {
            let bytes_read = reader.read(&mut buffer)?;
            if bytes_read == 0 {
                break;
            }
            hasher.update(&buffer[..bytes_read]);
        }

        Ok(hasher.finalize().to_string())
    })() {
        Ok(hash) => hash,
        Err(e) => {
            eprintln!("Error reading file: {}", e);
            String::new()
        }
    }
}
