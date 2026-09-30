//! The sky over any place on Earth, right now: give a latitude and a
//! longitude, then walk the chart. Arrows move the crosshair, `+` and `-`
//! zoom, `c` and `n` turn the figures and the names on and off, Enter
//! names the star under the crosshair. Esc goes back to the place.
//!
//!   cargo run --release --example sky

use crust::{style, Crust, Pane};
use starmap::{pick, Opts, Projection, View};

fn main() {
    Crust::init();
    let (mut lat, mut lon) = (59.91, 10.75);
    let mut note = String::from("Enter takes the numbers shown; Esc on either quits.");
    loop {
        let (cols, rows) = Crust::terminal_size();
        let mut page = Pane::new(1, 1, cols, rows, 252, 0);
        page.set_text(&format!(
            "\n  {}\n\n  North and east are positive: Oslo is 59.91 and 10.75, Sydney -33.87 and 151.21.\n\n  {note}",
            style::bold("The sky over any place on Earth, now")
        ));
        page.full_refresh();
        let mut field = Pane::new(3, 8, cols.saturating_sub(4).min(60), 1, 255, 236);
        let Some(a) = field.ask_or_cancel("Latitude: ", &lat.to_string()) else { break };
        let Some(o) = field.ask_or_cancel("Longitude: ", &lon.to_string()) else { break };
        match (a.trim().parse::<f64>(), o.trim().parse::<f64>()) {
            (Ok(a), Ok(o)) if (-90.0..=90.0).contains(&a) && (-180.0..=180.0).contains(&o) => (lat, lon) = (a, o),
            _ => {
                note = "A latitude runs from -90 to 90 and a longitude from -180 to 180.".into();
                continue;
            }
        }
        let secs = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
        let jd = secs as f64 / 86400.0 + 2440587.5;
        let view = View::new(Projection::Horizon { lst_deg: starmap::lst_deg(jd, lon), lat_deg: lat });
        let title = format!("{} · {} UTC · zenith in the middle, north up", place(lat, lon), utc(secs));
        note = match pick(view, Opts::default(), &title) {
            Some(p) => format!("That was {}. Enter shows the sky again.", p.star.label()),
            None => "Enter shows the sky again.".into(),
        };
    }
    Crust::cleanup();
}

/// "59.91° N  10.75° E"
fn place(lat: f64, lon: f64) -> String {
    format!("{:.2}° {}  {:.2}° {}", lat.abs(), if lat < 0.0 { 'S' } else { 'N' }, lon.abs(), if lon < 0.0 { 'W' } else { 'E' })
}

/// "2026-10-01 00:30", from seconds since 1970 (Howard Hinnant's days-to-civil).
fn utc(secs: u64) -> String {
    let days = (secs / 86400) as i64 + 719468;
    let era = days.div_euclid(146097);
    let doe = days - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + (m <= 2) as i64;
    format!("{y}-{m:02}-{d:02} {:02}:{:02}", secs % 86400 / 3600, secs % 3600 / 60)
}
