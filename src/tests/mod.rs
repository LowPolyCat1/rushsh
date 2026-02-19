use crate::functions::{Hash, HashFunction};

#[test]
fn test_gen_sha256() {
    let input = b"abc";
    let expected = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";
    assert_eq!(HashFunction::Sha256.hash(input), expected);
}

#[test]
fn test_gen_sha224() {
    let input = b"abc";
    let expected = "23097d223405d8228642a477bda255b32aadbce4bda0b3f7e36c9da7";
    assert_eq!(HashFunction::Sha224.hash(input), expected);
}

#[test]
fn test_gen_sha512() {
    let input = b"abc";
    let expected = "ddaf35a193617abacc417349ae20413112e6fa4e89a97ea20a9eeee64b55d39a2192992a274fc1a836ba3c23a3feebbd454d4423643ce80e2a9ac94fa54ca49f";
    assert_eq!(HashFunction::Sha512.hash(input), expected);
}

#[test]
fn test_gen_sha384() {
    let input = b"abc";
    let expected = "cb00753f45a35e8bb5a03d699ac65007272c32ab0eded1631a8b605a43ff5bed8086072ba1e7cc2358baeca134c825a7";
    assert_eq!(HashFunction::Sha384.hash(input), expected);
}

#[test]
fn test_gen_sha512_256() {
    let input = b"abc";
    let expected = "53048e2681941ef99b2e29b76b4c7dabe4c2d0c634fc6d46e0e2f13107e7af23";
    assert_eq!(HashFunction::Sha512_256.hash(input), expected);
}

#[test]
fn test_gen_sha512_224() {
    let input = b"abc";
    let expected = "4634270f707b6a54daae7530460842e20e37ed265ceee9a43e8924aa";
    assert_eq!(HashFunction::Sha512_224.hash(input), expected);
}

#[test]
fn test_gen_blake3() {
    let input = b"abc";
    let expected = "6437b3ac38465133ffb63b75273a8db548c558465d79db03fd359c6cd5bd9d85";
    assert_eq!(HashFunction::Blake3.hash(input), expected);
}

#[test]
fn test_gen_md5() {
    let input = b"abc";
    let expected = "900150983cd24fb0d6963f7d28e17f72";
    assert_eq!(HashFunction::Md5.hash(input), expected);
}

#[test]
fn test_gen_sha3_224() {
    let input = b"abc";
    let expected = "e642824c3f8cf24ad09234ee7d3c766fc9a3a5168d0c94ad73b46fdf";
    assert_eq!(HashFunction::Sha3_224.hash(input), expected);
}

#[test]
fn test_gen_sha3_256() {
    let input = b"abc";
    let expected = "3a985da74fe225b2045c172d6bd390bd855f086e3e9d525b46bfe24511431532";
    assert_eq!(HashFunction::Sha3_256.hash(input), expected);
}

#[test]
fn test_gen_sha3_384() {
    let input = b"abc";
    let expected = "ec01498288516fc926459f58e2c6ad8df9b473cb0fc08c2596da7cf0e49be4b298d88cea927ac7f539f1edf228376d25";
    assert_eq!(HashFunction::Sha3_384.hash(input), expected);
}

#[test]
fn test_gen_sha3_512() {
    let input = b"abc";
    let expected = "b751850b1a57168a5693cd924b6b096e08f621827444f70d884f5d0240d2712e10e116e9192af3c91a7ec57647e3934057340b4cf408d5a56592f8274eec53f0";
    assert_eq!(HashFunction::Sha3_512.hash(input), expected);
}

#[test]
fn test_gen_keccak224() {
    let input = b"abc";
    let expected = "c30411768506ebe1c2871b1ee2e87d38df342317300a9b97a95ec6a8";
    assert_eq!(HashFunction::Keccak224.hash(input), expected);
}

#[test]
fn test_gen_keccak256() {
    let input = b"abc";
    let expected = "4e03657aea45a94fc7d47ba826c8d667c0d1e6e33a64a036ec44f58fa12d6c45";
    assert_eq!(HashFunction::Keccak256.hash(input), expected);
}

#[test]
fn test_gen_keccak384() {
    let input = b"abc";
    let expected = "f7df1165f033337be098e7d288ad6a2f74409d7a60b49c36642218de161b1f99f8c681e4afaf31a34db29fb763e3c28e";
    assert_eq!(HashFunction::Keccak384.hash(input), expected);
}

#[test]
fn test_gen_keccak512() {
    let input = b"abc";
    let expected = "18587dc2ea106b9a1563e32b3312421ca164c7f1f07bc922a9c83d77cea3a1e5d0c69910739025372dc14ac9642629379540c17e2a65b19d77aa511a9d00bb96";
    assert_eq!(HashFunction::Keccak512.hash(input), expected);
}

#[test]
fn test_gen_keccak256full() {
    let input = b"abc";
    let expected = "4e03657aea45a94fc7d47ba826c8d667c0d1e6e33a64a036ec44f58fa12d6c45";
    assert_eq!(HashFunction::Keccak256Full.hash(input), expected);
}
