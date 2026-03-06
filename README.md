# Rust RPC client for Wojakcoin Core JSON-RPC

This is a Rust RPC client library for calling the Wojakcoin Core JSON-RPC API. It provides a layer of abstraction over
[rust-jsonrpc](https://github.com/apoelstra/rust-jsonrpc) and makes it easier to talk to the Wojakcoin JSON-RPC interface.

This git package compiles into two crates.
1. **wojakcoincore-rpc** - contains an implementation of an RPC client that exposes
   the Wojakcoin Core JSON-RPC APIs as Rust functions.

2. **wojakcoincore-rpc-json** - contains Rust data structures that represent
   the JSON responses from the Wojakcoin Core JSON-RPC APIs. wojakcoincore-rpc depends on this.

# Usage

Given below is an example of how to connect to the Wojakcoin Core JSON-RPC for a Wojakcoin Core node running on `localhost`
and print out the hash of the latest block.

It assumes that the node has password authentication setup, the RPC interface is enabled at port `20760` (Wojakcoin/wojakcore default)
and the node is set up to accept RPC connections.

```rust
extern crate wojakcoincore_rpc;

use wojakcoincore_rpc::{Auth, Client, RpcApi};

fn main() {
    let rpc = Client::new("http://localhost:20760",
                          Auth::UserPass("<FILL RPC USERNAME>".to_string(),
                                         "<FILL RPC PASSWORD>".to_string())).unwrap();
    let best_block_hash = rpc.get_best_block_hash().unwrap();
    println!("best block hash: {}", best_block_hash);
}
```

See `client/examples/` for more usage examples.

# Minimum Supported Rust Version (MSRV)

This library should always compile with any combination of features on **Rust 1.41.1**.
