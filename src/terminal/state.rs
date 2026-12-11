use std::cmp::Ordering;
use std::collections::HashMap;
use std::time::{Duration, Instant};

use chrono::{DateTime, Days, Utc};

use super::feed::{ApproachKey, ApproachRow, Snapshot};
use super::orbit::{Animation, OrbitTrack, Projection};
use crate::asteroids::application::errors::ApplicationError;
use crate::asteroids::domain::value_objects::date_range::DateRange;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    Overview,
    Approaches,
}

#[derive(Default)]
pub enum Sort {
    Distance,
    Velocity,
    #[default]
    Date,
}

impl Sort {
    pub fn label(&self) -> &'static str {
        match self {
            Self::Distance => "distância",
            Self::Velocity => "velocidade",
            Self::Date => "mais recentes",
        }
    }

    fn compare(&self, a: &ApproachRow, b: &ApproachRow) -> Ordering {
        match self {
            Self::Distance => a.distance_km.total_cmp(&b.distance_km),
            Self::Velocity => b.velocity_kmh.total_cmp(&a.velocity_kmh),
            Self::Date => b.key.date.cmp(&a.key.date),
        }
        .then_with(|| a.key.date.cmp(&b.key.date))
        .then_with(|| a.key.asteroid_id.cmp(&b.key.asteroid_id))
        .then_with(|| a.key.body.cmp(&b.key.body))
    }
}

pub struct Flash {
    pub distance: Ordering,
    pub velocity: Ordering,
    pub is_new: bool,
    until: Instant,
}

pub enum JplStatus {
    Disabled,
    Ready,
    Loading(String),
    Available {
        fetched_at: DateTime<Utc>,
        cached: bool,
    },
    Failed(String),
}

pub struct State {
    pub screen: Screen,
    pub range: DateRange,
    pub follow_latest: bool,
    pub snapshot: Option<Snapshot>,
    pub database_error: Option<ApplicationError>,
    pub refresh_pending: bool,
    pub hazardous_only: bool,
    pub query: String,
    pub editing_query: bool,
    pub sort: Sort,
    pub visible: Vec<usize>,
    pub selected: usize,
    pub flashes: HashMap<ApproachKey, Flash>,
    pub orbit: OrbitTrack,
    pub target: Option<ApproachRow>,
    pub animation: Animation,
    pub projection: Projection,
    pub jpl: JplStatus,
}

impl State {
    pub fn new(range: DateRange, jpl_enabled: bool) -> Self {
        Self {
            screen: Screen::Overview,
            range,
            follow_latest: false,
            snapshot: None,
            database_error: None,
            refresh_pending: true,
            hazardous_only: false,
            query: String::new(),
            editing_query: false,
            sort: Sort::default(),
            visible: Vec::new(),
            selected: 0,
            flashes: HashMap::new(),
            orbit: OrbitTrack::demo(),
            target: None,
            animation: Animation::default(),
            projection: Projection::default(),
            jpl: if jpl_enabled {
                JplStatus::Ready
            } else {
                JplStatus::Disabled
            },
        }
    }

    pub fn update(
        &mut self,
        range: DateRange,
        result: Result<Snapshot, ApplicationError>,
        now: Instant,
    ) -> bool {
        if range != self.range {
            return false;
        }
        self.refresh_pending = false;
        let next = match result {
            Ok(snapshot) => snapshot,
            Err(error) => {
                self.database_error = Some(error);
                return true;
            }
        };
        let selected = self.selected_row().map(|row| row.key.clone());
        self.database_error = None;
        if let Some(previous) = &self.snapshot {
            let previous_rows: HashMap<_, _> =
                previous.rows.iter().map(|row| (&row.key, row)).collect();
            let until = now + Duration::from_secs(3);
            for row in &next.rows {
                let old = previous_rows.get(&row.key);
                let distance = old.map_or(Ordering::Equal, |old| {
                    row.distance_km.total_cmp(&old.distance_km)
                });
                let velocity = old.map_or(Ordering::Equal, |old| {
                    row.velocity_kmh.total_cmp(&old.velocity_kmh)
                });
                if old.is_none() || distance != Ordering::Equal || velocity != Ordering::Equal {
                    self.flashes.insert(
                        row.key.clone(),
                        Flash {
                            distance,
                            velocity,
                            is_new: old.is_none(),
                            until,
                        },
                    );
                }
            }
        }
        self.snapshot = Some(next);
        self.rebuild_view();
        if let Some(key) = selected
            && let Some(snapshot) = &self.snapshot
            && let Some(index) = self
                .visible
                .iter()
                .position(|&index| snapshot.rows[index].key == key)
        {
            self.selected = index;
        }
        true
    }

