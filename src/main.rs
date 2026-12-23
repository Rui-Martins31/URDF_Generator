mod backend;

use crate::backend::robot::RobotModel;
use crate::backend::material::Mat;

use crate::backend::_config;

fn main() {
    let path = _config::PATH_DIR_EXAMPLES_CUBES_DAE;

    let mut scene_desc = RobotModel::new(
        path,
        String::from(_config::EXAMPLE_ROBOT_NAME)
    );
    scene_desc.add_material(Mat::default());
    // scene_desc.print_content();
    scene_desc.export(_config::PATH_DIR_EXAMPLES_FILE_EXPORT);
}
