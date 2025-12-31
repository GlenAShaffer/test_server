use crate::data_objects::{RegType, RegionData, Region};
use std::time::SystemTime;

//From data function. Every region type needs to have an entry here, and a type in the RegType enum in data_objects.
pub fn from_reg_data(input_data: RegionData) -> Box<dyn Region> {
    match input_data.get_reg_type() {
        RegType::None => panic!("Cannot create region with type: None"),
        RegType::TestRegion => return Box::new(TestRegion::from_region_data(&input_data)),
    }
}

//Test region struct
pub struct TestRegion {
    pub id: usize,
    pub reg_type: RegType,
    pub super_reg_id: usize,
    pub sub_reg_ids: Vec<usize>,
    pub update_time: SystemTime
}

impl Region for TestRegion {
    fn from_region_data(data: &RegionData) -> TestRegion {
        TestRegion {
            id: data.get_id(),
            reg_type: RegType::TestRegion, //Always make sure that a structure which implements region points back to its own type.
            super_reg_id: data.get_super_reg_id(),
            sub_reg_ids: data.get_sub_reg_ids(),
            update_time: data.get_update_time()
        }
    }

    fn to_region_data(&self) -> RegionData {
        let mut reg = RegionData::new();
        reg.set_id(self.id);
        reg.set_reg_type(self.reg_type);
        reg.set_super_reg_id(self.super_reg_id);
        reg.set_sub_reg_ids(&self.sub_reg_ids);
        reg.set_update_time(self.update_time);
        reg
    }

    fn get_id(&self) -> usize {
        self.id
    }

    fn update(&mut self) {
        self.update_time = SystemTime::now();
    }
}