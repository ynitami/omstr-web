use std::collections::{HashMap, HashSet};

use crate::event::{ControlID, ControlKind, Course, CourseControlID, Event};

impl Event {
    pub fn number_text(&self, course: &Course) -> HashMap<CourseControlID, String> {
        let mut ordinals: HashMap<&ControlID, Vec<usize>> = HashMap::new();
        let mut order: Vec<(&CourseControlID, &ControlID)> = Vec::new();
        let mut counter = 0;
        for course_control in course.course_controls() {
            if self.control(&course_control.control_id).map(|control| control.kind) != Some(ControlKind::Control) {
                continue;
            }
            counter += 1;
            ordinals.entry(&course_control.control_id).or_default().push(counter);
            order.push((&course_control.id, &course_control.control_id));
        }
        let mut result = HashMap::new();
        let mut seen: HashSet<&ControlID> = HashSet::new();
        for (course_control_id, control_id) in order {
            if !seen.insert(control_id) {
                continue;
            }
            let numbers = ordinals.get(control_id).map(|found| found.iter().map(usize::to_string).collect::<Vec<_>>().join("/"));
            result.insert(course_control_id.clone(), numbers.unwrap_or_default());
        }
        result
    }
}
