use std::cmp::Ordering;

use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::symbols::Marker;
use ratatui::text::{Line, Span};
use ratatui::widgets::{
    Block, Borders, Cell, Paragraph, Row, Sparkline, Table, TableState, Wrap,
    canvas::{Canvas, Line as CanvasLine, Points},
};

use crate::asteroids::domain::orbit::earth_moon_barycenter_au;

use super::state::{JplStatus, Screen, State};

const BACKGROUND: Color = Color::Rgb(7, 13, 22);
const PANEL: Color = Color::Rgb(16, 27, 40);
const BORDER: Color = Color::Rgb(36, 65, 82);
const TEXT: Color = Color::Rgb(210, 224, 235);
const MUTED: Color = Color::Rgb(135, 164, 186);
const CYAN: Color = Color::Rgb(74, 218, 236);
const EARTH_PATH: Color = Color::Rgb(38, 130, 159);
const OBJECT_PATH: Color = Color::Rgb(205, 55, 107);
const AMBER: Color = Color::Rgb(248, 190, 97);
const GREEN: Color = Color::Rgb(96, 228, 162);
const RED: Color = Color::Rgb(255, 65, 102);

fn panel(title: &str) -> Block<'_> {
    Block::default()
        .borders(Borders::ALL)
        .border_style(Style::new().fg(BORDER))
        .title(Span::styled(title, Style::new().fg(CYAN)))
        .style(Style::new().bg(BACKGROUND).fg(TEXT))
}

pub fn draw(frame: &mut Frame, state: &State) {
    let area = frame.area();
    frame.render_widget(
        Block::default().style(Style::new().bg(BACKGROUND).fg(TEXT)),
        area,
    );
    if area.width < 46 || area.height < 15 {
        frame.render_widget(
            Paragraph::new("ORBITAL | Amplie o terminal (mínimo 46×15). q para sair.")
                .wrap(Wrap { trim: true }),
            area,
        );
        return;
    }
    let [header, main, footer] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Min(8),
        Constraint::Length(2),
    ])
    .areas(area);
    let title = match state.screen {
        Screen::Overview => "VISÃO GERAL",
        Screen::Approaches => "APROXIMAÇÕES",
    };
    let window = if state.follow_latest {
        "RECENTES"
    } else {
        "PERÍODO FIXO"
    };
    frame.render_widget(
        Paragraph::new(Line::from(vec![
            Span::styled(
                " ORBITAL ",
                Style::new()
                    .fg(BACKGROUND)
                    .bg(CYAN)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::raw(format!(
                "  {title}  •  {window}  {} — {}",
                state.range.start(),
                state.range.end()
            )),
        ])),
        header,
    );

    if state.screen == Screen::Approaches {
        let show_query = state.editing_query || !state.query.is_empty();
        let [search, ledger, details] = Layout::vertical([
            Constraint::Length(u16::from(show_query)),
            Constraint::Min(4),
            Constraint::Length(4),
        ])
        .areas(main);
        if show_query {
            let cursor = if state.editing_query { "▏" } else { "" };
            frame.render_widget(
                Paragraph::new(format!(" / Nome ou ID  {}{cursor}", state.query))
                    .style(Style::new().fg(CYAN).bg(PANEL)),
                search,
            );
        }
        approaches(frame, ledger, state);
        let selected = state.selected_row().map_or_else(
            || " Nenhuma aproximação selecionada.".to_owned(),
            |row| {
                format!(
                    " {} · ID {} · {} · {}\n Distância {} km | Velocidade {} km/h",
                    row.name,
                    row.key.asteroid_id,
                    row.key.date,
                    row.key.body,
                    row.distance_km,
                    row.velocity_kmh
                )
            },
        );
        frame.render_widget(
            Paragraph::new(selected).block(panel(" DETALHE · valores armazenados ")),
            details,
        );
    } else if area.width >= 92 && area.height >= 25 {
        let [left, right] =
            Layout::horizontal([Constraint::Percentage(64), Constraint::Percentage(36)])
                .areas(main);
        let [plot, ledger] =
            Layout::vertical([Constraint::Percentage(63), Constraint::Percentage(37)]).areas(left);
        let [stats, telemetry] =
            Layout::vertical([Constraint::Percentage(48), Constraint::Percentage(52)]).areas(right);
        orbit(frame, plot, state);
        approaches(frame, ledger, state);
        metrics(frame, stats, state);
        sources(frame, telemetry, state);
    } else {
        let [plot, ledger] =
            Layout::vertical([Constraint::Percentage(54), Constraint::Percentage(46)]).areas(main);
        orbit(frame, plot, state);
        approaches(frame, ledger, state);
    }

    let first = " 1 visão  2 tabela  / buscar  ↑↓ selecionar  Enter ver  n recentes  q sair";
    let second = " h risco  s ordem  [ ] período  r ler  Espaço pausar  +/- ritmo  p vista  0 reiniciar  d demo";
    frame.render_widget(
        Paragraph::new(format!("{first}\n{second}")).style(Style::new().fg(MUTED).bg(PANEL)),
        footer,
    );
}

