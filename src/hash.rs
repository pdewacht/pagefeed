use rustc_stable_hash::FromStableHash;
use rustc_stable_hash::hashers::SipHasher128Hash;
pub use rustc_stable_hash::hashers::StableSipHasher128;
use serde::{Deserialize, Serialize};

#[derive(PartialEq, Eq, Serialize, Deserialize)]
pub struct Hash128(u128);

impl FromStableHash for Hash128 {
    type Hash = SipHasher128Hash;
    fn from(SipHasher128Hash(hash): SipHasher128Hash) -> Hash128 {
        let upper: u128 = hash[0] as u128;
        let lower: u128 = hash[1] as u128;
        Hash128((upper << 64) | lower)
    }
}
