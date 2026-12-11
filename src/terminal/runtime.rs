use std::collections::HashMap;
use std::io;
use std::time::{Duration, Instant};

use chrono::{DateTime, Utc};
use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use ratatui::{DefaultTerminal, Terminal, backend::TestBackend};
use sqlx::PgPool;
use tokio::sync::{mpsc, watch};
use tokio::time::{self, MissedTickBehavior};

use crate::asteroids::application::errors::ApplicationError;
use crate::asteroids::domain::value_objects::date_range::DateRange;
use crate::asteroids::infrastructure::providers::jpl_orbit_provider::{JplOrbit, JplOrbitProvider};

use super::feed::{DatabaseFeed, Snapshot, WindowRequest};
use super::orbit::OrbitTrack;
use super::state::{JplStatus, Screen, State};
use super::view;

enum Update {
    Database(
        WindowRequest,
        Result<(DateRange, Snapshot), ApplicationError>,
    ),
    Orbit(String, Result<(OrbitTrack, DateTime<Utc>, bool), String>),
}

pub async fn snapshot(pool: PgPool, request: WindowRequest) -> io::Result<String> {
    let (range, snapshot) = DatabaseFeed::new(pool)
        .load(request)
        .await
        .map_err(|error| io::Error::other(format!("{error:?}")))?;
    let mut state = State::new(range, false);
    state.follow_latest = request == WindowRequest::Recent;
    state.update(range, Ok(snapshot), Instant::now());
    let mut terminal = Terminal::new(TestBackend::new(120, 34)).expect("TestBackend is infallible");
    terminal
        .draw(|frame| view::draw(frame, &state))
        .expect("TestBackend is infallible");
    let mut output = String::new();
    for y in 0..34 {
        for x in 0..120 {
            output.push_str(terminal.backend().buffer()[(x, y)].symbol());
        }
        output.push('\n');
    }
    Ok(output)
}

pub async fn run(
    pool: PgPool,
    request: WindowRequest,
    refresh_interval: Duration,
    jpl: Option<JplOrbitProvider>,
) -> io::Result<()> {
    if refresh_interval.is_zero() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "O intervalo de atualização deve ser positivo.",
        ));
    }
    let feed = DatabaseFeed::new(pool);
    let range = feed
        .resolve(request)
        .await
        .map_err(|error| io::Error::other(format!("{error:?}")))?;
    let mut terminal = ratatui::try_init()?;
    let _restore = RestoreTerminal;
    let (request_tx, request_rx) = watch::channel(request);
    let (update_tx, mut update_rx) = mpsc::channel(4);
    let db = tokio::spawn(database_worker(
        feed,
        request_rx,
        update_tx.clone(),
        refresh_interval,
    ));
    let (orbit_tx, orbit_rx) = mpsc::channel(1);
    let mut state = State::new(range, jpl.is_some());
    state.follow_latest = request == WindowRequest::Recent;
    let jpl = jpl.map(|provider| tokio::spawn(jpl_worker(provider, orbit_rx, update_tx)));
    let result = event_loop(
        &mut terminal,
        &mut state,
        &request_tx,
        &mut update_rx,
        &orbit_tx,
    )
    .await;

    db.abort();
    let _ = db.await;
    if let Some(worker) = jpl {
        worker.abort();
        let _ = worker.await;
    }
    result
}

struct RestoreTerminal;

impl Drop for RestoreTerminal {
    fn drop(&mut self) {
        let _ = ratatui::try_restore();
    }
}

async fn event_loop(
    terminal: &mut DefaultTerminal,
    state: &mut State,
    request_tx: &watch::Sender<WindowRequest>,
    update_rx: &mut mpsc::Receiver<Update>,
    orbit_tx: &mpsc::Sender<String>,
) -> io::Result<()> {
    let mut timer = time::interval(Duration::from_millis(50));
    timer.set_missed_tick_behavior(MissedTickBehavior::Skip);
    let mut previous = Instant::now();
    let mut dirty = true;

    loop {
        tokio::select! {
            tick = timer.tick() => {
                let now = tick.into_std();
                dirty |= state.tick(now, now.saturating_duration_since(previous));
                previous = now;

                // Bound work per frame on terminals with a large input backlog.
                for _ in 0..32 {
                    if !event::poll(Duration::ZERO)? {
                        break;
                    }
                    match event::read()? {
                        Event::Key(key) if key.kind != KeyEventKind::Release => {
                            if handle_key(state, key, request_tx, orbit_tx) { return Ok(()); }
                            dirty = true;
                        }
                        Event::Resize(_, _) => dirty = true,
                        _ => {}
                    }
                }
                if dirty {
                    terminal.draw(|frame| view::draw(frame, state))?;
                    dirty = false;
                }
            }
            event = update_rx.recv() => match event {
                Some(Update::Database(request, result)) if *request_tx.borrow() == request => {
                    dirty |= match result {
                        Ok((range, snapshot)) => {
                            state.set_range(range);
                            state.update(range, Ok(snapshot), Instant::now())
                        }
                        Err(error) => state.update(state.range, Err(error), Instant::now()),
                    };
                }
                Some(Update::Orbit(id, result)) if state.target.as_ref().is_some_and(|row| row.key.asteroid_id == id) => {
                    state.jpl = match result {
                        Ok((track, fetched_at, cached)) => {
                            state.orbit = track;
                            state.animation.seconds = 0.0;
                            JplStatus::Available { fetched_at, cached }
                        }
                        Err(error) => JplStatus::Failed(error),
                    };
                    dirty = true;
                }
                Some(_) => {}
                None => return Err(io::Error::other("Os workers do terminal foram encerrados.")),
            }
        }
    }
}