    pub fn selected_row(&self) -> Option<&ApproachRow> {
        self.snapshot
            .as_ref()?
            .rows
            .get(*self.visible.get(self.selected)?)
    }

    pub fn move_selection(&mut self, offset: isize) {
        self.selected = self
            .selected
            .saturating_add_signed(offset)
            .min(self.visible.len().saturating_sub(1));
    }

    pub fn change_range(&mut self, forwards: bool) -> bool {
        let days = Days::new(self.range.inclusive_days() as u64);
        let shift = |date: chrono::NaiveDate| {
            if forwards {
                date.checked_add_days(days)
            } else {
                date.checked_sub_days(days)
            }
        };
        let Some((start, end)) = shift(self.range.start()).zip(shift(self.range.end())) else {
            return false;
        };
        let Ok(range) = DateRange::new(start, end) else {
            return false;
        };
        self.set_range(range);
        true
    }

    pub fn set_range(&mut self, range: DateRange) {
        if self.range == range {
            return;
        }
        self.range = range;
        self.snapshot = None;
        self.database_error = None;
        self.refresh_pending = true;
        self.visible.clear();
        self.selected = 0;
        self.flashes.clear();
    }

    pub fn set_query(&mut self, query: String) {
        self.query = query;
        self.selected = 0;
        self.rebuild_view();
    }

    pub fn select_target(&mut self) -> Option<String> {
        let row = self.selected_row()?.clone();
        let same_object = self
            .target
            .as_ref()
            .is_some_and(|old| old.key.asteroid_id == row.key.asteroid_id);
        let id = row.key.asteroid_id.clone();
        self.target = Some(row);
        self.screen = Screen::Overview;
        if same_object
            && matches!(
                self.jpl,
                JplStatus::Available { .. } | JplStatus::Loading(_)
            )
        {
            return None;
        }
        self.orbit = OrbitTrack::demo();
        self.animation.seconds = 0.0;
        (!matches!(self.jpl, JplStatus::Disabled)).then_some(id)
    }

    pub fn show_demo(&mut self) {
        self.target = None;
        self.orbit = OrbitTrack::demo();
        self.animation.seconds = 0.0;
        if !matches!(self.jpl, JplStatus::Disabled) {
            self.jpl = JplStatus::Ready;
        }
    }

    pub fn shows_target_orbit(&self) -> bool {
        self.target.is_none() || matches!(self.jpl, JplStatus::Available { .. })
    }

    pub fn cycle_sort(&mut self) {
        self.sort = match self.sort {
            Sort::Distance => Sort::Velocity,
            Sort::Velocity => Sort::Date,
            Sort::Date => Sort::Distance,
        };
        self.selected = 0;
        self.rebuild_view();
    }

    pub fn toggle_filter(&mut self) {
        self.hazardous_only = !self.hazardous_only;
        self.selected = 0;
        self.rebuild_view();
    }

    pub fn tick(&mut self, now: Instant, elapsed: Duration) -> bool {
        let previous = self.flashes.len();
        self.flashes.retain(|_, flash| flash.until > now);
        let animating = self.screen == Screen::Overview
            && self.animation.advance(elapsed, self.orbit.period_seconds);
        animating || self.flashes.len() != previous
    }

