use serde::{Deserialize, Serialize};
use std::time::SystemTime;

#[derive(Serialize, Deserialize, Copy, Clone)]
pub enum RegType {
    None,
    TestRegion
} //Every defined region type needs an entry in this enum to be constructed.

#[derive(Serialize, Deserialize)]
pub struct RegionData {
    id: usize,
    reg_type: RegType,
    super_reg_id: usize,
    sub_reg_ids: Vec<usize>,
    players: Vec<PlayerData>,
    vehicles: Vec<VehicleData>,
    creatures: Vec<CreatureData>,
    containers: Vec<ContainerData>,
    items: Vec<ItemData>,
    features: Vec<FeatureData>,
    update_time: SystemTime
}

impl Clone for RegionData {
    fn clone(&self) -> Self {
        RegionData {
            id: self.id,
            reg_type: self.reg_type,
            super_reg_id: self.super_reg_id,
            sub_reg_ids: self.sub_reg_ids.to_vec(),
            players: self.players.to_vec(),
            vehicles: self.vehicles.to_vec(),
            creatures: self.creatures.to_vec(),
            containers: self.containers.to_vec(),
            items: self.items.to_vec(),
            features: self.features.to_vec(),
            update_time: self.update_time
        }
    }
}

impl RegionData {
    //Constructor
    pub fn new() -> Self {
        RegionData {
            id: 0,
            reg_type: RegType::None,
            super_reg_id: 0,
            sub_reg_ids: Vec::new(),
            players: Vec::new(),
            vehicles: Vec::new(),
            creatures: Vec::new(),
            containers: Vec::new(),
            items: Vec::new(),
            features: Vec::new(),
            update_time: SystemTime::now()
        }
    }

    //Setters and getters

    //ID
    pub fn set_id(&mut self, id: usize) {
        self.id = id;
    }

    pub fn get_id(&self) -> usize {
        self.id
    }

    //Region type
    pub fn set_reg_type(&mut self, reg_type: RegType) {
        self.reg_type = reg_type;
    }

    pub fn get_reg_type(&self) -> RegType {
        self.reg_type
    }

    //Super Region
    pub fn set_super_reg_id(&mut self, super_reg_id: usize) {
        self.super_reg_id = super_reg_id;
    }

    pub fn get_super_reg_id(&self) -> usize {
        self.super_reg_id
    }

    //Sub Regions
    pub fn set_sub_reg_ids(&mut self, sub_reg_ids: &Vec<usize>) {
        self.sub_reg_ids = sub_reg_ids.to_vec();
    }

    pub fn get_sub_reg_ids(&self) -> Vec<usize> {
        self.sub_reg_ids.to_vec()
    }

    //Players
    pub fn set_players(&mut self, players: &Vec<PlayerData>) {
        self.players = players.to_vec();
    }

    pub fn get_players(&self) -> Vec<PlayerData> {
        self.players.to_vec()
    }

    //Vehicles
    pub fn set_vehicles(&mut self, vehicles: &Vec<VehicleData>) {
        self.vehicles = vehicles.to_vec();
    }

    pub fn get_vehicles(&self) -> Vec<VehicleData> {
        self.vehicles.to_vec()
    }

    //Creatures
    pub fn set_creatures(&mut self, creatures: &Vec<CreatureData>) {
        self.creatures = creatures.to_vec();
    }

    pub fn get_creatures(&self) -> Vec<CreatureData> {
        self.creatures.to_vec()
    }

    //Containers
    pub fn set_containers(&mut self, containers: &Vec<ContainerData>) {
        self.containers = containers.to_vec();
    }

    pub fn get_containers(&self) -> Vec<ContainerData> {
        self.containers.to_vec()
    }

    //Items
    pub fn set_items(&mut self, items: &Vec<ItemData>) {
        self.items = items.to_vec();
    }

    pub fn get_items(&self) -> Vec<ItemData> {
        self.items.to_vec()
    }

    //Features
    pub fn set_features(&mut self, features: &Vec<FeatureData>) {
        self.features = features.to_vec();
    }

    pub fn get_features(&self) -> Vec<FeatureData> {
        self.features.to_vec()
    }

    //Updatetime
    pub fn set_update_time(&mut self, update_time: SystemTime) {
        self.update_time = update_time;
    }

    pub fn get_update_time(&self) -> SystemTime {
        self.update_time
    }
}

pub trait Region {
    fn from_region_data(data: &RegionData) -> Self where Self: Sized;
    fn to_region_data(&self) -> RegionData;
    fn get_id(&self) -> usize;
    fn update(&mut self);
}

#[derive(Serialize, Deserialize)]
pub struct PlayerData {
    transform: Transform,
    rotation: Rotation,
    username: String,
    inventory: Vec<ItemData>,
    collider_path: String,
    mesh_path: String,
    texture_path: String
}

impl Clone for PlayerData {
    fn clone(&self) -> Self {
        PlayerData {
            transform: self.transform,
            rotation: self.rotation,
            username: String::to_string(&self.username),
            inventory: self.inventory.to_vec(),
            collider_path: String::to_string(&self.collider_path),
            mesh_path: String::to_string(&self.mesh_path),
            texture_path: String::to_string(&self.texture_path)
        }
    }
}

pub trait Player {
    fn to_player_data(&self) -> PlayerData;
}

#[derive(Serialize, Deserialize, Clone)]
pub struct VehicleData {
    transform: Transform,
    rotation: Rotation,
    bound_reg_id: usize,
    collider_path: String,
    mesh_path: String,
    texture_path: String
}

pub trait Vehicle {
    fn to_vehicle_data(&self) -> VehicleData;
}

#[derive(Serialize, Deserialize, Clone)]
pub struct CreatureData {
    transform: Transform,
    rotation: Rotation,
    collider_path: String,
    mesh_path: String,
    texture_path: String
}

pub trait Creature {
    fn to_creature_data(&self) -> CreatureData;
}

#[derive(Serialize, Deserialize)]
pub struct ContainerData {
    transform: Transform,
    rotation: Rotation,
    items: Vec<ItemData>,
    collider_path: String,
    mesh_path: String,
    texture_path: String
}

impl Clone for ContainerData {
    fn clone(&self) -> Self {
        ContainerData {
            transform: self.transform,
            rotation: self.rotation,
            items: self.items.to_vec(),
            collider_path: String::to_string(&self.collider_path),
            mesh_path: String::to_string(&self.mesh_path),
            texture_path: String::to_string(&self.texture_path)
        }
    }
}

pub trait Container {
    fn to_container_data(&self) -> ContainerData;
}

#[derive(Serialize, Deserialize, Clone)]
pub struct ItemData {
    transform: Transform,
    rotation: Rotation,
    mesh_path: String,
    texture_path: String
}

pub trait Item {
    fn to_item_data(&self) -> ItemData;
}

#[derive(Serialize, Deserialize, Clone)]
pub struct FeatureData {
    transform: Transform,
    rotation: Rotation,
    collider_path: String,
    mesh_path: String,
    texture_path: String
} //This is for stationary geometry that objects can interact with. Like terrain and walls and doors and such.

pub trait Feature {
    fn to_feature_data(&self) -> FeatureData;
}

#[derive(Serialize, Deserialize, Copy, Clone)]
pub struct Transform {
    x: f64,
    y: f64,
    z: f64
}

#[derive(Serialize, Deserialize, Copy, Clone)]
pub struct Rotation {
    s: f64,
    x: f64,
    y: f64,
    z: f64
} //Quaternary rotation
