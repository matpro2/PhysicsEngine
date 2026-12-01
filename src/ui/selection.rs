//! Which item of an index is selected. No egui here, so it is testable.

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Selection<T> {
    selected: Option<T>,
}

impl<T: Copy + PartialEq> Selection<T> {
    pub fn none() -> Self {
        Self { selected: None }
    }

    pub fn selected(&self) -> Option<T> {
        self.selected
    }

    /// Selects `item`, or closes the selection if it was already selected.
    pub fn toggle(&mut self, item: T) {
        self.selected = if self.selected == Some(item) {
            None
        } else {
            Some(item)
        };
    }

    pub fn close(&mut self) {
        self.selected = None;
    }

    /// Closes the selection if the selected item does not meet `condition`.
    pub fn keep_if(&mut self, condition: impl Fn(&T) -> bool) {
        self.selected = self.selected.filter(condition);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nothing_is_selected_at_first() {
        assert_eq!(Selection::<i32>::none().selected(), None);
    }

    #[test]
    fn toggle_opens_then_closes_the_same_item() {
        let mut selection = Selection::none();
        selection.toggle(1);
        assert_eq!(selection.selected(), Some(1));
        selection.toggle(1);
        assert_eq!(selection.selected(), None);
    }

    #[test]
    fn toggle_replaces_another_item() {
        let mut selection = Selection::none();
        selection.toggle(1);
        selection.toggle(2);
        assert_eq!(selection.selected(), Some(2));
    }

    #[test]
    fn close_clears_the_selection() {
        let mut selection = Selection::none();
        selection.toggle(1);
        selection.close();
        assert_eq!(selection.selected(), None);
    }

    #[test]
    fn keep_if_only_closes_a_hidden_item() {
        let mut selection = Selection::none();
        selection.toggle(2);
        selection.keep_if(|item| item % 2 == 0);
        assert_eq!(selection.selected(), Some(2));
        selection.keep_if(|item| item % 2 == 1);
        assert_eq!(selection.selected(), None);
    }
}
