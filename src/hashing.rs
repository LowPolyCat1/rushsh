use sha2::Digest;

pub fn hash_data<D: Digest>(input: &[u8]) -> String {
    let mut hasher = D::new();
    Digest::update(&mut hasher, input);
    let result = hasher.finalize();

    hex::encode(result)
}
