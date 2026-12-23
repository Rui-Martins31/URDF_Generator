use std::fmt::Write;

use super::_config;

#[derive(Debug)]
pub struct Mat {
    name: String,
    color: Option<[f32; 4]>,        // RGBA (each in the range [0, 1])
    texture: Option<String>,        // path to texture file
}

impl Mat {
    /* Initialize */
    pub fn new(
        name: String,
        color: Option<[f32; 4]>,
        texture: Option<String>,
    ) -> Mat {
        Mat {
            name,
            color,
            texture,
        }
    }

    pub fn default() -> Mat {
        Mat {
            name:    String::from(_config::DEFAULT_MAT),
            color:   Option::Some([0.5,0.5,0.5,0.5]),
            texture: Option::Some(String::from(_config::PATH_DIR_EXAMPLES)),
        }
    }

    /* Export */
    pub fn export(&self) -> String {
        let mut _tmp_string = String::new();

        // First tag
        let _ = write!(_tmp_string, "\t<material name=\"{}\">\n", self.name.as_str());

        // Color tag
        if let Some(_color) = self.color {
            let _ = write!(_tmp_string, "\t\t<color rgba=\"{} {} {} {}\"/>\n",
                        _color[0],
                        _color[1],
                        _color[2],
                        _color[3],
                    );
        }

        // Texture tag
        if let Some(_texture) = &self.texture {
            let _ = write!(_tmp_string, "\t\t<texture filename=\"{}\"/>\n", _texture);
        }

        // Last tag
        _tmp_string.push_str("\t</material>\n");

        return _tmp_string;
    }
}