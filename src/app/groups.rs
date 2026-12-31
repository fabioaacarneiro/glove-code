//! The groups of tabs side by side (the splits of the VS Code): each group has its own strip
//! of tabs and shows one of them; the groups divide the area of the editor in a tree of
//! splits, side by side or one over the other, each line between them dragged to resize.
//! A tab dragged to the edge of a group opens a new group there; to the middle of another
//! group, or to its strip, it moves there. The tabs themselves stay in `App::tabs` (one tab
//! is in one group); a group keeps only their ids, in the order of its strip.

use super::tabbar::TabBar;
use crate::core::session::Layout;
use glove_ui::Rect;

/// Where a dragged tab opens a new group, beside the one under the mouse.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Left,
    Right,
    Top,
    Bottom,
}

pub enum Node {
    Leaf(u32),
    /// `row`: the two side by side (else one over the other); `ratio`: the share of `a`.
    Split { row: bool, ratio: f32, a: Box<Node>, b: Box<Node> },
}

pub struct Group {
    pub id: u32,
    pub tabs: Vec<u64>,
    pub active: Option<u64>,
    pub bar: TabBar,
    /// Where it was drawn the last frame (its strip of tabs included).
    pub rect: Rect,
}

impl Group {
    fn new(id: u32) -> Self {
        Group { id, tabs: Vec::new(), active: None, bar: TabBar::default(), rect: Rect::new(0.0, 0.0, 0.0, 0.0) }
    }
}

/// A line between two groups: the path to its split in the tree, where it is, and the size
/// of the split along it (to turn the mouse into a ratio).
pub struct Divider {
    pub path: Vec<bool>,
    pub rect: Rect,
    pub row: bool,
    pub start: f32,
    pub size: f32,
}

pub struct Groups {
    pub list: Vec<Group>,
    pub root: Node,
    pub focus: u32,
    next: u32,
    /// The active tab of the last sync (a closed one gives its place to its neighbor in the
    /// same group).
    last: Option<(u64, usize)>,
}

impl Default for Groups {
    fn default() -> Self {
        Groups { list: vec![Group::new(0)], root: Node::Leaf(0), focus: 0, next: 1, last: None }
    }
}

impl Groups {
    pub fn get(&self, id: u32) -> Option<&Group> {
        self.list.iter().find(|g| g.id == id)
    }

    pub fn get_mut(&mut self, id: u32) -> Option<&mut Group> {
        self.list.iter_mut().find(|g| g.id == id)
    }

    pub fn group_of(&self, tab: u64) -> Option<u32> {
        self.list.iter().find(|g| g.tabs.contains(&tab)).map(|g| g.id)
    }

    /// Follows the tabs open (`ids`, in their order) and the active one. Returns the tab that
    /// should be active instead: when the active one closed, its neighbor in the same group.
    pub fn sync(&mut self, ids: &[u64], active: Option<u64>) -> Option<u64> {
        for g in &mut self.list {
            g.tabs.retain(|t| ids.contains(t));
        }
        for id in ids {
            if self.group_of(*id).is_none() {
                let f = self.focus;
                if let Some(g) = self.get_mut(f).or(None) {
                    g.tabs.push(*id);
                } else if let Some(g) = self.list.first_mut() {
                    g.tabs.push(*id);
                }
            }
        }
        // The active tab closed: the one at its place in its group (or the group beside).
        let mut over = None;
        if let Some((gone, at)) = self.last {
            if !ids.contains(&gone) {
                if let Some(g) = self.get(self.focus) {
                    if !g.tabs.is_empty() {
                        over = Some(g.tabs[at.min(g.tabs.len() - 1)]);
                    }
                }
            }
        }
        let empty: Vec<u32> = self.list.iter().filter(|g| g.tabs.is_empty()).map(|g| g.id).collect();
        for e in empty {
            if self.list.len() > 1 {
                self.remove(e);
                if over.is_none() {
                    over = self.get(self.focus).and_then(|g| g.active.or(g.tabs.first().copied()));
                }
            }
        }
        let active = over.or(active);
        if let Some(a) = active {
            if let Some(g) = self.group_of(a) {
                self.focus = g;
                if let Some(g) = self.get_mut(g) {
                    g.active = Some(a);
                }
            }
        }
        if self.get(self.focus).is_none() {
            self.focus = self.list[0].id;
        }
        for g in &mut self.list {
            if g.active.is_none_or(|a| !g.tabs.contains(&a)) {
                g.active = g.tabs.first().copied();
            }
        }
        self.last = active.and_then(|a| self.get(self.focus).and_then(|g| g.tabs.iter().position(|t| *t == a)).map(|p| (a, p)));
        over
    }