fn orbit(frame: &mut Frame, area: Rect, state: &State) {
    let project = |point| state.projection.project(point);
    let header = format!(" SIMULATED · {} ", state.projection.label());
    let outer = panel(&header);
    let inner = outer.inner(area);
    frame.render_widget(outer, area);
    let [legend, source, canvas_area, info] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Length(1),
        Constraint::Min(1),
        Constraint::Length(1),
    ])
    .areas(inner);
    if canvas_area.is_empty() {
        return;
    }
    let show_object = state.shows_target_orbit();
    let position = if show_object {
        state.orbit.position(state.animation.seconds)
    } else {
        None
    };
    let jd = state.orbit.julian_date(state.animation.seconds);
    let earth = earth_moon_barycenter_au(jd);
    let path = if show_object {
        state.orbit.points.as_slice()
    } else {
        &[]
    };
    let object_path = path.iter().copied().map(project).collect::<Vec<_>>();
    let earth_path = state
        .orbit
        .earth_points
        .iter()
        .copied()
        .map(project)
        .collect::<Vec<_>>();
    let (x_bounds, y_bounds) = fitted_bounds(
        canvas_area,
        object_path
            .iter()
            .chain(&earth_path)
            .copied()
            .chain(earth.map(project)),
    );
    let step = grid_step((y_bounds[1] - y_bounds[0]) / 6.0);
    let x_ticks = grid_ticks(x_bounds, step);
    let y_ticks = grid_ticks(y_bounds, step);
    let grid = x_ticks
        .iter()
        .flat_map(|&x| y_ticks.iter().map(move |&y| (x, y)))
        .collect::<Vec<_>>();
    let axes = (0..=80)
        .flat_map(|n| {
            let fraction = f64::from(n) / 80.0;
            [
                (
                    (x_bounds[1] - x_bounds[0]).mul_add(fraction, x_bounds[0]),
                    0.0,
                ),
                (
                    0.0,
                    (y_bounds[1] - y_bounds[0]).mul_add(fraction, y_bounds[0]),
                ),
            ]
        })
        .collect::<Vec<_>>();
    let trajectory = Canvas::default()
        .background_color(BACKGROUND)
        .marker(Marker::Braille)
        .x_bounds(x_bounds)
        .y_bounds(y_bounds)
        .paint(|ctx| {
            ctx.draw(&Points {
                coords: &grid,
                color: BORDER,
            });
            ctx.draw(&Points {
                coords: &axes,
                color: BORDER,
            });
            ctx.layer();
            for (path, color) in [(&earth_path, EARTH_PATH), (&object_path, OBJECT_PATH)] {
                for segment in path.windows(2) {
                    let (x1, y1) = segment[0];
                    let (x2, y2) = segment[1];
                    ctx.draw(&CanvasLine {
                        x1,
                        y1,
                        x2,
                        y2,
                        color,
                    });
                }
                ctx.layer();
            }
        });
    frame.render_widget(
        Paragraph::new(Line::from(vec![
            Span::styled(" ☉ Sol  ", Style::new().fg(AMBER)),
            Span::styled(
                if earth.is_some() {
                    "⊕ Terra aprox.  "
                } else {
                    "⊕ Terra fora do intervalo  "
                },
                Style::new().fg(CYAN),
            ),
            Span::styled(
                if show_object { "◆ Objeto" } else { "" },
                Style::new().fg(RED),
            ),
        ])),
        legend,
    );
    let source_text = match (&state.target, show_object) {
        (Some(row), false) => format!(
            " Alvo: {} · {} · {}",
            row.name, row.key.asteroid_id, row.key.date
        ),
        _ => format!(" {} · {}", state.orbit.label, state.orbit.source),
    };
    frame.render_widget(
        Paragraph::new(source_text).style(Style::new().fg(MUTED)),
        source,
    );
    frame.render_widget(trajectory, canvas_area);
    let select_cell = |point| braille_cell(canvas_area, point, x_bounds, y_bounds);
    let sun_cell = select_cell((0.0, 0.0));
    let earth_cell = earth.and_then(|point| select_cell(project(point)));
    let object_cell = position.and_then(|point| select_cell(project(point)));
    for (cell, symbol, color) in [
        (sun_cell, "☉", AMBER),
        (earth_cell, "⊕", CYAN),
        (object_cell, "◆", RED),
    ] {
        if let Some(cell) = cell {
            frame.buffer_mut()[cell]
                .set_symbol(symbol)
                .set_style(Style::new().fg(color));
        }
    }
    if let Some(cell) = earth_cell.filter(|cell| Some(*cell) == object_cell) {
        frame.buffer_mut()[cell]
            .set_symbol("◈")
            .set_style(Style::new().fg(RED).bg(CYAN));
    }
    let info_text = position.map_or_else(
        || {
            state.target.as_ref().map_or_else(
                || " Vetor indisponível".to_owned(),
                |row| {
                    let status = match &state.jpl {
                        JplStatus::Disabled => "órbita precisa de contato JPL",
                        JplStatus::Loading(_) => "consultando SBDB",
                        _ => "órbita indisponível",
                    };
                    format!(
                        " {}: {:.2} km · {:.2} km/h · {status}",
                        row.key.body, row.distance_km, row.velocity_kmh
                    )
                },
            )
        },
        |[x, y, z]| {
            let distance = x.hypot(y).hypot(z);
            let motion = if state.animation.playing {
                format!("{}×", state.animation.speed)
            } else {
                "pausada".to_owned()
            };
            format!(
                " r☉={distance:.4} AU  Δt={:.1} d  {}  ·  grade {step:.2} AU",
                state.animation.seconds / 86_400.0,
                motion
            )
        },
    );
    frame.render_widget(
        Paragraph::new(if earth_cell.is_some() && earth_cell == object_cell {
            format!("{info_text}  ◈ sobreposição na projeção")
        } else {
            info_text
        })
        .style(Style::new().fg(MUTED)),
        info,
    );
}

