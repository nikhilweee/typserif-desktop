use std::collections::HashSet;

use typst::format::Complete;
use typst_layout::PagedDocument;
use typst_svg::SvgOptions;

const MAX_THREADS: usize = 8;

pub struct DrawingOrder {
    pub visible: Vec<usize>,
    pub remaining: Vec<usize>,
}

pub fn page_hashes(document: &PagedDocument, options: &SvgOptions<Complete>) -> Vec<String> {
    let options_key = typst::utils::hash128(&format!("{options:?}"));
    document
        .pages()
        .iter()
        .map(|page| format!("{:032x}", typst::utils::hash128(&(page, options_key))))
        .collect()
}

pub fn drawing_order(hashes: &[String], held: &HashSet<String>, visible_pages: &[usize]) -> DrawingOrder {
    let mut queued = HashSet::new();
    let visible_first = visible_pages.iter().filter_map(|page| page.checked_sub(1)).filter(|&index| index < hashes.len());
    let mut missing = |index: &usize| !held.contains(&hashes[*index]) && queued.insert(hashes[*index].clone());
    let visible = visible_first.filter(&mut missing).collect();
    let remaining = (0..hashes.len()).filter(&mut missing).collect();
    DrawingOrder { visible, remaining }
}

pub fn draw(document: &PagedDocument, options: &SvgOptions<Complete>, indices: &[usize]) -> Vec<(usize, String)> {
    let draw_page = |index: usize| (index, typst_svg::svg(&document.pages()[index], options));
    let threads = std::thread::available_parallelism().map_or(1, |count| count.get()).min(MAX_THREADS).min(indices.len());
    if threads <= 1 {
        return indices.iter().map(|&index| draw_page(index)).collect();
    }
    std::thread::scope(|scope| {
        let workers: Vec<_> = (0..threads)
            .map(|worker| scope.spawn(move || indices.iter().skip(worker).step_by(threads).map(|&index| draw_page(index)).collect::<Vec<_>>()))
            .collect();
        workers
            .into_iter()
            .flat_map(|worker| worker.join().expect("drawing a page failed"))
            .collect()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hashes(names: &[&str]) -> Vec<String> {
        names.iter().map(|name| name.to_string()).collect()
    }

    #[test]
    fn visible_pages_come_first_and_held_pages_are_skipped() {
        let held = HashSet::from(["b".to_string()]);
        let order = drawing_order(&hashes(&["a", "b", "c", "d"]), &held, &[2, 3]);
        assert_eq!((order.visible, order.remaining), (vec![2], vec![0, 3]));
    }

    #[test]
    fn equal_pages_are_drawn_once_and_missing_pages_are_ignored() {
        let order = drawing_order(&hashes(&["a", "a", "b"]), &HashSet::new(), &[0, 1, 9]);
        assert_eq!((order.visible, order.remaining), (vec![0], vec![2]));
    }
}