    /// The order of all the tabs, group after group (the session keeps it).
    pub fn order(&self) -> Vec<u64> {
        let mut out = Vec::new();
        self.leaves(&self.root, &mut out);
        out
    }

    fn leaves(&self, n: &Node, out: &mut Vec<u64>) {
        match n {
            Node::Leaf(id) => {
                if let Some(g) = self.get(*id) {
                    out.extend(&g.tabs);
                }
            }
            Node::Split { a, b, .. } => {
                self.leaves(a, out);
                self.leaves(b, out);
            }
        }
    }

    /// The tree of the groups for the session: each tab by its place in the list of files
    /// (`place`; a tab without one stays out, a group left empty too), and the place of the
    /// group with the keyboard among those kept.
    pub fn to_layout(&self, place: &dyn Fn(u64) -> Option<usize>) -> (Option<Layout>, usize) {
        let (mut focus, mut count) = (0, 0);
        let l = self.layout_of(&self.root, place, &mut focus, &mut count);
        (l, focus)
    }

    fn layout_of(&self, n: &Node, place: &dyn Fn(u64) -> Option<usize>, focus: &mut usize, count: &mut usize) -> Option<Layout> {
        match n {
            Node::Leaf(id) => {
                let g = self.get(*id)?;
                let files: Vec<usize> = g.tabs.iter().filter_map(|t| place(*t)).collect();
                if files.is_empty() {
                    return None;
                }
                let active = g.active.and_then(place).and_then(|a| files.iter().position(|f| *f == a)).unwrap_or(0);
                if *id == self.focus {
                    *focus = *count;
                }
                *count += 1;
                Some(Layout::Group { files, active })
            }
            Node::Split { row, ratio, a, b } => match (self.layout_of(a, place, focus, count), self.layout_of(b, place, focus, count)) {
                (Some(x), Some(y)) => Some(Layout::Split { row: *row, ratio: *ratio, a: Box::new(x), b: Box::new(y) }),
                (x, y) => x.or(y),
            },
        }
    }

    /// The groups of a session: `tab` gives the tab opened for each file (None: it is gone,
    /// and a group left without files goes too).
    pub fn from_layout(l: &Layout, tab: &dyn Fn(usize) -> Option<u64>, focus: usize) -> Groups {
        let mut g = Groups { list: Vec::new(), root: Node::Leaf(0), focus: u32::MAX, next: 0, last: None };
        let mut leaves = 0;
        match g.build(l, tab, focus, &mut leaves) {
            Some(root) => g.root = root,
            None => return Groups::default(),
        }
        if g.get(g.focus).is_none() {
            g.focus = g.list[0].id;
        }
        g
    }

    fn build(&mut self, l: &Layout, tab: &dyn Fn(usize) -> Option<u64>, focus: usize, leaves: &mut usize) -> Option<Node> {
        match l {
            Layout::Group { files, active } => {
                let ids: Vec<u64> = files.iter().filter_map(|i| tab(*i)).collect();
                if ids.is_empty() {
                    return None;
                }
                let id = self.next;
                self.next += 1;
                let mut g = Group::new(id);
                g.active = files.get(*active).and_then(|i| tab(*i)).or(ids.first().copied());
                g.tabs = ids;
                if *leaves == focus {
                    self.focus = id;
                }
                *leaves += 1;
                self.list.push(g);
                Some(Node::Leaf(id))
            }
            Layout::Split { row, ratio, a, b } => match (self.build(a, tab, focus, leaves), self.build(b, tab, focus, leaves)) {
                (Some(x), Some(y)) => Some(Node::Split { row: *row, ratio: ratio.clamp(0.1, 0.9), a: Box::new(x), b: Box::new(y) }),
                (x, y) => x.or(y),
            },
        }
    }

    /// The tab goes to a new group at `side` of `target`. Returns the new group.
    pub fn split(&mut self, target: u32, side: Side, tab: u64) -> u32 {
        for g in &mut self.list {
            g.tabs.retain(|t| *t != tab);
        }
        let id = self.next;
        self.next += 1;
        let mut g = Group::new(id);
        g.tabs.push(tab);
        g.active = Some(tab);
        self.list.push(g);
        let root = std::mem::replace(&mut self.root, Node::Leaf(u32::MAX));
        self.root = put(root, target, side, id);
        self.focus = id;
        id
    }

