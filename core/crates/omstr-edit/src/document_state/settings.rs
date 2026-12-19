use omstr_model::event::{CourseID, PurpleBlend, UnderlayDisplay, UnderlayID};
use omstr_model::event::{Event, SpecialSymbolID};
use omstr_model::symbology::CourseSymbolCatalog;
use omstr_rules::{FindingSubject, RuleFinding};

use super::DocumentState;
use crate::event_editing::{delete_course, set_climb, set_print_area, set_print_scale, set_symbol_size_percent, update_course, update_underlay};
use crate::map_press::PageMessage;

impl DocumentState {
    pub fn supported_print_scales(&self) -> Vec<i64> {
        CourseSymbolCatalog::isom2017_2().supported_print_scales().to_vec()
    }

    pub fn set_display(&mut self, id: &UnderlayID, live: bool, change: impl FnOnce(&mut UnderlayDisplay)) {
        let Some(mut underlay) = self.event.underlay(id).cloned() else { return };
        change(&mut underlay.display);
        let updated = underlay;
        if live {
            let mut edited: Event = self.event.clone();
            let _ = update_underlay(&mut edited, id, |found| {
                *found = updated;
                Ok(())
            });
            self.preview(edited);
        } else {
            let id = id.clone();
            self.perform("下絵の表示を変える", move |event, _| {
                update_underlay(event, &id, |found| {
                    *found = updated;
                    Ok(())
                })
            });
        }
    }

    pub fn set_lower_purple_position(&mut self, id: &UnderlayID, position: Option<i64>) {
        let id = id.clone();
        self.perform("紫を入れる位置を変える", move |event, _| {
            update_underlay(event, &id, |found| {
                found.lower_purple_position = position;
                Ok(())
            })
        });
    }

    pub fn set_purple_blend(&mut self, id: &UnderlayID, blend: PurpleBlend) {
        let id = id.clone();
        let name = if blend == PurpleBlend::Multiply { "紫を乗算にする" } else { "紫を差し込む" };
        self.perform(name, move |event, _| {
            update_underlay(event, &id, |found| {
                found.purple_blend = blend;
                Ok(())
            })
        });
    }

    pub fn rename_course(&mut self, name: &str) {
        let Some(id) = self.course_id.clone() else { return };
        if name.is_empty() {
            return;
        }
        let name = name.to_string();
        self.perform("コース名を変える", move |event, _| {
            update_course(event, &id, |course| {
                course.name = name;
                Ok(())
            })
        });
    }

    pub fn delete_current_course(&mut self) {
        let Some(id) = self.course_id.clone() else { return };
        self.perform("コースを消す", move |event, _| {
            delete_course(event, &id);
            Ok(())
        });
    }

    pub fn set_current_print_scale(&mut self, scale: i64) {
        let Some(id) = self.course_id.clone() else { return };
        self.perform("印刷縮尺を変える", move |event, _| set_print_scale(event, scale, &id));
    }

    pub fn set_current_symbol_size_percent(&mut self, text: &str) {
        let Some(id) = self.course_id.clone() else { return };
        let Ok(percent) = text.trim().parse::<i64>() else {
            self.message = Some(PageMessage::Failure("記号の大きさは整数の % で入れてください".to_string()));
            return;
        };
        self.perform("記号の大きさを変える", move |event, _| set_symbol_size_percent(event, percent, &id));
    }

    pub fn set_current_climb(&mut self, metres: Option<f64>) {
        let Some(id) = self.course_id.clone() else { return };
        self.perform("登距離を変える", move |event, _| set_climb(event, metres, &id));
    }

    pub fn clear_print_area(&mut self) {
        let Some(id) = self.course_id.clone() else { return };
        self.perform("印刷範囲を最初の枠に戻す", move |event, _| set_print_area(event, None, &id));
    }

    pub fn edit_selected_leg(
        &mut self,
        name: &str,
        change: impl FnOnce(&mut Event, &omstr_model::event::ControlID, &omstr_model::event::ControlID) -> Result<(), crate::event_editing::EditError>,
    ) {
        let Some((a, b)) = self.selected_leg() else { return };
        self.perform(name, move |event, _| change(event, &a, &b));
    }

    pub fn set_special_symbol_courses(&mut self, id: &SpecialSymbolID, only_current: bool) {
        let course: Option<CourseID> = self.course_id.clone();
        let id = id.clone();
        let name = if only_current { "このコースだけに出す" } else { "全コースに出す" };
        self.perform(name, move |event, _| {
            let Some(index) = event.special_symbols.iter().position(|symbol| symbol.id == id) else { return Ok(()) };
            event.special_symbols[index].courses = if only_current { course.map(|course| vec![course]) } else { None };
            Ok(())
        });
    }

    pub fn finding_title(&self, finding: &RuleFinding) -> String {
        match &finding.subject {
            FindingSubject::Leg { from, to, .. } => format!("{}→{}", self.label_of(from), self.label_of(to)),
            FindingSubject::Control(id) => self.label_of(id),
            FindingSubject::RelayClass(id) => self.event.competition_class(id).map_or("リレー".to_string(), |found| found.name.clone()),
            FindingSubject::Fork(id) => format!("分岐 {}", self.event.fork_label(id)),
        }
    }
}