fn fitted_bounds(area: Rect, points: impl Iterator<Item = (f64, f64)>) -> ([f64; 2], [f64; 2]) {
    let ([left, right], [bottom, top]) = points
        .fold(([0.0_f64; 2], [0.0_f64; 2]), |([l, r], [b, t]), (x, y)| {
            ([l.min(x), r.max(x)], [b.min(y), t.max(y)])
        });
    let aspect = f64::from(area.width) / (2.0 * f64::from(area.height));
    let half_y = ((top - bottom) / 2.0)
        .max((right - left) / (2.0 * aspect))
        .max(0.2)
        * 1.12;
    let half_x = half_y * aspect;
    let (center_x, center_y) = (left.midpoint(right), bottom.midpoint(top));
    (
        [center_x - half_x, center_x + half_x],
        [center_y - half_y, center_y + half_y],
    )
}

fn grid_step(span: f64) -> f64 {
    let decade = 10.0_f64.powf(span.log10().floor());
    let scaled = span / decade;
    decade
        * if scaled >= 5.0 {
            5.0
        } else if scaled >= 2.0 {
            2.0
        } else {
            1.0
        }
}

fn grid_ticks([lower, upper]: [f64; 2], step: f64) -> Vec<f64> {
    let first = (lower / step).ceil();
    (0..80)
        .map(|offset| (first + f64::from(offset)) * step)
        .take_while(|&value| value <= upper)
        .collect()
}

