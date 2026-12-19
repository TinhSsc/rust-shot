#![allow(dead_code)]

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum KeepSource {
    #[default]
    Off,
    Day1,
    Day7,
    Day30,
    Manual,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum SourceMode {
    #[default]
    Auto,
    Separate,
    Merged,
    Both,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum MergeLayout {
    #[default]
    Grid,
    Horizontal,
    Vertical,
    Pip,
}
use crate::Region;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum SourceKind {
    #[default]
    Region,
    Window,
    Screen,
    Monitor,
    Recent,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Source {
    pub id: u64,
    pub kind: SourceKind,
    pub area: Region,
    pub label: String,
    pub identity: Option<String>,
}

impl Default for Source {
    fn default() -> Self {
        Self {
            id: 0,
            kind: SourceKind::Region,
            area: Region {
                x: 0,
                y: 0,
                w: 2,
                h: 2,
            },
            label: String::new(),
            identity: None,
        }
    }
}

impl Source {
    pub fn label_for(index: usize) -> String {
        let mut n = index;
        let mut out = String::new();
        loop {
            out.insert(0, (b'A' + (n % 26) as u8) as char);
            if n < 26 {
                break;
            }
            n = n / 26 - 1;
        }
        out
    }
    pub fn valid(&self, screen: Region) -> bool {
        self.area.w >= 2 && self.area.h >= 2 && self.area.intersection(screen) == Some(self.area)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct SourceGroup {
    pub sources: Vec<Source>,
    pub selected: Option<u64>,
    pub next_id: u64,
    #[serde(skip)]
    undo: Vec<Vec<Source>>,
    #[serde(skip)]
    redo: Vec<Vec<Source>>,
}

impl SourceGroup {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn len(&self) -> usize {
        self.sources.len()
    }
    pub fn is_empty(&self) -> bool {
        self.sources.is_empty()
    }
    pub fn has_sources(&self) -> bool {
        !self.sources.is_empty()
    }
    pub fn selected(&self) -> Option<&Source> {
        let id = self.selected?;
        self.sources.iter().find(|s| s.id == id)
    }
    pub fn selected_mut(&mut self) -> Option<&mut Source> {
        let id = self.selected?;
        self.sources.iter_mut().find(|s| s.id == id)
    }
    fn snapshot(&self) -> Vec<Source> {
        self.sources.clone()
    }
    fn push_undo(&mut self) {
        let snap = self.snapshot();
        if self.undo.last() != Some(&snap) {
            self.undo.push(snap);
            if self.undo.len() > 64 {
                self.undo.remove(0);
            }
        }
        self.redo.clear();
    }
    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }
    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }
    pub fn undo(&mut self) -> bool {
        let Some(prev) = self.undo.pop() else {
            return false;
        };
        let current = self.snapshot();
        self.redo.push(current);
        self.sources = prev;
        if self
            .selected
            .is_some_and(|id| !self.sources.iter().any(|s| s.id == id))
        {
            self.selected = self.sources.last().map(|s| s.id);
        }
        true
    }
    pub fn redo(&mut self) -> bool {
        let Some(next) = self.redo.pop() else {
            return false;
        };
        let current = self.snapshot();
        self.undo.push(current);
        self.sources = next;
        if self
            .selected
            .is_some_and(|id| !self.sources.iter().any(|s| s.id == id))
        {
            self.selected = self.sources.last().map(|s| s.id);
        }
        true
    }
    pub fn reset_history(&mut self) {
        self.undo.clear();
        self.redo.clear();
    }
    pub fn add(&mut self, kind: SourceKind, area: Region, identity: Option<String>) -> u64 {
        self.push_undo();
        self.next_id += 1;
        let id = self.next_id;
        let index = self.sources.len();
        self.sources.push(Source {
            id,
            kind,
            area,
            label: Source::label_for(index),
            identity,
        });
        self.selected = Some(id);
        id
    }
    pub fn add_source(&mut self, mut source: Source) -> u64 {
        self.push_undo();
        self.next_id = self.next_id.max(source.id) + 1;
        if source.id == 0 {
            source.id = self.next_id;
        }
        let index = self.sources.len();
        if source.label.is_empty() {
            source.label = Source::label_for(index);
        }
        self.selected = Some(source.id);
        self.sources.push(source);
        self.sources.last().unwrap().id
    }
    pub fn remove(&mut self, id: u64) -> bool {
        if !self.sources.iter().any(|s| s.id == id) {
            return false;
        }
        self.push_undo();
        let index = self.sources.iter().position(|s| s.id == id).unwrap();
        self.sources.remove(index);
        if self.selected == Some(id) {
            self.selected = self
                .sources
                .get(index.min(self.sources.len().saturating_sub(1)))
                .map(|s| s.id);
        }
        true
    }
    pub fn select(&mut self, id: u64) -> bool {
        if self.sources.iter().any(|s| s.id == id) {
            self.selected = Some(id);
            true
        } else {
            false
        }
    }
    pub fn reorder(&mut self, from: usize, to: usize) -> bool {
        if from >= self.sources.len() || to >= self.sources.len() || from == to {
            return false;
        }
        self.push_undo();
        let item = self.sources.remove(from);
        self.sources.insert(to, item);
        for (i, s) in self.sources.iter_mut().enumerate() {
            s.label = Source::label_for(i);
        }
        true
    }
    pub fn update_selected(&mut self, area: Region) -> bool {
        let Some(id) = self.selected else {
            return false;
        };
        let Some(index) = self.sources.iter().position(|s| s.id == id) else {
            return false;
        };
        if self.sources[index].area == area {
            return false;
        }
        self.push_undo();
        self.sources[index].area = area;
        true
    }
    pub fn move_selected(&mut self, dx: i32, dy: i32, bounds: Region) -> bool {
        let Some(src) = self.selected() else {
            return false;
        };
        let mut area = src.area;
        area.x = (area.x + dx).clamp(bounds.x, bounds.x + bounds.w - area.w);
        area.y = (area.y + dy).clamp(bounds.y, bounds.y + bounds.h - area.h);
        self.update_selected(area)
    }
    pub fn resize_selected(&mut self, dw: i32, dh: i32, bounds: Region) -> bool {
        let Some(src) = self.selected() else {
            return false;
        };
        let mut area = src.area;
        area.w = (area.w + dw).clamp(2, (bounds.x + bounds.w - area.x).max(2));
        area.h = (area.h + dh).clamp(2, (bounds.y + bounds.h - area.y).max(2));
        self.update_selected(area)
    }
    pub fn mask(&self) -> Vec<Region> {
        self.sources.iter().map(|s| s.area).collect()
    }
    pub fn areas(&self) -> Vec<Region> {
        self.sources.iter().map(|s| s.area).collect()
    }
    pub fn remember(&self) -> Vec<Region> {
        self.areas()
    }
    pub fn restore_areas(areas: &[Region], screen: Region) -> (Self, Vec<usize>) {
        let mut group = Self::new();
        let mut invalid = Vec::new();
        for (i, area) in areas.iter().enumerate() {
            if area.intersection(screen) == Some(*area) {
                group.add(SourceKind::Region, *area, None);
            } else {
                invalid.push(i);
            }
        }
        (group, invalid)
    }
    pub fn restore(&mut self, areas: &[Region], screen: Region) -> Vec<usize> {
        self.push_undo();
        self.sources.clear();
        let mut invalid = Vec::new();
        for (i, area) in areas.iter().enumerate() {
            if area.intersection(screen) == Some(*area) {
                self.next_id += 1;
                self.sources.push(Source {
                    id: self.next_id,
                    kind: SourceKind::Region,
                    area: *area,
                    label: Source::label_for(i),
                    identity: None,
                });
            } else {
                invalid.push(i);
            }
        }
        self.selected = self.sources.last().map(|s| s.id);
        invalid
    }
    pub fn expected_outputs(&self, mode: SourceMode) -> usize {
        use SourceMode::*;
        let n = self.sources.len();
        match mode {
            Auto => 1,
            Separate => n,
            Merged => usize::from(n > 0),
            Both => {
                if n <= 1 {
                    1
                } else {
                    n + 1
                }
            }
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Drafts {
    pub photo: Vec<Region>,
    pub video: SourceGroup,
    pub selected_photo: Option<usize>,
}

impl Drafts {
    pub fn video_has_sources(&self) -> bool {
        self.video.has_sources()
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct RecentSource {
    pub kind: SourceKind,
    pub area: Region,
    pub identity: Option<String>,
    pub path: Option<PathBuf>,
}

#[cfg(test)]
mod tests;
