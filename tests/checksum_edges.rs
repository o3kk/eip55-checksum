#[path = "../src/keccak.rs"]
mod keccak;

#[path = "../src/checksum.rs"]
mod checksum;

use checksum::{checksum as apply, is_checksummed};

#[test]
fn zero_address_has_no_letters() {
    let zero = "0x0000000000000000000000000000000000000000";
    assert_eq!(apply(zero).unwrap(), zero);
}

#[test]
fn uppercase_input_is_normalised() {
    let input = "0XFB6916095CA1DF60BB79CE92CE3EA74C37C5D359";
    assert_eq!(apply(input).unwrap(), "0xfB6916095ca1df60bB79Ce92cE3Ea74c37c5d359");
}

#[test]
fn wrong_mixed_case_is_rejected() {
    let bad = "0xFB6916095ca1df60bB79Ce92cE3Ea74c37c5d359";
    assert!(!is_checksummed(bad).unwrap());
}