fn braille_cell(
    area: Rect,
    (x, y): (f64, f64),
    [left, right]: [f64; 2],
    [bottom, top]: [f64; 2],
) -> Option<(u16, u16)> {
    if area.is_empty() || !(left..=right).contains(&x) || !(bottom..=top).contains(&y) {
        return None;
    }
    // Use the Canvas dot grid (two columns and four rows per Braille cell).
    let dot_x = ((x - left) * (f64::from(area.width) * 2.0 - 1.0) / (right - left)).round() as u32;
    let dot_y = ((top - y) * (f64::from(area.height) * 4.0 - 1.0) / (top - bottom)).round() as u32;
    Some((area.x + (dot_x / 2) as u16, area.y + (dot_y / 4) as u16))
}

fn approaches(frame: &mut Frame, area: Rect, state: &State) {
    let heading = format!(
        " PREDICTED · {} entradas · {}{} ",
        state.visible.len(),
        state.sort.label(),
        if state.hazardous_only {
            " · apenas PHA"
        } else {
            ""
        }
    );
    let block = panel(&heading);
    let Some(snapshot) = &state.snapshot else {
        frame.render_widget(
            Paragraph::new(if state.database_error.is_some() {
                " Falha ao ler PostgreSQL. Pressione r para tentar novamente."
            } else {
                " Consultando o PostgreSQL…"
            })
            .block(block)
            .wrap(Wrap { trim: false }),
            area,
        );
        return;
    };
    if state.visible.is_empty() {
        frame.render_widget(
            Paragraph::new(
                " Sem registros no recorte ou no filtro atual. Cobertura da coleta desconhecida.",
            )
            .block(block)
            .wrap(Wrap { trim: false }),
            area,
        );
        return;
    }

    let visible_height = usize::from(area.height.saturating_sub(3).max(1));
    let offset = state
        .selected
        .saturating_sub(visible_height.saturating_sub(1));
    let rows = state
        .visible
        .iter()
        .skip(offset)
        .take(visible_height)
        .map(|&index| {
            let row = &snapshot.rows[index];
            let flash = state.flashes.get(&row.key);
            let flag = if flash.is_some_and(|flash| flash.is_new) {
                Span::styled("● NOVO", Style::new().fg(CYAN))
            } else if row.hazardous {
                Span::styled("PHA", Style::new().fg(RED))
            } else {
                Span::styled("—", Style::new().fg(MUTED))
            };
            Row::new([
                Cell::from(row.name.as_str()),
                Cell::from(row.key.date.format("%d/%m/%Y").to_string()),
                Cell::from(value_with_change(
                    row.distance_km,
                    flash.map(|value| value.distance),
                )),
                Cell::from(value_with_change(
                    row.velocity_kmh,
                    flash.map(|value| value.velocity),
                )),
                Cell::from(Line::from(flag)),
            ])
        });
    let table = Table::new(
        rows,
        [
            Constraint::Min(9),
            Constraint::Length(10),
            Constraint::Length(16),
            Constraint::Length(15),
            Constraint::Length(7),
        ],
    )
    .column_spacing(1)
    .header(
        Row::new(["OBJETO", "DATA", "DIST. KM", "VEL. KM/H", "CLASSE"])
            .style(Style::new().fg(MUTED).bg(PANEL)),
    )
    .block(block)
    .row_highlight_style(Style::new().bg(PANEL).add_modifier(Modifier::BOLD));
    let mut selection = TableState::default().with_selected(Some(state.selected - offset));
    frame.render_stateful_widget(table, area, &mut selection);
}

