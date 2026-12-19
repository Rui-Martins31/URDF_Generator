mod backend;

use crate::backend::robot::RobotModel;
use crate::backend::material::Mat;

fn main() {
    let path = "example/pile_of_cubes/pile_of_cubes.dae";

    let mut scene_desc = RobotModel::new(
        path,
        String::from("test_robot_name")
    );
    scene_desc.add_material(Mat::default());
    // scene_desc.print_content();
    scene_desc.export("example/urdf/urdf_export.urdf");
}
