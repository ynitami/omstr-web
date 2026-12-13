use omstr_model::geodesy::GridReference;
use omstr_ocad::OcadFile;

pub fn ocad_grid_reference(file: &OcadFile) -> Option<GridReference> {
    let parameters = file.real_world_scale_parameters()?;
    Some(GridReference {
        origin_easting: parameters.real_world_offset_x,
        origin_northing: parameters.real_world_offset_y,
        rotation_degrees: parameters.angle_degrees,
        map_scale: parameters.map_scale,
        epsg: parameters.epsg,
        ocad_grid: parameters.grid_and_zone,
        local_offset_easting: parameters.local_easting_offset.unwrap_or(0.0),
        local_offset_northing: parameters.local_northing_offset.unwrap_or(0.0),
    })
}