    /// The tab goes into `target` at `index` of its strip (the same group: it changes place).
    pub fn move_to(&mut self, tab: u64, target: u32, index: usize) {
        let mut index = index;
        if let Some(g) = self.get(target) {
            if let Some(p) = g.tabs.iter().position(|t| *t == tab) {
                if p < index {
                    index -= 1;
                }
            }
        }
        for g in &mut self.list {
            g.tabs.retain(|t| *t != tab);
        }
        if let Some(g) = self.get_mut(target) {
            let i = index.min(g.tabs.len());
            g.tabs.insert(i, tab);
            g.active = Some(tab);
        }
        self.focus = target;
    }

    pub fn remove(&mut self, id: u32) {
        if self.list.len() <= 1 {
            return;
        }
        self.list.retain(|g| g.id != id);
        let root = std::mem::replace(&mut self.root, Node::Leaf(u32::MAX));
        self.root = cut(root, id).unwrap_or(Node::Leaf(self.list[0].id));
        if self.focus == id {
            self.focus = first_leaf(&self.root);
        }
    }

    /// Lays the groups out in `r` (each gets its `rect`) and returns the lines between them.
    pub fn layout(&mut self, r: Rect) -> Vec<Divider> {
        let mut rects = Vec::new();
        let mut divs = Vec::new();
        lay(&self.root, r, &mut Vec::new(), &mut rects, &mut divs);
        for (id, rr) in rects {
            if let Some(g) = self.get_mut(id) {
                g.rect = rr;
            }
        }
        divs
    }

    /// The ratio of the split at `path`.
    pub fn ratio_mut(&mut self, path: &[bool]) -> Option<&mut f32> {
        let mut n = &mut self.root;
        for &right in path {
            match n {
                Node::Split { a, b, .. } => n = if right { b } else { a },
                Node::Leaf(_) => return None,
            }
        }
        match n {
            Node::Split { ratio, .. } => Some(ratio),
            Node::Leaf(_) => None,
        }
    }

    /// The group next to the focused one, in the order of the tree (for Ctrl+K Ctrl+→).
    pub fn neighbor(&self, forward: bool) -> Option<u32> {
        let mut order = Vec::new();
        leaf_ids(&self.root, &mut order);
        let i = order.iter().position(|g| *g == self.focus)?;
        let j = if forward { i + 1 } else { i.checked_sub(1)? };
        order.get(j).copied()
    }
}

fn leaf_ids(n: &Node, out: &mut Vec<u32>) {
    match n {
        Node::Leaf(id) => out.push(*id),
        Node::Split { a, b, .. } => {
            leaf_ids(a, out);
            leaf_ids(b, out);
        }
    }
}

fn first_leaf(n: &Node) -> u32 {
    match n {
        Node::Leaf(id) => *id,
        Node::Split { a, .. } => first_leaf(a),
    }
}

fn put(n: Node, target: u32, side: Side, new: u32) -> Node {
    match n {
        Node::Leaf(id) if id == target => {
            let row = matches!(side, Side::Left | Side::Right);
            let (a, b) = if matches!(side, Side::Left | Side::Top) { (new, id) } else { (id, new) };
            Node::Split { row, ratio: 0.5, a: Box::new(Node::Leaf(a)), b: Box::new(Node::Leaf(b)) }
        }
        Node::Split { row, ratio, a, b } => Node::Split { row, ratio, a: Box::new(put(*a, target, side, new)), b: Box::new(put(*b, target, side, new)) },
        leaf => leaf,
    }
}

fn cut(n: Node, id: u32) -> Option<Node> {
    match n {
        Node::Leaf(x) if x == id => None,
        Node::Split { row, ratio, a, b } => match (cut(*a, id), cut(*b, id)) {
            (Some(a), Some(b)) => Some(Node::Split { row, ratio, a: Box::new(a), b: Box::new(b) }),
            (Some(x), None) | (None, Some(x)) => Some(x),
            (None, None) => None,
        },
        leaf => Some(leaf),
    }
}

/// The smallest a group gets (its strip and some lines, some columns).
const MIN: f32 = 120.0;

