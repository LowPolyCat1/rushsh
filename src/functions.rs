use crate::hashing;
use clap::ValueEnum;
use md5::Md5;
use sha2::{Sha224, Sha256, Sha384, Sha512, Sha512_224, Sha512_256};
use sha3::{Keccak224, Keccak256, Keccak384, Keccak512, Sha3_224, Sha3_256, Sha3_384, Sha3_512};

#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, ValueEnum)]
pub enum HashFunction {
    Sha256,
    Sha224,
    Sha512,
    Sha384,
    Sha512_256,
    Sha512_224,
    Blake3,
    Md5,
    Sha3_224,
    Sha3_256,
    Sha3_384,
    Sha3_512,
    Keccak224,
    Keccak256,
    Keccak384,
    Keccak512,
    Keccak256Full,
}

impl std::fmt::Display for HashFunction {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            HashFunction::Sha256 => write!(f, "sha256"),
            HashFunction::Sha224 => write!(f, "sha224"),
            HashFunction::Sha512 => write!(f, "sha512"),
            HashFunction::Sha384 => write!(f, "sha384"),
            HashFunction::Sha512_256 => write!(f, "sha512_256"),
            HashFunction::Sha512_224 => write!(f, "sha512_224"),
            HashFunction::Blake3 => write!(f, "blake3"),
            HashFunction::Md5 => write!(f, "md5"),
            HashFunction::Sha3_256 => write!(f, "sha3_256"),
            HashFunction::Sha3_224 => write!(f, "sha3_224"),
            HashFunction::Sha3_384 => write!(f, "sha3_384"),
            HashFunction::Sha3_512 => write!(f, "sha3_512"),
            HashFunction::Keccak224 => write!(f, "keccak224"),
            HashFunction::Keccak256 => write!(f, "keccak256"),
            HashFunction::Keccak384 => write!(f, "keccak384"),
            HashFunction::Keccak512 => write!(f, "keccak512"),
            HashFunction::Keccak256Full => write!(f, "keccak256_full"),
        }
    }
}

pub trait Hash {
    fn hash(&self, input: &[u8]) -> String;
    fn hash_file(&self, path: &str) -> String;
}

impl Hash for HashFunction {
    fn hash(&self, input: &[u8]) -> String {
        match self {
            HashFunction::Sha256 => hashing::hash_data::<Sha256>(input),
            HashFunction::Sha224 => hashing::hash_data::<Sha224>(input),
            HashFunction::Sha512 => hashing::hash_data::<Sha512>(input),
            HashFunction::Sha384 => hashing::hash_data::<Sha384>(input),
            HashFunction::Sha512_256 => hashing::hash_data::<Sha512_256>(input),
            HashFunction::Sha512_224 => hashing::hash_data::<Sha512_224>(input),
            HashFunction::Blake3 => blake3::hash(input).to_string(),
            HashFunction::Md5 => hashing::hash_data::<Md5>(input),
            HashFunction::Sha3_256 => hashing::hash_data::<Sha3_256>(input),
            HashFunction::Sha3_224 => hashing::hash_data::<Sha3_224>(input),
            HashFunction::Sha3_384 => hashing::hash_data::<sha3::Sha3_384>(input),
            HashFunction::Sha3_512 => hashing::hash_data::<sha3::Sha3_512>(input),
            HashFunction::Keccak224 => hashing::hash_data::<Keccak224>(input),
            HashFunction::Keccak256 => hashing::hash_data::<sha3::Keccak256>(input),
            HashFunction::Keccak384 => hashing::hash_data::<sha3::Keccak384>(input),
            HashFunction::Keccak512 => hashing::hash_data::<sha3::Keccak512>(input),
            HashFunction::Keccak256Full => hashing::hash_data::<sha3::Keccak256>(input),
        }
    }
    fn hash_file(&self, path: &str) -> String {
        match self {
            HashFunction::Sha256 => hashing::hash_file_stream::<Sha256>(path),
            HashFunction::Sha224 => hashing::hash_file_stream::<Sha224>(path),
            HashFunction::Sha512 => hashing::hash_file_stream::<Sha512>(path),
            HashFunction::Sha384 => hashing::hash_file_stream::<Sha384>(path),
            HashFunction::Sha512_256 => hashing::hash_file_stream::<Sha512_256>(path),
            HashFunction::Sha512_224 => hashing::hash_file_stream::<Sha512_224>(path),
            HashFunction::Blake3 => hashing::hash_file_blake3(path),
            HashFunction::Md5 => hashing::hash_file_stream::<Md5>(path),
            HashFunction::Sha3_256 => hashing::hash_file_stream::<Sha3_256>(path),
            HashFunction::Sha3_224 => hashing::hash_file_stream::<Sha3_224>(path),
            HashFunction::Sha3_384 => hashing::hash_file_stream::<Sha3_384>(path),
            HashFunction::Sha3_512 => hashing::hash_file_stream::<Sha3_512>(path),
            HashFunction::Keccak224 => hashing::hash_file_stream::<Keccak224>(path),
            HashFunction::Keccak256 => hashing::hash_file_stream::<Keccak256>(path),
            HashFunction::Keccak384 => hashing::hash_file_stream::<Keccak384>(path),
            HashFunction::Keccak512 => hashing::hash_file_stream::<Keccak512>(path),
            HashFunction::Keccak256Full => hashing::hash_file_stream::<Keccak256>(path),
        }
    }
}