    fn rebuild_view(&mut self) {
        self.visible.clear();
        if let Some(snapshot) = &self.snapshot {
            let query = self.query.trim().to_lowercase();
            self.visible.extend(
                snapshot
                    .rows
                    .iter()
                    .enumerate()
                    .filter(|(_, row)| !self.hazardous_only || row.hazardous)
                    .filter(|(_, row)| {
                        query.is_empty()
                            || row.key.asteroid_id.contains(&query)
                            || row.name.to_lowercase().contains(&query)
                    })
                    .map(|(index, _)| index),
            );
            self.visible
                .sort_by(|&a, &b| self.sort.compare(&snapshot.rows[a], &snapshot.rows[b]));
        }
        self.selected = self.selected.min(self.visible.len().saturating_sub(1));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::NaiveDate;

    fn test_range() -> DateRange {
        let date = NaiveDate::from_ymd_opt(2026, 12, 1).unwrap();
        DateRange::new(date, date).unwrap()
    }

    fn snapshot(range: DateRange, values: &[(&str, f64, f64)]) -> Snapshot {
        Snapshot {
            read_at: Utc::now(),
            latency: Duration::from_millis(1),
            asteroid_count: values.len(),
            hazardous_count: usize::from(!values.is_empty()),
            rows: values
                .iter()
                .map(|&(id, distance_km, velocity_kmh)| ApproachRow {
                    key: ApproachKey {
                        asteroid_id: id.into(),
                        date: range.start(),
                        body: "Earth".into(),
                    },
                    name: id.into(),
                    distance_km,
                    velocity_kmh,
                    hazardous: id == "a",
                })
                .collect(),
            daily_counts: vec![values.len() as u64],
            daily_hazardous_counts: vec![u64::from(values.iter().any(|&(id, _, _)| id == "a"))],
            synchronization: Ok(None),
        }
    }

    #[test]
    fn changes_are_compared_to_the_previous_read_and_expire() {
        let range = test_range();
        let mut state = State::new(range, false);
        let now = Instant::now();
        state.update(range, Ok(snapshot(range, &[("a", 200.0, 10.0)])), now);
        assert!(state.flashes.is_empty());

        state.update(
            range,
            Ok(snapshot(range, &[("a", 150.0, 20.0), ("b", 300.0, 10.0)])),
            now,
        );
        let flash = &state.flashes[&state.selected_row().unwrap().key];
        assert_eq!(
            (flash.distance, flash.velocity, flash.is_new),
            (Ordering::Less, Ordering::Greater, false)
        );
        assert!(state.flashes.values().any(|flash| flash.is_new));
        state.toggle_filter();
        assert_eq!(state.visible.len(), 1);
        state.tick(now + Duration::from_secs(4), Duration::from_millis(50));
        assert!(state.flashes.is_empty());
    }

    #[test]
    fn ignores_responses_for_a_previous_period() {
        let range = test_range();
        let mut state = State::new(range, false);
        assert!(state.change_range(true));
        assert!(!state.update(
            range,
            Ok(snapshot(range, &[("a", 200.0, 10.0)])),
            Instant::now()
        ));
        assert!(state.snapshot.is_none());
        assert!(state.refresh_pending);
    }

    #[test]
    fn sorts_by_latest_date_and_selects_a_search_result_without_a_mock_orbit() {
        let mut state = State::new(test_range(), false);
        let mut data = snapshot(state.range, &[("old", 10.0, 20.0), ("recent", 90.0, 50.0)]);
        data.rows[1].key.date = data.rows[0].key.date.succ_opt().unwrap();
        data.rows[0].name = "Objeto Apophis".into();
        state.update(state.range, Ok(data), Instant::now());
        assert_eq!(state.selected_row().unwrap().key.asteroid_id, "recent");
        state.set_query("APOPHIS".into());
        assert_eq!(state.visible.len(), 1);
        assert_eq!(state.select_target(), None);
        assert_eq!(state.target.as_ref().unwrap().key.asteroid_id, "old");
        assert!(!state.shows_target_orbit());
        state.show_demo();
        assert!(state.shows_target_orbit());
    }
}
