// To the extent possible under law, the author(s) have dedicated all
// copyright and related and neighboring rights to this software to
// the public domain worldwide. This software is distributed without
// any warranty.
//
// You should have received a copy of the CC0 Public Domain Dedication
// along with this software.
// If not, see <http://creativecommons.org/publicdomain/zero/1.0/>.
//

//! # Rust Client for Wojakcoin Core API
//!
//! This is a client library for the Wojakcoin Core JSON-RPC API.
//!

#![crate_name = "wojakcoincore_rpc"]
#![crate_type = "rlib"]

#[macro_use]
extern crate log;
#[allow(unused)]
#[macro_use] // `macro_use` is needed for v1.24.0 compilation.
extern crate serde;

pub extern crate jsonrpc;

pub extern crate wojakcoincore_rpc_json;
pub use crate::json::nintondo_wojakcoin as wojakcoin;
pub use wojakcoincore_rpc_json as json;
use json::nintondo_wojakcoin::consensus::{Decodable, ReadExt};
use json::nintondo_wojakcoin::hashes::hex::HexIterator;

mod client;
mod error;
mod queryable;

pub use crate::client::*;
pub use crate::error::Error;
pub use crate::queryable::*;

fn deserialize_hex<T: Decodable>(hex: &str) -> Result<T> {
    let mut reader = HexIterator::new(&hex)?;
    let object = Decodable::consensus_decode(&mut reader)?;
    if reader.read_u8().is_ok() {
        Err(Error::BitcoinSerialization(wojakcoin::consensus::encode::Error::ParseFailed(
            "data not consumed entirely when explicitly deserializing",
        )))
    } else {
        Ok(object)
    }
}
