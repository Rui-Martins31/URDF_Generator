use super::types::MatType;

#[derive(Debug)]
pub struct Mat {
    name: String,
    material_type: MatType,
    color: Option<[f32; 4]>,        // RGBA
    texture: Option<String>,        // path to texture file
}

impl Mat {
    pub fn new(
        name: String,
        material_type: MatType,
        color: Option<[f32; 4]>,
        texture: Option<String>,
    ) -> Mat {
        Mat {
            name,
            material_type,
            color,
            texture,
        }
    }

    pub fn default() -> Mat {
        Mat {
            name: String::from("mat_default"),
            material_type: MatType::Diffuse,
            color: Option::None,
            texture: Option::None,
        }
    }

    pub fn export(&self) -> String {
        let mut _tmp_string = String::new();

        // First tag
        _tmp_string.push_str("\t<material name=\"");
        _tmp_string.push_str(self.name.as_str());
        _tmp_string.push_str("\">\n");

        // Last tag
        _tmp_string.push_str("\t</material>\n");

        return _tmp_string;
    }
}