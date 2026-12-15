//! Browser-owned state and navigation primitives.
//!
//! This crate deliberately has no UI, runtime, or engine dependencies. It keeps
//! browser state cheap to construct, deterministic to test, and independent of
//! the Orion implementation.

use std::fmt;

/// Stable identifier for a tab during the lifetime of a browser window.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct TabId(u64);

impl TabId {
    pub const fn get(self) -> u64 {
        self.0
    }
}

/// A browser tab's current loading state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LoadState {
    New,
    Loading,
    Complete,
    Stopped,
    Failed,
}

/// Browser-owned state for one tab.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tab {
    id: TabId,
    title: String,
    url: Option<String>,
    history: Vec<String>,
    history_index: Option<usize>,
    load_state: LoadState,
    pinned: bool,
}

impl Tab {
    fn new(id: TabId) -> Self {
        Self {
            id,
            title: "New tab".to_owned(),
            url: None,
            history: Vec::new(),
            history_index: None,
            load_state: LoadState::New,
            pinned: false,
        }
    }

    pub const fn id(&self) -> TabId {
        self.id
    }

    pub fn title(&self) -> &str {
        &self.title
    }

    pub fn url(&self) -> Option<&str> {
        self.url.as_deref()
    }

    pub const fn load_state(&self) -> LoadState {
        self.load_state
    }

    pub const fn is_pinned(&self) -> bool {
        self.pinned
    }

    pub fn can_go_back(&self) -> bool {
        self.history_index.is_some_and(|index| index > 0)
    }

    pub fn can_go_forward(&self) -> bool {
        self.history_index
            .is_some_and(|index| index + 1 < self.history.len())
    }

    pub fn set_title(&mut self, title: impl Into<String>) {
        self.title = title.into();
    }

    pub fn set_load_state(&mut self, state: LoadState) {
        self.load_state = state;
    }

    pub fn set_pinned(&mut self, pinned: bool) {
        self.pinned = pinned;
    }

    fn navigate(&mut self, url: String) {
        if let Some(index) = self.history_index {
            self.history.truncate(index + 1);
        }
        self.history.push(url.clone());
        self.history_index = Some(self.history.len() - 1);
        self.url = Some(url);
        self.load_state = LoadState::Loading;
    }

    fn move_history(&mut self, index: usize) -> Option<&str> {
        let url = self.history.get(index)?.clone();
        self.history_index = Some(index);
        self.url = Some(url);
        self.load_state = LoadState::Loading;
        self.url.as_deref()
    }
}

/// Errors returned by browser state operations.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BrowserError {
    EmptyUrl,
    UnknownTab,
    NoActiveTab,
    NoHistoryEntry,
}

impl fmt::Display for BrowserError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyUrl => formatter.write_str("URL must not be empty"),
            Self::UnknownTab => formatter.write_str("tab does not exist"),
            Self::NoActiveTab => formatter.write_str("there is no active tab"),
            Self::NoHistoryEntry => {
                formatter.write_str("there is no history entry in that direction")
            }
        }
    }
}

impl std::error::Error for BrowserError {}

/// Minimal deterministic state model for one browser window.
#[derive(Debug, Default)]
pub struct BrowserState {
    tabs: Vec<Tab>,
    active_tab: Option<TabId>,
    next_tab_id: u64,
}

