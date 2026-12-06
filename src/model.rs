use crate::chat::{ChatMessage, ChatProvider, ReasoningEffort};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};
use walkdir::WalkDir;

pub const DEFAULT_UI_SCALE: f32 = 1.6;
pub const DEFAULT_CHROME_SCALE_RATIO: f32 = 0.9;
pub const DEFAULT_SIDEBAR_SCALE_RATIO: f32 = 0.9;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AppState {
    #[serde(default)]
    pub projects: Vec<Project>,
    #[serde(default)]
    pub recent_documents: Vec<RecentDocument>,
    #[serde(default)]
    pub last_document: Option<PathBuf>,
    /// Display-only names keyed by the real PDF path. Files are never renamed on disk.
    #[serde(default)]
    pub file_aliases: HashMap<PathBuf, String>,
    /// SnaPdf-owned overlay annotations. Original PDF files are never modified.
    #[serde(default)]
    pub annotations: HashMap<PathBuf, Vec<Annotation>>,
    /// Open document tabs, restored across launches.
    #[serde(default)]
    pub open_documents: Vec<PathBuf>,
    /// The ten most recently closed tabs, newest first. This powers Ctrl+Shift+T.
    #[serde(default)]
    pub closed_documents: Vec<PathBuf>,
    #[serde(default)]
    pub active_document: Option<PathBuf>,
    /// Zero-based last visible page for each document.
    #[serde(default)]
    pub reading_positions: HashMap<PathBuf, usize>,
    /// Base scale for the application interface. Document zoom is stored and
    /// applied separately by the viewer.
    #[serde(default = "default_ui_scale")]
    pub ui_scale: f32,
    #[serde(default = "default_chrome_scale_ratio")]
    pub chrome_scale_ratio: f32,
    /// Explorer scale relative to the base interface scale. The top bar uses
    /// `chrome_scale_ratio`.
    #[serde(default = "default_sidebar_scale_ratio")]
    pub sidebar_scale_ratio: f32,
    /// Visual treatment for PDF entries in the sidebar.
    #[serde(default)]
    pub sidebar_file_icons: SidebarFileIcons,
    /// Light, dark, or following the desktop.
    #[serde(default)]
    pub theme: ThemeChoice,
    /// User-made tab groups. Empty until the user creates one.
    #[serde(default)]
    pub tab_groups: Vec<TabGroup>,
    /// Where the open file's folder path is shown.
    #[serde(default)]
    pub path_bar: PathBarStyle,
    /// One-time migration marker for the icon preference introduced after 0.1.0.
    #[serde(default)]
    pub sidebar_file_icons_initialized: bool,
    /// PDF entries pinned into the workspace's dedicated Pinned section.
    #[serde(default)]
    pub pinned_files: Vec<PathBuf>,
    /// Project roots and nested folders pinned to the top of the workspace.
    #[serde(default)]
    pub pinned_folders: Vec<PathBuf>,
    #[serde(default = "default_true")]
    pub recents_expanded: bool,
    /// Up to five durable Study-chat conversations. Attachments are session-only, while
    /// message text and provider context survive closing the panel or application.
    #[serde(default)]
    pub study_chats: Vec<StudyChatSession>,
    #[serde(default)]
    pub active_study_chat: Option<u64>,
    #[serde(default = "default_true")]
    pub warn_before_replacing_study_chat: bool,
    /// Completely removes Study chat and all of its entry points from the interface.
    #[serde(default)]
    pub hide_study_chat: bool,
    /// Base text size for the entire Study chat interface.
    #[serde(default = "default_chat_font_size")]
    pub chat_font_size: f32,
    /// Reasoning effort used by compatible ChatGPT models.
    #[serde(default)]
    pub chat_reasoning_effort: ReasoningEffort,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StudyChatSession {
    pub id: u64,
    pub title: String,
    #[serde(default)]
    pub messages: HashMap<ChatProvider, Vec<ChatMessage>>,
    #[serde(default)]
    pub last_opened: u64,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
pub enum ThemeChoice {
    /// Reading apps are light; it is the default for every install.
    #[default]
    Light,
    Dark,
    System,
}

/// A named set of open tabs, for example one exam's PDFs. Only active
/// groups show their tabs; any number can be active at once.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TabGroup {
    pub id: u64,
    pub name: String,
    pub color: usize,
    pub active: bool,
    pub members: Vec<PathBuf>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
pub enum PathBarStyle {
    /// A full-width row under the tabs with the whole clickable path.
    #[default]
    Bar,
    /// A compact folder button at the start of the toolbar.
    InToolbar,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
pub enum SidebarFileIcons {
    Standard,
    VsCode,
    #[default]
    None,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Annotation {
    pub id: u64,
    pub page: usize,
    pub kind: AnnotationKind,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum AnnotationKind {
    Highlight {
        /// One or more PDF-coordinate rectangles: left, bottom, right, top.
        rects: Vec<[f32; 4]>,
        color: [u8; 4],
    },
    Ink {
        /// PDF-coordinate points.
        points: Vec<[f32; 2]>,
        color: [u8; 4],
        width: f32,
    },
    Note {
        /// PDF-coordinate anchor.
        position: [f32; 2],
        text: String,
        color: [u8; 4],
        /// Optional highlight this comment belongs to.
        #[serde(default)]
        parent: Option<u64>,
    },
    TextBox {
        /// PDF-coordinate rectangle: left, bottom, right, top.
        rect: [f32; 4],
        text: String,
        color: [u8; 4],
    },
    Shape {
        rect: [f32; 4],
        color: [u8; 4],
        width: f32,
        ellipse: bool,
    },
    Stamp {
        position: [f32; 2],
        text: String,
        color: [u8; 4],
    },
    Attachment {
        position: [f32; 2],
        path: PathBuf,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Project {
    pub name: String,
    pub root: PathBuf,
    #[serde(default = "default_true")]
    pub expanded: bool,
    #[serde(default)]
    pub recent_documents: Vec<RecentDocument>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecentDocument {
    pub path: PathBuf,
    pub opened_at: u64,
}

fn default_true() -> bool {
    true
}

fn default_ui_scale() -> f32 {
    DEFAULT_UI_SCALE
}

fn default_chrome_scale_ratio() -> f32 {
    DEFAULT_CHROME_SCALE_RATIO
}

fn default_sidebar_scale_ratio() -> f32 {
    DEFAULT_SIDEBAR_SCALE_RATIO
}

fn default_chat_font_size() -> f32 {
    14.0
}

impl Project {
    pub fn from_folder(root: PathBuf) -> Self {
        let name = root
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("Project")
            .to_owned();

        Self {
            name,
            root,
            expanded: true,
            recent_documents: Vec::new(),
        }
    }

    pub fn pdf_files(&self) -> Vec<PathBuf> {
        let mut files: Vec<_> = WalkDir::new(&self.root)
            .follow_links(false)
            .into_iter()
            .filter_entry(|entry| {
                !entry
                    .file_name()
                    .to_str()
                    .is_some_and(|name| name.starts_with('.') && entry.depth() > 0)
            })
            .filter_map(Result::ok)
            .filter(|entry| entry.file_type().is_file() && is_discoverable_pdf(entry.path()))
            .map(|entry| entry.into_path())
            .collect();

        files.sort_by_key(|path| {
            path.strip_prefix(&self.root)
                .unwrap_or(path)
                .to_string_lossy()
                .to_lowercase()
        });
        files
    }
}

impl AppState {
    pub fn add_project(&mut self, root: PathBuf) -> bool {
        if self.projects.iter().any(|project| project.root == root) {
            return false;
        }
        self.projects.push(Project::from_folder(root));
        true
    }

    pub fn record_open(&mut self, path: &Path) {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();
        let recent = RecentDocument {
            path: path.to_path_buf(),
            opened_at: now,
        };

        upsert_recent(&mut self.recent_documents, recent.clone(), 15);
        if let Some(project) = self
            .projects
            .iter_mut()
            .filter(|project| path.starts_with(&project.root))
            .max_by_key(|project| project.root.components().count())
        {
            upsert_recent(&mut project.recent_documents, recent, 8);
        }
        self.last_document = Some(path.to_path_buf());
        self.active_document = Some(path.to_path_buf());
        if !self.open_documents.iter().any(|open| open == path) {
            self.open_documents.push(path.to_path_buf());
        }
    }

    pub fn tab_group_of(&self, path: &Path) -> Option<&TabGroup> {
        self.tab_groups
            .iter()
            .find(|group| group.members.iter().any(|member| member == path))
    }

    /// Ungrouped tabs always show; grouped ones only while their group is active.
    pub fn tab_visible(&self, path: &Path) -> bool {
        self.tab_group_of(path).is_none_or(|group| group.active)
    }

    /// Open tabs in strip order: each active group's tabs together, then
    /// ungrouped tabs, each in the order they were opened.
    pub fn visible_tabs(&self) -> Vec<PathBuf> {
        let mut tabs = Vec::new();
        for group in self.tab_groups.iter().filter(|group| group.active) {
            tabs.extend(
                self.open_documents
                    .iter()
                    .filter(|path| group.members.contains(path))
                    .cloned(),
            );
        }
        tabs.extend(
            self.open_documents
                .iter()
                .filter(|path| self.tab_group_of(path).is_none())
                .cloned(),
        );
        tabs
    }

    /// Move a tab into a group (or out of all groups with `None`), dropping
    /// groups left empty.
    pub fn set_tab_group(&mut self, path: &Path, group: Option<u64>) {
        for existing in &mut self.tab_groups {
            existing.members.retain(|member| member != path);
            if Some(existing.id) == group {
                existing.members.push(path.to_path_buf());
            }
        }
        self.tab_groups.retain(|group| !group.members.is_empty());
    }

    pub fn create_tab_group(&mut self, path: &Path) -> u64 {
        let id = self
            .tab_groups
            .iter()
            .map(|group| group.id)
            .max()
            .unwrap_or(0)
            + 1;
        let color = self.tab_groups.len();
        self.tab_groups.push(TabGroup {
            id,
            name: format!("Group {id}"),
            color,
            active: true,
            members: Vec::new(),
        });
        self.set_tab_group(path, Some(id));
        id
    }

    pub fn record_closed(&mut self, path: &Path) {
        // Reopening and closing a tab again should move it to the top rather than
        // leaving duplicate entries in the restore history.
        self.closed_documents.retain(|closed| closed != path);
        self.closed_documents.insert(0, path.to_path_buf());
        self.closed_documents.truncate(10);
    }

    pub fn remove_recent(&mut self, path: &Path) {
        self.recent_documents
            .retain(|document| document.path != path);
        for project in &mut self.projects {
            project
                .recent_documents
                .retain(|document| document.path != path);
        }
    }

    pub fn take_most_recent_closed(&mut self) -> Option<PathBuf> {
        while let Some(path) = self.closed_documents.first().cloned() {
            self.closed_documents.remove(0);
            if path.is_file() && is_pdf(&path) {
                return Some(path);
            }
        }
        None
    }

    /// Normalizes recents once during startup. The UI takes a snapshot after this call,
    /// so opening documents does not visually reorder the list until the next launch.
    pub fn normalize_recents(&mut self) {
        self.recent_documents
            .sort_by(|left, right| right.opened_at.cmp(&left.opened_at));
        self.recent_documents.truncate(15);
        for project in &mut self.projects {
            project
                .recent_documents
                .sort_by(|left, right| right.opened_at.cmp(&left.opened_at));
            project.recent_documents.truncate(8);
        }
    }

    pub fn display_name(&self, path: &Path) -> String {
        self.file_aliases
            .get(path)
            .filter(|alias| !alias.trim().is_empty())
            .cloned()
            .unwrap_or_else(|| {
                path.file_name()
                    .and_then(|name| name.to_str())
                    .unwrap_or("Untitled PDF")
                    .to_owned()
            })
    }

    pub fn set_file_alias(&mut self, path: &Path, alias: String) {
        let alias = alias.trim();
        if alias.is_empty() || alias == self.display_name_without_alias(path) {
            self.file_aliases.remove(path);
        } else {
            self.file_aliases
                .insert(path.to_path_buf(), alias.to_owned());
        }
    }

    pub fn clear_file_alias(&mut self, path: &Path) {
        self.file_aliases.remove(path);
    }

    fn display_name_without_alias(&self, path: &Path) -> String {
        path.file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("Untitled PDF")
            .to_owned()
    }

    pub fn prune_missing(&mut self) {
        self.projects.retain(|project| project.root.is_dir());
        self.recent_documents
            .retain(|document| document.path.is_file());
        for project in &mut self.projects {
            project
                .recent_documents
                .retain(|document| document.path.is_file());
        }
        self.file_aliases.retain(|path, _| path.is_file());
        // Keep the explicit pin order: the most recently pinned item is shown first.
        let mut seen_files = HashSet::new();
        self.pinned_files
            .retain(|path| path.is_file() && seen_files.insert(path.clone()));
        let mut seen_folders = HashSet::new();
        self.pinned_folders
            .retain(|path| path.is_dir() && seen_folders.insert(path.clone()));
        self.annotations.retain(|path, _| path.is_file());
        self.open_documents.retain(|path| path.is_file());
        let open = self.open_documents.clone();
        for group in &mut self.tab_groups {
            group.members.retain(|member| open.contains(member));
        }
        self.tab_groups.retain(|group| !group.members.is_empty());
        self.closed_documents.retain(|path| path.is_file());
        self.reading_positions.retain(|path, _| path.is_file());
        if self
            .active_document
            .as_ref()
            .is_some_and(|path| !path.is_file())
        {
            self.active_document = None;
        }
        self.ui_scale = if self.ui_scale <= 0.0 {
            1.0
        } else {
            self.ui_scale
                .clamp(DEFAULT_UI_SCALE * 0.5, DEFAULT_UI_SCALE * 2.0)
        };
        self.chrome_scale_ratio = if self.chrome_scale_ratio <= 0.0 {
            default_chrome_scale_ratio()
        } else {
            self.chrome_scale_ratio.clamp(
                DEFAULT_CHROME_SCALE_RATIO * 0.5,
                DEFAULT_CHROME_SCALE_RATIO * 2.0,
            )
        };
        self.sidebar_scale_ratio = if self.sidebar_scale_ratio <= 0.0 {
            default_sidebar_scale_ratio()
        } else {
            self.sidebar_scale_ratio.clamp(
                DEFAULT_SIDEBAR_SCALE_RATIO * 0.5,
                DEFAULT_SIDEBAR_SCALE_RATIO * 2.0,
            )
        };
        self.chat_font_size = if self.chat_font_size <= 0.0 {
            default_chat_font_size()
        } else {
            self.chat_font_size.clamp(11.0, 28.0)
        };
        if !self.sidebar_file_icons_initialized {
            self.sidebar_file_icons = SidebarFileIcons::None;
            self.sidebar_file_icons_initialized = true;
        }
        if self
            .last_document
            .as_ref()
            .is_some_and(|path| !path.is_file())
        {
            self.last_document = None;
        }
    }
}

pub fn is_pdf(path: &Path) -> bool {
    path.extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| extension.eq_ignore_ascii_case("pdf"))
}

/// Returns whether a PDF belongs in project and folder discovery results.
///
/// Older SnaPdf builds placed timestamped recovery copies beside the source
/// PDF. Keep those copies recoverable on disk without presenting them as
/// normal project documents.
pub fn is_discoverable_pdf(path: &Path) -> bool {
    is_pdf(path)
        && !path
            .file_name()
            .and_then(|name| name.to_str())
            .is_some_and(|name| name.to_ascii_lowercase().contains(".snapdf-backup-"))
}

fn upsert_recent(items: &mut Vec<RecentDocument>, item: RecentDocument, limit: usize) {
    items.retain(|existing| existing.path != item.path);
    items.insert(0, item);
    items.truncate(limit);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pdf_detection_is_case_insensitive() {
        assert!(is_pdf(Path::new("paper.PDF")));
        assert!(is_pdf(Path::new("paper.pdf")));
        assert!(!is_pdf(Path::new("notes.txt")));
    }

    #[test]
    fn recovery_backups_are_not_discovered_as_project_pdfs() {
        assert!(is_discoverable_pdf(Path::new("paper.pdf")));
        assert!(!is_discoverable_pdf(Path::new(
            "paper.snapdf-backup-1792327344.pdf"
        )));
        assert!(!is_discoverable_pdf(Path::new(
            "paper.SnaPdf-Backup-1792327344.PDF"
        )));
    }

    #[test]
    fn duplicate_projects_are_rejected() {
        let mut state = AppState::default();
        let root = PathBuf::from("/tmp/course");
        assert!(state.add_project(root.clone()));
        assert!(!state.add_project(root));
    }

    #[test]
    fn recents_are_sorted_and_limited_at_startup() {
        let mut state = AppState {
            recent_documents: (0..20)
                .map(|index| RecentDocument {
                    path: PathBuf::from(format!("/tmp/{index}.pdf")),
                    opened_at: index,
                })
                .rev()
                .collect(),
            ..Default::default()
        };
        state.recent_documents.reverse();
        state.normalize_recents();
        assert_eq!(state.recent_documents.len(), 15);
        assert_eq!(state.recent_documents[0].opened_at, 19);
        assert_eq!(state.recent_documents[14].opened_at, 5);
    }

    #[test]
    fn file_aliases_do_not_change_real_paths() {
        let mut state = AppState::default();
        let path = PathBuf::from("/course/original.pdf");
        state.set_file_alias(&path, "Readable title".to_owned());
        assert_eq!(state.display_name(&path), "Readable title");
        assert_eq!(path, PathBuf::from("/course/original.pdf"));
        state.clear_file_alias(&path);
        assert_eq!(state.display_name(&path), "original.pdf");
    }

    #[test]
    fn missing_scale_preferences_use_the_new_visual_baseline() {
        let state: AppState = serde_json::from_str("{}").expect("legacy state should deserialize");
        assert!((state.ui_scale - DEFAULT_UI_SCALE).abs() < f32::EPSILON);
        assert!((state.chrome_scale_ratio - DEFAULT_CHROME_SCALE_RATIO).abs() < f32::EPSILON);
        assert!((state.sidebar_scale_ratio - DEFAULT_SIDEBAR_SCALE_RATIO).abs() < f32::EPSILON);
        assert!((state.chat_font_size - 14.0).abs() < f32::EPSILON);
        assert_eq!(state.chat_reasoning_effort, ReasoningEffort::Medium);
        assert_eq!(state.sidebar_file_icons, SidebarFileIcons::None);
        assert_eq!(state.path_bar, PathBarStyle::Bar);
        assert_eq!(state.theme, ThemeChoice::Light);
        assert!(state.tab_groups.is_empty());
    }

    #[test]
    fn removing_a_recent_clears_global_and_project_history() {
        let path = PathBuf::from("/course/paper.pdf");
        let recent = RecentDocument {
            path: path.clone(),
            opened_at: 1,
        };
        let mut state = AppState {
            recent_documents: vec![recent.clone()],
            projects: vec![Project {
                name: "Course".to_owned(),
                root: PathBuf::from("/course"),
                expanded: true,
                recent_documents: vec![recent],
            }],
            ..Default::default()
        };
        state.remove_recent(&path);
        assert!(state.recent_documents.is_empty());
        assert!(state.projects[0].recent_documents.is_empty());
    }

    #[test]
    fn closed_tabs_keep_the_ten_newest_in_reverse_close_order() {
        let mut state = AppState::default();
        for index in 0..11 {
            state.record_closed(Path::new(&format!("/tmp/{index}.pdf")));
        }
        assert_eq!(state.closed_documents.len(), 10);
        assert_eq!(state.closed_documents[0], PathBuf::from("/tmp/10.pdf"));
        assert_eq!(state.closed_documents[9], PathBuf::from("/tmp/1.pdf"));

        state.record_closed(Path::new("/tmp/5.pdf"));
        assert_eq!(state.closed_documents[0], PathBuf::from("/tmp/5.pdf"));
        assert_eq!(
            state
                .closed_documents
                .iter()
                .filter(|path| path.as_path() == Path::new("/tmp/5.pdf"))
                .count(),
            1
        );
    }

    #[test]
    fn tab_groups_hide_inactive_tabs_and_drop_when_empty() {
        let mut state = AppState::default();
        let (a, b, c) = (
            PathBuf::from("/x/a.pdf"),
            PathBuf::from("/x/b.pdf"),
            PathBuf::from("/x/c.pdf"),
        );
        state.open_documents = vec![a.clone(), b.clone(), c.clone()];
        let exam = state.create_tab_group(&b);
        state.set_tab_group(&c, Some(exam));
        assert_eq!(state.visible_tabs(), vec![b.clone(), c.clone(), a.clone()]);
        state.tab_groups[0].active = false;
        assert_eq!(state.visible_tabs(), vec![a.clone()]);
        assert!(!state.tab_visible(&b));
        state.set_tab_group(&b, None);
        state.set_tab_group(&c, None);
        assert!(state.tab_groups.is_empty());
    }
}
