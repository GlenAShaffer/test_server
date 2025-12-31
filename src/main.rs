mod server;
mod client;
mod data_objects;

use std::env;

fn main() {
    let args: Vec<String> = env::args().collect();
    dbg!(&args);
    if !args.is_empty(){
        if args[1] == "Client" {
            client::start();
        } else if args[1] == "Server"{
            server::start();
        } else {
            panic!("Argument {} not recognized. Try 'Client' or 'Server'.", args[1]);
        }
    } else {
        server::start();
    }
}

