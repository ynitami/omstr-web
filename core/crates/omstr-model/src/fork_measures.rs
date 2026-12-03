use crate::event::{Course, CourseElement, Event};
use crate::forking::{referenced_forks, ForkID};

impl Event {
    pub fn forks_in_tree(&self, course: &Course) -> Vec<ForkID> {
        let mut found = Vec::new();
        self.collect_forks_in_tree(&course.elements, &mut found);
        found
    }

    fn collect_forks_in_tree(&self, elements: &[CourseElement], found: &mut Vec<ForkID>) {
        for id in referenced_forks(elements) {
            if found.contains(&id) {
                continue;
            }
            found.push(id.clone());
            if let Some(fork) = self.fork(&id) {
                for branch in &fork.branches {
                    self.collect_forks_in_tree(&branch.elements, found);
                }
            }
        }
    }
}
