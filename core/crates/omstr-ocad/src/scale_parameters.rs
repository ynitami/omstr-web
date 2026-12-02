use crate::file::{OcadFile, OcadParameterType};
use crate::structures::OcadParameterString;

#[derive(Clone, Debug, PartialEq)]
pub struct OcadScaleParameters {
    pub map_scale: f64,
    pub real_world_coordinates: bool,
    pub real_world_offset_x: f64,
    pub real_world_offset_y: f64,
    pub angle_degrees: f64,
    pub real_world_grid_distance: Option<f64>,
    pub paper_grid_distance: Option<f64>,
    pub local_easting_offset: Option<f64>,
    pub local_northing_offset: Option<f64>,
    pub grid_and_zone: Option<i64>,
    pub epsg: Option<i64>,
}

impl OcadScaleParameters {
    pub fn from_parameter_string(string: &OcadParameterString) -> Option<OcadScaleParameters> {
        if string.string_type != OcadParameterType::SCALE_PARAMETERS {
            return None;
        }
        Some(OcadScaleParameters {
            map_scale: string.double('m')?,
            real_world_coordinates: string.int('r') == Some(1),
            real_world_offset_x: string.double('x').unwrap_or(0.0),
            real_world_offset_y: string.double('y').unwrap_or(0.0),
            angle_degrees: string.double('a').unwrap_or(0.0),
            real_world_grid_distance: string.double('d'),
            paper_grid_distance: string.double('g'),
            local_easting_offset: string.double('b'),
            local_northing_offset: string.double('c'),
            grid_and_zone: string.int('i'),
            epsg: string.int('e').filter(|&e| e > 0),
        })
    }
}

impl OcadFile {
    pub fn scale_parameters(&self) -> Vec<OcadScaleParameters> {
        self.parameter_strings_of_type(OcadParameterType::SCALE_PARAMETERS)
            .into_iter()
            .filter_map(OcadScaleParameters::from_parameter_string)
            .collect()
    }

    pub fn real_world_scale_parameters(&self) -> Option<OcadScaleParameters> {
        self.scale_parameters().into_iter().find(|p| p.real_world_coordinates)
    }
}
