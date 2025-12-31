use std::net::{TcpListener, TcpStream};
use std::io::prelude::*;
use std::io;
use serde_json::{Result, Value};
use std::io::prelude::*;

use crate::data_objects;

pub fn start() {
    let client_connection_info = r#"
    {
        "username": "user0",
        "password_hash": "testpassword",
        "ip_address":"127.0.0.1"
    }
    "#;

    let server_address = "127.0.0.1:8000";

    post_string(server_address, client_connection_info);

    let listener = TcpListener::bind("127.0.0.1:8080").unwrap();

    for tcp_stream in listener.incoming() {
        match tcp_stream {
            Err(_e) => {},
            Ok(mut tcp_stream) => {
                let mut contents = String::new();

                let bytes_read = tcp_stream.read_to_string(&mut contents);

                println!("{}\r\nBytes read: {:#?}",contents, bytes_read);
            }
        }
    }
}

fn post_string(address: &str, message: &str) {
    let opt = TcpStream::connect(address);

    match opt {
        Ok (mut stream) => {
            let _res = stream.write_all(message.as_bytes());
        }

        Err (e) => panic!("Could not connect to server: {}", e)
    }
}

fn get_input() -> String {
    let mut buffer = String::new();
    let bytes_read = io::stdin().read_line(&mut buffer);

    match bytes_read {
        Ok(_num) => {
            return buffer;
        }

        Err(e) => panic!("Could not read input: {}", e)
    }
}