const WHOLE_DOCUMENT_PAGES: usize = 40;
const PAGES_AROUND_VIEW: usize = 10;

#[derive(Default)]
pub struct View {
    visible: Vec<usize>,
    whole: bool,
}

impl View {
    pub fn look_at(&mut self, page_numbers: &[usize]) {
        self.visible = page_numbers.iter().filter_map(|number| number.checked_sub(1)).collect();
    }

    pub fn want_whole(&mut self, whole: bool) {
        self.whole = whole;
    }

    pub fn visible(&self, page_count: usize) -> Vec<usize> {
        let mut visible: Vec<usize> = self.visible.iter().copied().filter(|&index| index < page_count).collect();
        if page_count > 0 {
            visible.push(0);
        }
        visible
    }

    pub fn wanted(&self, page_count: usize) -> Vec<usize> {
        let seen: Vec<usize> = self.visible.iter().copied().filter(|&index| index < page_count).collect();
        let distance = |index: usize| seen.iter().map(|&page| page.abs_diff(index)).min().unwrap_or(index);
        let loads_whole = self.whole || page_count <= WHOLE_DOCUMENT_PAGES;
        let mut wanted: Vec<usize> = (0..page_count).filter(|&index| loads_whole || distance(index) <= PAGES_AROUND_VIEW).collect();
        wanted.sort_by_key(|&index| distance(index));
        wanted
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn large_documents_only_want_pages_near_the_view() {
        let mut view = View::default();
        view.look_at(&[21, 22, 900]);
        assert_eq!(view.visible(300), vec![20, 21, 0]);
        assert_eq!(view.wanted(40).len(), 40);
        let mut near = view.wanted(300);
        assert_eq!(near[..2], [20, 21]);
        near.sort();
        assert_eq!(near, (10..=31).collect::<Vec<_>>());
        view.look_at(&[1, 200]);
        assert_eq!(view.wanted(300).len(), 11 + 21);
        view.want_whole(true);
        assert_eq!(view.wanted(300).len(), 300);
        assert!(view.wanted(0).is_empty() && view.visible(0).is_empty());
    }
}
