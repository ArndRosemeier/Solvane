//! Lessons earned out in the world. The same index tells the trainer, the
//! scribe and characters returning from old saves where the lesson belongs.
use super::*;

impl QuestDef {
    pub fn for_calling(&self, class: &str) -> bool {
        self.requires.class.as_deref().is_none_or(|c| c == class)
    }
}

impl QuestBook {
    pub(super) fn index_lessons(&mut self, rules: &Rules) -> Result<(), LoadError> {
        for (i, q) in self.file.quests.iter().enumerate() {
            let Some(id) = q.teaches.as_deref() else { continue };
            let err = |why: &str| LoadError(format!("quest `{}`: {why}", q.id));
            let class = q.requires.class.as_deref().ok_or_else(|| err("a lesson needs a class"))?;
            let spell = rules.class_ability(class, id).map_err(|e| err(&e.0))?;
            if q.daily || q.requires.level != spell.level || spell.level <= 1 {
                return Err(err("a lesson must open once, at its training level"));
            }
            let master = self.person(&q.giver).expect("giver checked");
            let hall = rules.hall_of(class).ok_or_else(|| err("no hall for lesson"))?.0;
            if master.hall.as_deref() != Some(hall) || self.turn_in_of(q) != q.giver {
                return Err(err("take and return a lesson at the class trainer"));
            }
            let lessons = self.lessons.entry(class.to_owned()).or_default();
            if lessons.insert(id.to_owned(), i).is_some() {
                return Err(err("another quest already teaches this lesson"));
            }
        }
        Ok(())
    }

    /// The unique lesson and its trainer, indexed together by the quest catalogue.
    pub fn field_lesson(&self, class: &str, ability: &str) -> Option<(&QuestDef, &Person)> {
        let q = &self.file.quests[*self.lessons.get(class)?.get(ability)?];
        Some((q, self.person(&q.giver)?))
    }

    pub fn field_teacher(&self, class: &str, ability: &str) -> Option<&Person> {
        self.field_lesson(class, ability).map(|(_, teacher)| teacher)
    }

    /// All the calling's quest lessons and the quest that teaches each.
    pub fn field_lessons(&self, class: &str) -> impl Iterator<Item = (&str, &QuestDef)> {
        self.lessons.get(class).into_iter().flatten()
            .map(|(ability, &i)| (ability.as_str(), &self.file.quests[i]))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_calling_has_a_field_lesson_at_its_own_hall() {
        let (rules, book) = catalogue();
        for class in rules.classes.keys() {
            let (id, q) = book.field_lessons(class).next().unwrap();
            let teacher = book.field_teacher(class, id).unwrap();
            assert_eq!(teacher.town, "cinderwick");
            assert_eq!(q.requires.level, 12);
            let log = QuestLog::default();
            let access = Access { class, level: 12, ..Default::default() };
            assert!(book.can_take(&log, &q.id, access).is_ok());
            assert!(book.can_take(&log, &q.id, 12).is_err());
            assert!(book.can_take(&log, &q.id, Access { level: 11, ..access }).is_err());
        }
    }

    #[test]
    fn a_field_lesson_needs_the_right_hall_and_a_real_castable_spell() {
        let (rules, book) = catalogue();
        let mut file = book.file.clone();
        let i = file.quests.iter().position(|q| q.teaches.is_some()).unwrap();
        let mut wrong = file.clone();
        wrong.quests[i].teaches = Some("imaginary".into());
        assert!(QuestBook::new(wrong, rules).is_err());
        file.quests[i].requires.class = None;
        assert!(QuestBook::new(file, rules).is_err());
    }
}