fn value_with_change(value: f64, change: Option<Ordering>) -> Line<'static> {
    let (arrow, color) = match change {
        Some(Ordering::Greater) => ("↑ ", GREEN),
        Some(Ordering::Less) => ("↓ ", RED),
        _ => ("  ", TEXT),
    };
    Line::styled(format!("{arrow}{value:.2}"), Style::new().fg(color))
}

fn metrics(frame: &mut Frame, area: Rect, state: &State) {
    let block = panel(" COMPUTED · contagem local ");
    let inner = block.inner(area);
    frame.render_widget(block, area);
    let [
        stats,
        total_label,
        total_chart,
        hazardous_label,
        hazardous_chart,
    ] = Layout::vertical([
        Constraint::Length(3),
        Constraint::Length(1),
        Constraint::Fill(1),
        Constraint::Length(1),
        Constraint::Fill(1),
    ])
    .areas(inner);
    let Some(snapshot) = &state.snapshot else {
        frame.render_widget(
            Paragraph::new(" Indicadores aguardam leitura.").style(Style::new().fg(MUTED)),
            inner,
        );
        return;
    };
    let counts = format!(
        " Asteroides              {}\n Potencialmente perigosos {}\n Aproximações            {}",
        snapshot.asteroid_count,
        snapshot.hazardous_count,
        snapshot.rows.len()
    );
    frame.render_widget(Paragraph::new(counts), stats);
    let width = usize::from(total_chart.width);
    let start = snapshot.daily_counts.len().saturating_sub(width);
    let total = &snapshot.daily_counts[start..];
    let max = total.iter().copied().max().unwrap_or(0).max(1);
    for (label, chart, label_area, values, color) in [
        (" TOTAL POR DIA", total_chart, total_label, total, CYAN),
        (
            " APROXIMAÇÕES PHA POR DIA",
            hazardous_chart,
            hazardous_label,
            &snapshot.daily_hazardous_counts[start..],
            RED,
        ),
    ] {
        frame.render_widget(
            Paragraph::new(label).style(Style::new().fg(color)),
            label_area,
        );
        frame.render_widget(
            Sparkline::default()
                .data(values)
                .max(max)
                .style(Style::new().fg(color)),
            chart,
        );
    }
}