fn lay(n: &Node, r: Rect, path: &mut Vec<bool>, rects: &mut Vec<(u32, Rect)>, divs: &mut Vec<Divider>) {
    match n {
        Node::Leaf(id) => rects.push((*id, r)),
        Node::Split { row, ratio, a, b } => {
            let size = if *row { r.w } else { r.h };
            let lo = MIN.min(size / 2.0);
            let cut = (size * ratio).round().clamp(lo, (size - lo).max(lo));
            let (ra, rb, line) = if *row {
                (Rect::new(r.x, r.y, cut, r.h), Rect::new(r.x + cut + 1.0, r.y, (r.w - cut - 1.0).max(0.0), r.h), Rect::new(r.x + cut, r.y, 1.0, r.h))
            } else {
                (Rect::new(r.x, r.y, r.w, cut), Rect::new(r.x, r.y + cut + 1.0, r.w, (r.h - cut - 1.0).max(0.0)), Rect::new(r.x, r.y + cut, r.w, 1.0))
            };
            divs.push(Divider { path: path.clone(), rect: line, row: *row, start: if *row { r.x } else { r.y }, size });
            path.push(false);
            lay(a, ra, path, rects, divs);
            path.pop();
            path.push(true);
            lay(b, rb, path, rects, divs);
            path.pop();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_layout_goes_to_the_session_and_back() {
        let mut g = Groups::default();
        g.sync(&[10, 11, 12], Some(10));
        g.split(0, Side::Right, 12);
        g.sync(&[10, 11, 12], Some(12));
        // Tab 11 has no file (untitled): it stays out.
        let place = |t: u64| match t { 10 => Some(0), 12 => Some(1), _ => None };
        let (l, focus) = g.to_layout(&place);
        let l = l.unwrap();
        assert_eq!(focus, 1);
        let back = Groups::from_layout(&l, &|i| [Some(20), Some(21)][i], focus);
        assert_eq!(back.list.len(), 2);
        assert_eq!(back.get(back.focus).unwrap().tabs, vec![21]);
        // A file gone: its group goes with it, one group is left.
        let one = Groups::from_layout(&l, &|i| [Some(20), None][i], 1);
        assert_eq!(one.list.len(), 1);
        assert_eq!(one.list[0].tabs, vec![20]);
        assert_eq!(one.focus, one.list[0].id);
    }

    #[test]
    fn split_move_and_close() {
        let mut g = Groups::default();
        g.sync(&[1, 2, 3], Some(1));
        assert_eq!(g.list[0].tabs, vec![1, 2, 3]);
        // The 3 to a new group on the right.
        let right = g.split(0, Side::Right, 3);
        assert_eq!(g.focus, right);
        g.sync(&[1, 2, 3], Some(3));
        assert_eq!(g.get(0).unwrap().tabs, vec![1, 2]);
        assert_eq!(g.get(right).unwrap().tabs, vec![3]);
        let divs = g.layout(Rect::new(0.0, 0.0, 1000.0, 600.0));
        assert_eq!(divs.len(), 1);
        assert!(g.get(0).unwrap().rect.w == 500.0 && g.get(right).unwrap().rect.x == 501.0);
        // The 2 below the 3.
        let below = g.split(right, Side::Bottom, 2);
        g.sync(&[1, 2, 3], Some(2));
        assert_eq!(g.layout(Rect::new(0.0, 0.0, 1000.0, 600.0)).len(), 2);
        assert_eq!(g.order(), vec![1, 3, 2]);
        // Closing the 2 empties its group: it goes, the focus to a group still there.
        g.sync(&[1, 3], None);
        assert!(g.get(below).is_none());
        assert_eq!(g.list.len(), 2);
        // Reordering in the same strip.
        g.sync(&[1, 3, 4], Some(1));
        g.move_to(4, 0, 0);
        assert_eq!(g.get(0).unwrap().tabs, vec![4, 1]);
        g.move_to(4, 0, 2);
        assert_eq!(g.get(0).unwrap().tabs, vec![1, 4]);
        // The last tab of a group moved into another: the group goes.
        g.move_to(3, 0, 0);
        g.sync(&[1, 3, 4], Some(3));
        assert_eq!(g.list.len(), 1);
        assert_eq!(g.get(0).unwrap().tabs, vec![3, 1, 4]);
    }

    #[test]
    fn a_closed_tab_gives_its_place_to_its_neighbor_in_the_group() {
        let mut g = Groups::default();
        g.sync(&[1, 2, 3, 4], Some(1));
        let r = g.split(0, Side::Right, 4);
        g.sync(&[1, 2, 3, 4], Some(2));
        // The 2 closed (the app picked the 4, in the other group): the 3 takes its place.
        assert_eq!(g.sync(&[1, 3, 4], Some(4)), Some(3));
        assert_eq!(g.focus, 0);
        let _ = r;
    }
}
