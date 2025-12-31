use std::fs::File;
use std::io::prelude::*;
use std::collections::HashMap;
use std::net::{TcpListener, TcpStream};
use std::thread::{self, Thread};
use std::sync::mpsc;
use std::time::{Duration, SystemTime};
use std::vec;
use serde::{Deserialize, Serialize};

use crate::data_objects::*;

mod regions;
mod features;

pub fn start() {
    //Creates a mpsc channel for the connection handler
    let (connection_tx, connection_rx) = mpsc::channel();

    //Creates a handler for incoming connections
    let handler = thread::spawn(move || {
        let listener = TcpListener::bind("127.0.0.1:8000").unwrap();
        let connection_handler = ConnectionHandler {
            listener
        };
        connection_handler.listen_for_incoming(connection_tx); //Listens for connections, passing the sender to the listen_for_incoming function.
    });

    //Creates the server instance
    let mut s = Server {
        region_map: HashMap::new(),
        user_map: HashMap::new(),
        failed_sends: Vec::new(),
        disconnected_users: Vec::new()
    };

    //Create a region using the test region struct. ooooooooooooof this is a bit complicated with the boxing.
    let r0: Box<dyn Region> = Box::new(regions::TestRegion {
        id: 0,
        reg_type: RegType::TestRegion,
        super_reg_id: 0,
        sub_reg_ids: Vec::new(),
        update_time: SystemTime::now()
    });

    //Save the region
    s.save_region(&r0);

    //loads region 0 from map folder and add it to the region map.
    s.load_and_add(0);

    //Checks for a new connection from the connection handler and sends region data
    loop {
        //Check for new connections
        match connection_rx.try_recv() {
            Ok(connection_data) => {
                println!("\r\nNew connection: {}", connection_data);
                let con: ClientConnection = match serde_json::from_str(&connection_data) {
                    Err(e) => panic!("Could not deserialize connection data: {}", e),
                    Ok(con) => con,
                }; //Deserialize the incoming connection into a client connection object

                //Add password hash checking functionality in here

                s.user_map.insert(String::to_owned(&con.username), con.create_user()); //Create a client from the connection info and add it to the server's map of clients.
            }

            Err(_e) => {}
        }

        //update regions
        s.update_all_regions();

        //Send region data to clients
        s.tcp_send_to_clients();
        
        //Update connection stats for users
        s.update_users();

        //Identify users who have been disconnected
        s.id_disconnected_users();

        //remove disconnected users
        s.remove_disconnected_users();

        thread::sleep(Duration::from_secs(1));
    }
}

struct Server {
    region_map: HashMap<usize, Box<dyn Region>>,
    user_map: HashMap<String, User>,
    failed_sends: Vec<String>,
    disconnected_users: Vec<String>
}

impl Server {
    fn add_region(&mut self, reg: Box<dyn Region>){
        self.region_map.insert(reg.get_id(), reg);
    }

    fn load_region(&self, reg_id: usize) -> Box<dyn Region>{
        let path = "./map/".to_owned() + &reg_id.to_string() + ".json"; //Generate the path from which the region will be loaded.

        let mut file = match File::open(path){
            Err(e) => panic!("Could not open region file: {}", e),
            Ok(file) => file,
        }; //Open the file from which the region will be loaded.

        let mut data = String::new();
        match file.read_to_string(&mut data){
            Err(e) => panic!("Could not read region file: {}", e),
            Ok(_) => {},
        } //Load the region's data into a string buffer.

        let reg_data: RegionData = match serde_json::from_str(&data){
            Err(e) => panic!("Could not deserialize region data: {}", e),
            Ok(reg) => reg,
        }; //Deserialize the json data into a region data struct

        let reg = regions::from_reg_data(reg_data);

        reg //Return the parsed region
    }

    fn load_and_add(&mut self, reg_id: usize){
        let reg = self.load_region(reg_id);
        self.add_region(reg);
    }

    fn save_region(&self, reg: &Box<dyn Region>){
        let reg_data = reg.to_region_data();

        let data = match serde_json::to_string(&reg_data){
            Err(e) => panic!("Could not serialize region: {}", e),
            Ok(data) => data,
        }; //Serialize the region's data into a JSON formatted string.

        let path = "./map/".to_owned() + &reg_data.get_id().to_string() + ".json"; //Generate the path to which the data should be saved.

        let mut file = match File::create(&path){
            Err(e) => panic!("Could not create region file: {}", e),
            Ok(file) => file,
        }; //Create a file to which the region data can be saved.

        match file.write_all(data.as_bytes()){
            Err(e) => panic!("Could not write region data to file: {}", e),
            Ok(()) => {},
        }; //Write the data to the file.
    }

    fn close_region(&mut self, reg_id: usize){
        self.region_map.remove(&reg_id); //Removes the region instance from the region_map
    }

    fn save_and_close_region(&mut self, reg: &Box<dyn Region>){
        self.save_region(reg);
        self.close_region(reg.get_id());
    }