impl BrowserState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn tabs(&self) -> &[Tab] {
        &self.tabs
    }

    pub const fn active_tab_id(&self) -> Option<TabId> {
        self.active_tab
    }

    pub fn active_tab(&self) -> Option<&Tab> {
        let id = self.active_tab?;
        self.tabs.iter().find(|tab| tab.id == id)
    }

    pub fn active_tab_mut(&mut self) -> Option<&mut Tab> {
        let id = self.active_tab?;
        self.tabs.iter_mut().find(|tab| tab.id == id)
    }

    pub fn create_tab(&mut self) -> TabId {
        self.next_tab_id += 1;
        let id = TabId(self.next_tab_id);
        self.tabs.push(Tab::new(id));
        self.active_tab = Some(id);
        id
    }

    pub fn activate_tab(&mut self, id: TabId) -> Result<(), BrowserError> {
        if self.tabs.iter().any(|tab| tab.id == id) {
            self.active_tab = Some(id);
            Ok(())
        } else {
            Err(BrowserError::UnknownTab)
        }
    }

    pub fn close_tab(&mut self, id: TabId) -> Result<(), BrowserError> {
        let index = self
            .tabs
            .iter()
            .position(|tab| tab.id == id)
            .ok_or(BrowserError::UnknownTab)?;
        if self.tabs[index].pinned {
            return Err(BrowserError::UnknownTab);
        }

        self.tabs.remove(index);
        if self.active_tab == Some(id) {
            self.active_tab = self
                .tabs
                .get(index.min(self.tabs.len().saturating_sub(1)))
                .map(Tab::id);
        }
        Ok(())
    }

    pub fn navigate_active(&mut self, url: &str) -> Result<(), BrowserError> {
        let normalized = url.trim();
        if normalized.is_empty() {
            return Err(BrowserError::EmptyUrl);
        }

        self.active_tab_mut()
            .ok_or(BrowserError::NoActiveTab)?
            .navigate(normalized.to_owned());
        Ok(())
    }

    pub fn reload_active(&mut self) -> Result<&str, BrowserError> {
        let tab = self
            .active_tab_mut()
            .ok_or(BrowserError::NoActiveTab)?;
        let url = tab.url.clone().ok_or(BrowserError::NoHistoryEntry)?;
        tab.load_state = LoadState::Loading;
        tab.url = Some(url);
        Ok(tab.url.as_deref().expect("URL was just restored"))
    }

    pub fn stop_active(&mut self) -> Result<(), BrowserError> {
        self.active_tab_mut()
            .ok_or(BrowserError::NoActiveTab)?
            .set_load_state(LoadState::Stopped);
        Ok(())
    }

    pub fn set_active_pinned(&mut self, pinned: bool) -> Result<(), BrowserError> {
        self.active_tab_mut()
            .ok_or(BrowserError::NoActiveTab)?
            .set_pinned(pinned);
        Ok(())
    }

    pub fn go_back(&mut self) -> Result<&str, BrowserError> {
        let tab = self.active_tab_mut().ok_or(BrowserError::NoActiveTab)?;
        let index = tab
            .history_index
            .filter(|index| *index > 0)
            .ok_or(BrowserError::NoHistoryEntry)?;
        Ok(tab
            .move_history(index - 1)
            .expect("validated history index"))
    }

    pub fn go_forward(&mut self) -> Result<&str, BrowserError> {
        let tab = self.active_tab_mut().ok_or(BrowserError::NoActiveTab)?;
        let index = tab
            .history_index
            .filter(|index| index + 1 < tab.history.len())
            .ok_or(BrowserError::NoHistoryEntry)?;
        Ok(tab
            .move_history(index + 1)
            .expect("validated history index"))
    }
}

#[cfg(test)]
mod tests {
    use super::{BrowserError, BrowserState, LoadState};

    #[test]
    fn creates_and_activates_tabs() {
        let mut browser = BrowserState::new();
        let first = browser.create_tab();
        let second = browser.create_tab();
        assert_eq!(browser.tabs().len(), 2);
        assert_eq!(browser.active_tab_id(), Some(second));
        browser.activate_tab(first).unwrap();
        assert_eq!(browser.active_tab_id(), Some(first));
    }

    #[test]
    fn closing_active_tab_selects_neighbour() {
        let mut browser = BrowserState::new();
        let first = browser.create_tab();
        let second = browser.create_tab();
        let third = browser.create_tab();
        browser.close_tab(second).unwrap();
        assert_eq!(browser.active_tab_id(), Some(third));
        assert!(browser.activate_tab(second).is_err());
        browser.activate_tab(first).unwrap();
    }

    #[test]
    fn navigation_tracks_back_and_forward() {
        let mut browser = BrowserState::new();
        browser.create_tab();
        browser.navigate_active("https://example.com").unwrap();
        browser.navigate_active("https://example.org").unwrap();
        assert!(browser.active_tab().unwrap().can_go_back());
        assert_eq!(browser.go_back().unwrap(), "https://example.com");
        assert!(browser.active_tab().unwrap().can_go_forward());
        assert_eq!(browser.go_forward().unwrap(), "https://example.org");
        assert_eq!(
            browser.active_tab().unwrap().load_state(),
            LoadState::Loading
        );
    }

    #[test]
    fn navigating_after_back_discards_forward_history() {
        let mut browser = BrowserState::new();
        browser.create_tab();
        browser.navigate_active("https://one.test").unwrap();
        browser.navigate_active("https://two.test").unwrap();
        browser.go_back().unwrap();
        browser.navigate_active("https://three.test").unwrap();
        assert!(!browser.active_tab().unwrap().can_go_forward());
    }

    #[test]
    fn reload_stop_and_pinning_have_explicit_state() {
        let mut browser = BrowserState::new();
        browser.create_tab();
        assert_eq!(
            browser.reload_active(),
            Err(BrowserError::NoHistoryEntry)
        );
        browser.navigate_active("https://example.com").unwrap();
        assert_eq!(browser.reload_active().unwrap(), "https://example.com");
        browser.stop_active().unwrap();
        assert_eq!(
            browser.active_tab().unwrap().load_state(),
            LoadState::Stopped
        );
        browser.set_active_pinned(true).unwrap();
        let id = browser.active_tab_id().unwrap();
        assert!(browser.close_tab(id).is_err());
    }

    #[test]
    fn rejects_empty_urls_and_missing_tabs() {
        let mut browser = BrowserState::new();
        assert_eq!(
            browser.navigate_active("  "),
            Err(BrowserError::EmptyUrl)
        );
        assert_eq!(browser.go_back(), Err(BrowserError::NoActiveTab));
    }
}
