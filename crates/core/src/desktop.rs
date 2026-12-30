//! Grouping real Desktop items into clean collapsible Glass Shelves. Pure logic, no OS code.
use crate::apps::{self, AppInfo, Category};
use crate::config::DesktopSort;
use crate::removal::Remove;
use std::collections::HashSet;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DesktopItem {
    pub name: String,
    pub path: String,
    pub is_dir: bool,
    pub is_link: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ShelfKind {
    Apps,
    Folders,
    Files,
}

impl ShelfKind {
    pub const ALL: [ShelfKind; 3] = [ShelfKind::Apps, ShelfKind::Folders, ShelfKind::Files];

    pub fn key(self) -> &'static str {
        match self {
            ShelfKind::Apps => "apps",
            ShelfKind::Folders => "folders",
            ShelfKind::Files => "files",
        }
    }
}

/// Classifies a single desktop entry into Apps, Folders, or Files.
pub fn classify(item: &DesktopItem) -> ShelfKind {
    if item.is_dir {
        return ShelfKind::Folders;
    }
    let lower = item.path.to_ascii_lowercase();
    if item.is_link || [".lnk", ".url", ".exe", ".appref-ms", ".bat", ".cmd"].iter().any(|e| lower.ends_with(e)) {
        return ShelfKind::Apps;
    }
    ShelfKind::Files
}

fn cat_rank(item: &DesktopItem) -> usize {
    let cat = apps::categorize(AppInfo { id: &item.path, name: &item.name, target: &item.path, remove: &Remove::No });
    Category::GROUPS.iter().position(|c| *c == cat).unwrap_or(Category::GROUPS.len())
}

/// Filters junk/duplicates/hidden paths, sorts by name or category, and groups items into non-empty shelves.
pub fn group_filtered(items: &[DesktopItem], hidden: &[String], sort: DesktopSort) -> Vec<(ShelfKind, Vec<usize>)> {
    let mut seen = HashSet::new();
    let mut buckets: [Vec<usize>; 3] = Default::default();
    for (idx, item) in items.iter().enumerate() {
        let name = item.name.trim();
        if name.is_empty() || name.eq_ignore_ascii_case("desktop.ini") || name.eq_ignore_ascii_case("thumbs.db") {
            continue;
        }
        if hidden.iter().any(|h| h.eq_ignore_ascii_case(&item.path)) {
            continue;
        }
        let dedup = format!("{}:{}", item.is_dir as u8, name.to_ascii_lowercase());
        if !seen.insert(dedup) {
            continue;
        }
        let kind = classify(item);
        let slot = match kind {
            ShelfKind::Apps => 0,
            ShelfKind::Folders => 1,
            ShelfKind::Files => 2,
        };
        buckets[slot].push(idx);
    }
    for (slot, list) in buckets.iter_mut().enumerate() {
        if slot == 0 && sort == DesktopSort::Category {
            list.sort_by(|&a, &b| {
                cat_rank(&items[a]).cmp(&cat_rank(&items[b])).then_with(|| items[a].name.to_ascii_lowercase().cmp(&items[b].name.to_ascii_lowercase())).then_with(|| items[a].path.cmp(&items[b].path))
            });
        } else {
            list.sort_by(|&a, &b| items[a].name.to_ascii_lowercase().cmp(&items[b].name.to_ascii_lowercase()).then_with(|| items[a].path.cmp(&items[b].path)));
        }
    }
    ShelfKind::ALL.into_iter().zip(buckets).filter(|(_, list)| !list.is_empty()).collect()
}

/// Convenience wrapper with no hidden items and alphabetical sorting.
pub fn group(items: &[DesktopItem]) -> Vec<(ShelfKind, Vec<usize>)> {
    group_filtered(items, &[], DesktopSort::Name)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(name: &str, path: &str, is_dir: bool, is_link: bool) -> DesktopItem {
        DesktopItem { name: name.into(), path: path.into(), is_dir, is_link }
    }

    #[test]
    fn groups_sorts_and_deduplicates_desktop_items() {
        let items = [
            item("desktop.ini", r"C:\Users\u\Desktop\desktop.ini", false, false),
            item("Photos", r"C:\Users\u\Desktop\Photos", true, false),
            item("Discord", r"C:\Users\u\Desktop\Discord.lnk", false, true),
            item("Discord", r"C:\Users\Public\Desktop\Discord.lnk", false, true),
            item("Blender", r"C:\Users\Public\Desktop\Blender.lnk", false, true),
            item("notes.txt", r"C:\Users\u\Desktop\notes.txt", false, false),
        ];
        let g = group(&items);
        assert_eq!(g.len(), 3);
        assert_eq!(g[0].0, ShelfKind::Apps);
        assert_eq!(g[0].1.iter().map(|&i| items[i].name.as_str()).collect::<Vec<_>>(), vec!["Blender", "Discord"]);
        assert_eq!(g[1].0, ShelfKind::Folders);
        assert_eq!(g[1].1, vec![1]);
        assert_eq!(g[2].0, ShelfKind::Files);
        assert_eq!(g[2].1, vec![5]);
    }

    #[test]
    fn hides_selected_paths_and_sorts_apps_by_category() {
        let items = [
            item("Steam", r"C:\Users\u\Desktop\Steam.lnk", false, true),
            item("Google Chrome", r"C:\Users\u\Desktop\Google Chrome.lnk", false, true),
            item("Adobe Photoshop", r"C:\Users\u\Desktop\Adobe Photoshop.lnk", false, true),
            item("wget.exe", r"C:\Users\u\Desktop\wget.exe", false, false),
        ];
        let hidden = vec![r"C:\Users\u\Desktop\wget.exe".to_string()];
        let g = group_filtered(&items, &hidden, DesktopSort::Category);
        assert_eq!(g.len(), 1);
        let names: Vec<_> = g[0].1.iter().map(|&i| items[i].name.as_str()).collect();
        // Creative (Photoshop) -> Browsers (Chrome) -> Games (Steam); wget.exe hidden.
        assert_eq!(names, vec!["Adobe Photoshop", "Google Chrome", "Steam"]);
    }
}
