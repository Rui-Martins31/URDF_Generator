use crate::backend::_config;
use crate::backend::joint::MeshDescription;
use crate::backend::types::{MeshId, Transform};

use super::types::LinkId;
use super::link::Link;
use super::joint::Joint;
use super::material::Mat;

use super::scene_loader::SceneDescriptor;

use std::fs::File;
use std::io::Write as FileWrite;
use std::fmt::Write as StringWrite;

#[derive(Debug)]
pub struct RobotModel {
    name: String,
    base_link: LinkId,
    links: Vec<Link>,
    joints: Vec<Joint>,
    materials: Vec<Mat>,
    meshes: Vec<MeshDescription>,
}

impl RobotModel {
    pub fn new(path: &str, name: String) -> RobotModel {
        // Load scene
        let scene_desc      = SceneDescriptor::new(path);

        // Initialization vars
        let mut meshes = Vec::new();
        let mut links             = Vec::new();

        // Parse meshes/links
        let raw_meshes = scene_desc.get_meshes();

        for (idx, msh) in raw_meshes.into_iter().enumerate() {
            let mesh_id = MeshId(idx);
            let link_id = LinkId(idx);
            let name    = msh.name.clone();

            meshes.push(MeshDescription::new(mesh_id, msh));

            // Link
            let link = Link::new(
                link_id,
                name,
                vec![mesh_id],
                Option::None,         // TO BE CHANGED. THESE ARE JUST DEFAULT VALUES.
                Transform::default(),   // TO BE CHANGED. THESE ARE JUST DEFAULT VALUES.
                0.0 as f32,               // TO BE CHANGED. THESE ARE JUST DEFAULT VALUES.
            );
            links.push(link);
        }

        // Return
        RobotModel {
            name: name,
            base_link: LinkId(0),
            links,
            joints: Vec::new(),
            materials: Vec::new(),
            meshes,
        }
    }

    // Setters and Getters
    pub fn add_material(&mut self, mat: Mat) {
        self.materials.push(mat);
    }

    // Debug
    pub fn print_content(&self) {
        println!("{:#?}", self);
    }

    // Export
    pub fn export(&self, path: &str) {
        // Load file
        let mut file = File::create(path).expect(_config::ERROR_FILE_FAILE_TO_WRITE);

        // First tag
        let mut _tmp_string = String::new();
        let _ = writeln!(_tmp_string, "<?xml version=\"1.0\"?>\n<robot name=\"{}\" xmlns:xacro=\"http://ros.org/wiki/xacro\">\n", self.name.as_str());
        let _ = file.write(_tmp_string.as_bytes()).expect(_config::ERROR_FILE_FAILE_TO_WRITE);
        
        // Mats
        let _ = file.write(b"\t<!-- MATERIALS -->\n").expect(_config::ERROR_FILE_FAILE_TO_WRITE);
        for _mat in self.materials.iter() {
            let _ = file.write(_mat.export().as_bytes()).expect(_config::ERROR_FILE_FAILE_TO_WRITE);
        }


        // Links
        let _ = file.write(b"\n\t<!-- LINKS -->\n").expect(_config::ERROR_FILE_FAILE_TO_WRITE);


        // Joints
        let _ = file.write(b"\n\t<!-- JOINTS -->\n").expect(_config::ERROR_FILE_FAILE_TO_WRITE);
        
        
        // Last tag
        let _ = file.write("</robot>".as_bytes()).expect(_config::ERROR_FILE_FAILE_TO_WRITE);
    }
}