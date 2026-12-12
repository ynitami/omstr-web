//! OCAD のコース設定ファイル（.ocd）を omstr-model の大会に読みかえる。開発用で、分岐は読まない
use omstr_model::event::{
    Control, ControlID, ControlKind, Course, CourseControl, CourseControlID, CourseElement, CourseID, Event, Underlay, UnderlayID,
    UnderlayKind,
};
use omstr_model::geodesy::GridReference;
use omstr_model::primitives::MapPoint;
use omstr_ocad::{OcadFile, OcadParameterType};

pub fn event_from_course_setting(bytes: &[u8]) -> Result<Event, String> {
    let file = OcadFile::parse(bytes).map_err(|error| format!("OCAD を読めません: {error:?}"))?;
    let parameters = file.real_world_scale_parameters().ok_or("OCAD に実座標（縮尺の設定）がありません")?;
    let mut event = Event::new("OCAD", parameters.map_scale.round() as i64);
    let mut underlay = Underlay::new(UnderlayID::new("course-setting"), UnderlayKind::Ocad, "course-setting.ocd");
    underlay.grid_reference = Some(GridReference {
        origin_easting: parameters.real_world_offset_x,
        origin_northing: parameters.real_world_offset_y,
        rotation_degrees: parameters.angle_degrees,
        map_scale: parameters.map_scale,
        epsg: parameters.epsg,
        ocad_grid: parameters.grid_and_zone,
        local_offset_easting: parameters.local_easting_offset.unwrap_or(0.0),
        local_offset_northing: parameters.local_northing_offset.unwrap_or(0.0),
    });
    event.reference_underlay_id = Some(underlay.id.clone());
    event.underlays.push(underlay);

    for object in &file.objects {
        let fields: Vec<(char, &str)> =
            object.object_string.split('\t').skip(1).filter_map(|f| Some((f.chars().next()?, &f[f.chars().next()?.len_utf8()..]))).collect();
        let field = |code: char| fields.iter().find(|(c, _)| *c == code).map(|(_, v)| *v);
        let kind = match field('Y') {
            Some("s") => ControlKind::Start,
            Some("c") => ControlKind::Control,
            Some("f") => ControlKind::Finish,
            _ => continue,
        };
        let (Some(code), Some(at)) = (field('a'), object.coordinates.first()) else { continue };
        if event.control(&ControlID::new(code)).is_none() {
            event.controls.push(Control::new(ControlID::new(code), code, kind, MapPoint::new(at.x_mm(), at.y_mm())));
        }
    }

    for parameter in file.parameter_strings_of_type(OcadParameterType::COURSE) {
        let name = parameter.first_field.clone();
        let mut course = Course::new(CourseID::new(&name), &name, event.map_scale);
        course.elements = parameter
            .fields
            .iter()
            .filter(|(code, _)| matches!(code.as_str(), "s" | "c" | "f"))
            .enumerate()
            .map(|(index, (_, code))| {
                CourseElement::Control(CourseControl::new(CourseControlID::new(format!("{name}-{index}")), ControlID::new(code)))
            })
            .collect();
        event.courses.push(course);
    }
    Ok(event)
}