fn handle_key(
    state: &mut State,
    key: KeyEvent,
    request_tx: &watch::Sender<WindowRequest>,
    orbit_tx: &mpsc::Sender<String>,
) -> bool {
    if matches!(key.code, KeyCode::Char('c')) && key.modifiers.contains(KeyModifiers::CONTROL) {
        return true;
    }
    if state.editing_query {
        match key.code {
            KeyCode::Enter => state.editing_query = false,
            KeyCode::Esc => {
                state.editing_query = false;
                return false;
            }
            KeyCode::Backspace => {
                let mut query = state.query.clone();
                query.pop();
                state.set_query(query);
                return false;
            }
            KeyCode::Char(character)
                if !key
                    .modifiers
                    .intersects(KeyModifiers::CONTROL | KeyModifiers::ALT) =>
            {
                let mut query = state.query.clone();
                query.push(character);
                state.set_query(query);
                return false;
            }
            KeyCode::Up | KeyCode::Down | KeyCode::PageUp | KeyCode::PageDown => {}
            _ => return false,
        }
    }
    match key.code {
        KeyCode::Char('q') | KeyCode::Esc => return true,
        KeyCode::Char('1') => state.screen = Screen::Overview,
        KeyCode::Char('2') => state.screen = Screen::Approaches,
        KeyCode::Char('/') => {
            state.screen = Screen::Approaches;
            state.editing_query = true;
        }
        KeyCode::Delete => state.set_query(String::new()),
        KeyCode::Tab => {
            state.screen = if state.screen == Screen::Overview {
                Screen::Approaches
            } else {
                Screen::Overview
            }
        }
        KeyCode::Up => state.move_selection(-1),
        KeyCode::Down => state.move_selection(1),
        KeyCode::PageUp => state.move_selection(-10),
        KeyCode::PageDown => state.move_selection(10),
        KeyCode::Char('h') => state.toggle_filter(),
        KeyCode::Char('s') => state.cycle_sort(),
        KeyCode::Char('p') => state.projection = state.projection.next(),
        KeyCode::Char('0') => state.animation.seconds = 0.0,
        KeyCode::Char(' ') => state.animation.playing = !state.animation.playing,
        KeyCode::Char('+' | '=') => state.animation.speed = (state.animation.speed * 2.0).min(8.0),
        KeyCode::Char('-') => state.animation.speed = (state.animation.speed / 2.0).max(0.125),
        KeyCode::Char(ch @ ('[' | ']')) if state.change_range(ch == ']') => {
            state.follow_latest = false;
            request_tx.send_replace(WindowRequest::Fixed(state.range));
        }
        KeyCode::Char('n') => {
            state.follow_latest = true;
            state.refresh_pending = true;
            request_tx.send_replace(WindowRequest::Recent);
        }
        KeyCode::Char('r') => {
            state.refresh_pending = true;
            let request = *request_tx.borrow();
            request_tx.send_replace(request);
        }
        KeyCode::Char('d') => state.show_demo(),
        KeyCode::Enter => {
            if let Some(id) = state.select_target() {
                state.jpl = if orbit_tx.try_send(id.clone()).is_ok() {
                    JplStatus::Loading(id)
                } else {
                    JplStatus::Failed("CONSULTA EM ANDAMENTO · TENTE DE NOVO".to_owned())
                };
            }
        }
        _ => {}
    }
    false
}

async fn database_worker(
    feed: DatabaseFeed,
    mut request_rx: watch::Receiver<WindowRequest>,
    events: mpsc::Sender<Update>,
    refresh_interval: Duration,
) {
    let mut refresh = time::interval(refresh_interval);
    refresh.set_missed_tick_behavior(MissedTickBehavior::Skip);
    refresh.tick().await;
    loop {
        let request = *request_rx.borrow_and_update();
        let result = feed.load(request).await;
        if events
            .send(Update::Database(request, result))
            .await
            .is_err()
        {
            return;
        }
        tokio::select! {
            _ = refresh.tick() => {}
            changed = request_rx.changed() => {
                if changed.is_err() { return; }
            }
        }
    }
}

async fn jpl_worker(
    provider: JplOrbitProvider,
    mut request: mpsc::Receiver<String>,
    events: mpsc::Sender<Update>,
) {
    let mut cache = HashMap::<String, JplOrbit>::new();
    let mut next_request = Instant::now();
    while let Some(id) = request.recv().await {
        let cached = cache
            .get(&id)
            .filter(|orbit| Utc::now() - orbit.fetched_at < chrono::TimeDelta::hours(24));
        let (result, used_cache) = if let Some(orbit) = cached {
            (Ok(orbit.clone()), true)
        } else if Instant::now() < next_request {
            (Err("AGUARDE O INTERVALO ENTRE CONSULTAS".to_owned()), false)
        } else {
            let fetched = provider.by_spk(&id).await;
            next_request = Instant::now()
                + if fetched.is_ok() {
                    Duration::from_secs(2)
                } else {
                    Duration::from_secs(60)
                };
            match fetched {
                Ok(orbit) => {
                    cache.insert(id.clone(), orbit.clone());
                    (Ok(orbit), false)
                }
                Err(error) => (Err(format!("CONSULTA FALHOU ({error:?})")), false),
            }
        };
        let update = result.and_then(|orbit| {
            let provenance = format!(
                "SBDB #{} · JD {:.5} TDB",
                orbit.solution_id, orbit.epoch_jd_tdb
            );
            let track = OrbitTrack::new(orbit.elements, orbit.name, provenance, orbit.epoch_jd_tdb)
                .ok_or_else(|| "ÓRBITA ELÍPTICA INDISPONÍVEL".to_owned())?;
            Ok((track, orbit.fetched_at, used_cache))
        });
        if events.send(Update::Orbit(id, update)).await.is_err() {
            return;
        }
    }
}