    fn tcp_send_region(&self, reg: &Box<dyn Region>, user: &User) -> bool {
        let reg_data = reg.to_region_data();

        let data = match serde_json::to_string(&reg_data){
            Err(e) => panic!("Could not serialize region: {}", e),
            Ok(data) => data,
        }; //Serialize the region's data into a JSON formatted string.

        match TcpStream::connect(&user.ip_address) {
            Err (e) => {
                return false;
            },
            Ok(mut stream) => {
                let _res = stream.write_all(data.as_bytes());
                return true;
            }
        }
    }

    fn tcp_send_to_clients(&mut self) {
        for user in self.user_map.values() {
            match self.region_map.get(&user.reg_id) {
                None => panic!("Client in unloaded region {}.", user.reg_id),

                Some(reg) => {
                    let send_success = self.tcp_send_region(reg, user);
                    if !send_success {
                        self.failed_sends.push(String::to_owned(&user.username));
                    }
                }
            }
        }
    }

    fn update_users(&mut self) {
        for user in self.user_map.values_mut(){
            if self.failed_sends.contains(&user.username){
                user.increment_failed_sends();
            } else {
                user.reset_failed_sends();
            }
        }
        self.failed_sends.clear();
    }

    fn id_disconnected_users(&mut self){
        for user in self.user_map.values(){
            if user.failed_sends > 3 {
                self.disconnected_users.push(String::to_owned(&user.username));
                println!("\r\nHit failed send limit to {}", user.ip_address);
            }
        }
    }

    fn remove_disconnected_users(&mut self){
        while !self.disconnected_users.is_empty() {
            let username = self.disconnected_users.pop().unwrap();
            self.user_map.remove(&username);
            println!("{} disconnected", username);
        }
    }

    fn update_all_regions(&mut self) {
        for reg in self.region_map.values_mut() {
            reg.update();
        }
    }

    /*
    fn render(&self, reg_id: usize) {
        let result = self.region_map.get(&reg_id);

        match result{
            Some(r) => {
                r.render();
                
                self.render_partial(r.super_region);

                for sub_id in r.sub_regions.iter() {
                    self.render_partial(*sub_id);
                }

                if !r.is_root() {
                    self.render_partial_peers(r.super_region, r.id);
                }
            }
            None => {
                panic!("Region {} not found during render.", reg_id);
            }
        }
    }

    fn render_partial_peers (&self, super_id: usize, reg_id: usize) {
        let result = self.region_map.get(&super_id);

        match result{
            Some(r) => {
                for sub_id in r.sub_regions.iter() {
                    if *sub_id != reg_id {
                        self.render_partial(*sub_id);
                    }
                }
            }

            None => {
                panic!("Region {} not found during peer render.", reg_id);
            }
        }
    }

    fn render_partial(&self, reg_id: usize) {
        let result = self.region_map.get(&reg_id);

        match result{
            Some(r) => {
                r.render_partial();
            }

            None => {
                panic!("Region {} not found during partial render.", reg_id);
            }
        }
    }
    */
}

struct ConnectionHandler {
    listener: TcpListener
}

impl ConnectionHandler {
    fn listen_for_incoming (&self, sender: mpsc::Sender<String>) {
        //Handle incoming connections
        for tcp_stream in self.listener.incoming() {
            match tcp_stream {
                Ok (tcp_stream) => {
                    let _res = sender.send(self.handle_connection(tcp_stream)); //Sends the data from the connection to the server thread.
                }   
                Err(e) => panic!("Error encountered by tcp_listener: {}", e)
            }
        }
    }

    fn handle_connection(&self, mut stream: TcpStream) -> String{
        let mut contents = String::new();
        let bytes_read = stream.read_to_string(&mut contents);

        match bytes_read {
            Ok (num) => {
                return contents; //Returns the data from the connection.
            }

            Err(e) => panic!("Error encountered while reading stream: {}", e)
        }
    }
}

#[derive(Serialize, Deserialize)]
struct ClientConnection {
    username: String,
    password_hash: String,
    ip_address: String
}

const CLIENT_PORT: i32 = 8080;

impl ClientConnection {
    fn create_user(&self) -> User {
        User {
            username: String::to_owned(&self.username),
            ip_address: format!("{}:{}",self.ip_address, CLIENT_PORT),
            reg_id: 0, //This needs to be replaced with logic for finding the spawn region for the client.
            failed_sends: 0
        }
    }

}

#[derive(PartialEq, Eq)]
struct User {
    username: String,
    ip_address: String,
    reg_id: usize,
    failed_sends: u8
}

impl User {
    fn increment_failed_sends(&mut self) {
        self.failed_sends += 1;
    }

    fn reset_failed_sends(&mut self) {
        self.failed_sends = 0;
    }

    fn get_failed_sends(&self) -> u8 {
        self.failed_sends
    }
}


