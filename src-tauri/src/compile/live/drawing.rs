use std::collections::HashSet;

use typst::format::Complete;
use typst_layout::PagedDocument;
use typst_svg::SvgOptions;

const MAX_THREADS: usize = 8;

pub type PageSize = [f64; 2];

pub fn page_hashes(document: &PagedDocument, options: &SvgOptions<Complete>) -> Vec<String> {
    let options_key = typst::utils::hash128(&format!("{options:?}"));
    document
        .pages()
        .iter()
        .map(|page| format!("{:032x}", typst::utils::hash128(&(page, options_key))))
        .collect()
}

pub fn page_sizes(document: &PagedDocument) -> Vec<PageSize> {
    let size_of = |page: &typst_layout::Page| [page.frame.size().x.to_pt(), page.frame.size().y.to_pt()];
    document.pages().iter().map(size_of).collect()
}

pub fn missing(hashes: &[String], held: &HashSet<String>, indexes: &[usize]) -> Vec<usize> {
    let mut queued = HashSet::new();
    let is_missing = |index: &usize| hashes.get(*index).is_some_and(|hash| !held.contains(hash) && queued.insert(hash));
    indexes.iter().copied().filter(is_missing).collect()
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
    fn held_equal_and_unknown_pages_are_skipped() {
        let held = HashSet::from(["b".to_string()]);
        assert_eq!(missing(&hashes(&["a", "b", "c", "a"]), &held, &[2, 1, 0, 3, 9]), vec![2, 0]);
    }
}
