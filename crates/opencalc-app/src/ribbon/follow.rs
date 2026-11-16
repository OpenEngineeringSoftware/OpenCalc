//! Which tabs show, and the ribbon following the selection (`docs/UI_STRUCTURE.md` rule 3).
//!
//! Selecting a kind of block that has a tab switches to it. Clearing the selection goes back
//! to the ordinary tab that showed before. A tab picked by hand stays while the selection
//! keeps the same kind.

use super::{Context, Ribbon, RibbonState};

impl Ribbon {
    /// Whether tab `i` shows now: an ordinary tab always, a contextual one while its
    /// context is current.
    pub fn is_visible(&self, state: &RibbonState, i: usize) -> bool {
        self.tabs
            .get(i)
            .is_some_and(|t| t.context.is_none_or(|c| state.contexts.contains(&c)))
    }

    /// The indices of the tabs that show, in order: the ordinary tabs, then the
    /// contextual ones.
    pub fn visible(&self, state: &RibbonState) -> Vec<usize> {
        (0..self.tabs.len())
            .filter(|i| self.is_visible(state, *i))
            .collect()
    }

    /// The tab of context `c`, if the ribbon has one.
    pub fn tab_of(&self, c: Context) -> Option<usize> {
        self.tabs.iter().position(|t| t.context == Some(c))
    }

    /// The contexts are now `now`, most specific first (the selected block's kind before
    /// the master being edited). When they change, switch to the first one's tab, or
    /// back to the tab from before when there is none.
    pub fn follow(&self, state: &mut RibbonState, now: Vec<Context>) {
        if now == state.contexts {
            return;
        }
        let on_ordinary = self
            .tabs
            .get(state.active_tab)
            .is_some_and(|t| t.context.is_none());
        if on_ordinary {
            state.before = Some(state.active_tab);
        }
        state.contexts = now;
        state.open_panel = None;
        match state.contexts.first().and_then(|c| self.tab_of(*c)) {
            Some(tab) => state.active_tab = tab,
            None if !on_ordinary => state.active_tab = state.before.unwrap_or(0),
            None => {}
        }
    }

    /// Show tab `i`, picked by hand.
    pub fn pick(&self, state: &mut RibbonState, i: usize) {
        if !self.is_visible(state, i) {
            return;
        }
        state.active_tab = i;
        state.open_panel = None;
        if self.tabs[i].context.is_none() {
            state.before = Some(i);
        }
    }

    /// The active tab, kept on one that shows.
    pub fn settle(&self, state: &mut RibbonState) {
        if !self.is_visible(state, state.active_tab) {
            state.active_tab = state
                .before
                .filter(|b| self.is_visible(state, *b))
                .unwrap_or(0);
        }
    }

    /// The index of the ordinary tab called `title`.
    #[cfg(test)]
    pub fn tab_titled(&self, title: &str) -> Option<usize> {
        self.tabs
            .iter()
            .position(|t| t.context.is_none() && t.title == title)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ribbon::defs::opencalc_ribbon;

    fn title(r: &Ribbon, s: &RibbonState) -> &'static str {
        r.tabs[s.active_tab].title
    }

    #[test]
    fn selecting_a_block_shows_its_tab_and_clearing_goes_back() {
        let r = opencalc_ribbon();
        let mut s = RibbonState::default();
        let draw = r.tab_titled("Draw").unwrap();
        r.pick(&mut s, draw);
        r.follow(&mut s, vec![Context::Text]);
        assert_eq!(title(&r, &s), "Text");
        r.follow(&mut s, vec![]);
        assert_eq!(title(&r, &s), "Draw");
    }

    #[test]
    fn a_tab_picked_by_hand_stays_while_the_kind_stays() {
        let r = opencalc_ribbon();
        let mut s = RibbonState::default();
        r.follow(&mut s, vec![Context::Math]);
        let draw = r.tab_titled("Draw").unwrap();
        r.pick(&mut s, draw);
        r.follow(&mut s, vec![Context::Math]);
        assert_eq!(title(&r, &s), "Draw");
        r.follow(&mut s, vec![Context::Shape]);
        assert_eq!(title(&r, &s), "Shape");
        r.follow(&mut s, vec![]);
        assert_eq!(title(&r, &s), "Draw", "back to the tab picked by hand");
    }

    #[test]
    fn a_contextual_tab_shows_only_with_its_context() {
        let r = opencalc_ribbon();
        let mut s = RibbonState::default();
        let plot = r.tab_of(Context::Plot).unwrap();
        assert!(!r.is_visible(&s, plot));
        r.pick(&mut s, plot);
        assert_ne!(s.active_tab, plot, "a hidden tab cannot be picked");
        r.follow(&mut s, vec![Context::Plot]);
        assert!(r.visible(&s).contains(&plot));
        assert_eq!(s.active_tab, plot);
    }

    #[test]
    fn going_from_one_kind_to_another_and_back_to_none_returns_to_the_ordinary_tab() {
        let r = opencalc_ribbon();
        let mut s = RibbonState::default();
        let insert = r.tab_titled("Insert").unwrap();
        r.pick(&mut s, insert);
        r.follow(&mut s, vec![Context::Math]);
        r.follow(&mut s, vec![Context::Text]);
        r.follow(&mut s, vec![]);
        assert_eq!(title(&r, &s), "Insert");
    }

    #[test]
    fn editing_a_master_shows_the_master_tab_and_a_selection_on_it_wins() {
        let r = opencalc_ribbon();
        let mut s = RibbonState::default();
        r.follow(&mut s, vec![Context::Master]);
        assert_eq!(title(&r, &s), "Master");
        r.follow(&mut s, vec![Context::Text, Context::Master]);
        assert_eq!(title(&r, &s), "Text");
        assert!(r.is_visible(&s, r.tab_of(Context::Master).unwrap()));
        r.follow(&mut s, vec![Context::Master]);
        assert_eq!(title(&r, &s), "Master");
        r.follow(&mut s, vec![]);
        assert_eq!(title(&r, &s), "Home");
    }
}