fn sources(frame: &mut Frame, area: Rect, state: &State) {
    let database = if state.database_error.is_some() {
        " PostgreSQL  ● ERRO / DADOS ANTIGOS".to_owned()
    } else if state.refresh_pending {
        " PostgreSQL  ◌ LENDO".to_owned()
    } else {
        " PostgreSQL  ● OK".to_owned()
    };
    let timestamp = state.snapshot.as_ref().map_or_else(
        || " Sem leitura concluída".to_owned(),
        |snapshot| {
            format!(
                " Lido {} UTC · {} ms",
                snapshot.read_at.format("%H:%M:%S"),
                snapshot.latency.as_millis()
            )
        },
    );
    let external = match &state.jpl {
        JplStatus::Disabled => " SBDB        ○ CONFIGURE CONTATO".to_owned(),
        JplStatus::Ready => " SBDB        ○ SOB DEMANDA".to_owned(),
        JplStatus::Loading(id) => format!(" SBDB        ◌ BUSCANDO {id}"),
        JplStatus::Failed(message) => format!(" SBDB · {message}"),
        JplStatus::Available { fetched_at, cached } => format!(
            " SBDB {} · {} UTC",
            if *cached { "CACHE" } else { "● OK" },
            fetched_at.format("%d/%m %H:%M:%S")
        ),
    };
    let synchronization = match state
        .snapshot
        .as_ref()
        .map(|snapshot| &snapshot.synchronization)
    {
        Some(Ok(Some(run))) => {
            let window = format!(
                " NASA {} – {}",
                run.start_date.format("%d/%m"),
                run.end_date.format("%d/%m")
            );
            match (run.finished_at, &run.error_code) {
                (None, _) => format!(
                    "{window}\n Iniciada {} UTC",
                    run.started_at.format("%d/%m %H:%M")
                ),
                (Some(finished), Some(_)) => {
                    format!("{window}\n Falhou {} UTC", finished.format("%d/%m %H:%M"))
                }
                (Some(finished), None) => format!(
                    "{window}\n {} gravados · {} falhas\n {} UTC",
                    run.persisted.unwrap_or_default(),
                    run.failed.unwrap_or_default(),
                    finished.format("%d/%m %H:%M")
                ),
            }
        }
        Some(Err(_)) => " Histórico de coleta indisponível".to_owned(),
        _ => " Sem tentativa de coleta no recorte".to_owned(),
    };
    let labels = format!(
        "{database}\n{timestamp}\n{external}\n\n{synchronization}\n\n ↑↓ mudança de valor · ● novo"
    );
    frame.render_widget(
        Paragraph::new(labels)
            .block(panel(" FONTES · telemetria "))
            .wrap(Wrap { trim: false }),
        area,
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::NaiveDate;
    use ratatui::{Terminal, backend::TestBackend};

    use crate::asteroids::domain::value_objects::date_range::DateRange;

    #[test]
    fn dashboard_names_simulations_and_does_not_fabricate_a_snapshot() {
        let date = NaiveDate::from_ymd_opt(2026, 12, 1).unwrap();
        let state = State::new(DateRange::new(date, date).unwrap(), false);
        let mut terminal = Terminal::new(TestBackend::new(120, 34)).unwrap();
        terminal.draw(|frame| draw(frame, &state)).unwrap();
        let text = terminal
            .backend()
            .buffer()
            .content()
            .iter()
            .map(|cell| cell.symbol())
            .collect::<String>();

        assert!(text.contains("SIMULATED"));
        assert!(text.contains("Elementos sintéticos"));
        assert!(text.contains("Terra aprox."));
        assert!(text.contains("PREDICTED"));
        assert!(text.contains("Sem leitura concluída"));
        assert!(!text.contains("PostgreSQL  ● OK"));
        assert!(
            terminal
                .backend()
                .buffer()
                .content()
                .iter()
                .any(|cell| cell.symbol() == "◆" && cell.fg == RED)
        );
        assert!(
            terminal
                .backend()
                .buffer()
                .content()
                .iter()
                .filter(|cell| cell.symbol() == "⊕" && cell.fg == CYAN)
                .count()
                >= 2
        );
    }

    #[test]
    fn marker_uses_the_cell_containing_the_rasterized_point() {
        let area = Rect::new(4, 7, 10, 4);
        let bounds = [-1.0, 1.0];
        assert_eq!(
            braille_cell(area, (-1.0, 1.0), bounds, bounds),
            Some((4, 7))
        );
        assert_eq!(braille_cell(area, (0.0, 0.0), bounds, bounds), Some((9, 9)));
        assert_eq!(
            braille_cell(area, (1.0, -1.0), bounds, bounds),
            Some((13, 10))
        );
        assert_eq!(braille_cell(area, (1.1, 0.0), bounds, bounds), None);
    }

    #[test]
    fn fits_both_orbits_using_one_physical_scale() {
        let points = [(-3.0, -1.0), (1.2, 1.3), (0.0, 0.0)];
        for area in [Rect::new(0, 0, 100, 16), Rect::new(0, 0, 25, 20)] {
            let (xb, yb) = fitted_bounds(area, points.into_iter());
            assert!(
                points
                    .into_iter()
                    .all(|point| braille_cell(area, point, xb, yb).is_some())
            );
            let xscale = (xb[1] - xb[0]) / f64::from(area.width);
            let yscale = (yb[1] - yb[0]) / (2.0 * f64::from(area.height));
            assert!((xscale - yscale).abs() < 1e-12);
        }
    }
}
