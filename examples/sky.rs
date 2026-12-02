//! The sky over any place on Earth, right now: give a latitude and a
//! longitude, then walk the chart. Arrows move the crosshair, `+` and `-`
//! zoom, `c` and `n` turn the figures and the names on and off, Enter
//! names the star under the crosshair. Esc goes back to the place.
//!
//!   cargo run --release --example sky
//!   cargo run --release --example sky -- --at 59.91,10.75 --find orion
//!   cargo run --release --example sky -- --png sky.png --find sirius --size 160x45

use crust::{style, Crust, Pane};
use starmap::{pick, Found, Opts, Projection, View};

/// The place when none is given: Oslo.
const HOME: (f64, f64) = (59.91, 10.75);

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a == "-h" || a == "--help") {
        println!("sky — the sky over any place on Earth, now (Fe2O3 suite)");
        println!();
        println!("Usage: sky [--at LAT,LON] [--find TEXT]   (open on a star or a constellation)");
        println!("       sky --png FILE [--at LAT,LON] [--find TEXT] [--size 120x50]");
        println!();
        println!("With --at or --find the sky opens at once, over Oslo unless --at says where.");
        return;
    }
    let flag = |name: &str| args.iter().position(|a| a == name).and_then(|i| args.get(i + 1));
    let at = flag("--at").map(|s| {
        parse_at(s).unwrap_or_else(|| {
            eprintln!("--at takes a latitude and a longitude, like 59.91,10.75");
            std::process::exit(2)
        })
    });
    let query = flag("--find");
    let mut found = query.and_then(|q| starmap::find(q));
    if let Some(i) = args.iter().position(|a| a == "--png") {
        std::process::exit(png(args.get(i + 1), flag("--size"), at, query, found.as_ref()));
    }

    Crust::init();
    let (mut lat, mut lon) = at.unwrap_or(HOME);
    let mut note = String::from("Enter takes the numbers shown; Esc on either quits.");
    if let (Some(q), None) = (query, &found) {
        note = format!("Nothing found for {q}. {note}");
    }
    // With a place or a find the sky comes first; Esc still goes back to the place.
    let mut ask = at.is_none() && found.is_none();
    loop {
        if ask {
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
        }
        ask = true;
        let (view, title) = sky(lat, lon, now(), found.take().as_ref());
        note = match pick(view, Opts::default(), &title) {
            Some(p) => format!("That was {}. Enter shows the sky again.", p.star.label()),
            None => "Enter shows the sky again.".into(),
        };
    }
    Crust::cleanup();
}

/// The view of the sky over (`lat`, `lon`) at `secs`, and its title. With
/// `found`, the view is centred on it and zoomed to it: in the sky over
/// the place now when all of it is up, else at the hour it stands
/// highest, else, as it never rises there, on the map of its half of the
/// sky.
fn sky(lat: f64, lon: f64, secs: u64, found: Option<&Found>) -> (View, String) {
    let lst = |secs: u64| starmap::lst_deg(secs as f64 / 86400.0 + 2440587.5, lon);
    let over = |secs: u64| Projection::Horizon { lst_deg: lst(secs), lat_deg: lat };
    let when = |secs: u64| format!("{} · {} UTC", place(lat, lon), utc(secs));
    let Some(f) = found else {
        return (View::new(over(secs)), format!("{} · zenith in the middle, north up", when(secs)));
    };
    let up = |secs: u64| starmap::altaz(f.ra, f.dec, lst(secs), lat).0 > f.radius_deg;
    // The sky turns 360.9856° a day, and a star is highest when the
    // sidereal time is its right ascension.
    let highest = secs + ((f.ra - lst(secs)).rem_euclid(360.0) / 360.985_647 * 86400.0) as u64;
    let (proj, title) = if up(secs) {
        (over(secs), format!("{} · {}", when(secs), f.name))
    } else if up(highest) {
        (over(highest), format!("{} · {} at its highest", when(highest), f.name))
    } else {
        (Projection::Hemisphere { north: f.dec >= 0.0 }, format!("{} · {}, which never rises here", when(secs), f.name))
    };
    let mut view = View::new(proj);
    if let Some(p) = view.place(f.ra, f.dec) {
        view.pan = p;
    }
    // A constellation fills most of the height; a star gets about as much
    // sky around it as a small constellation does.
    view.zoom = (70.0 / f.radius_deg.max(15.0)).clamp(1.0, 60.0);
    (view, title)
}

/// `sky --png FILE`: the chart the picker would open on, `--size` cells of
/// ten by twenty pixels, written to FILE.
fn png(out: Option<&String>, size: Option<&String>, at: Option<(f64, f64)>, query: Option<&String>, found: Option<&Found>) -> i32 {
    let Some(out) = out else {
        eprintln!("--png needs a file name");
        return 2;
    };
    if let (Some(q), None) = (query, found) {
        eprintln!("Nothing found for {q}");
        return 2;
    }
    let (cols, rows) = size
        .and_then(|s| {
            let (a, b) = s.split_once('x')?;
            Some((a.parse().ok()?, b.parse().ok()?))
        })
        .filter(|&(c, r): &(u16, u16)| c > 0 && r > 0)
        .unwrap_or((120, 50));
    let (lat, lon) = at.unwrap_or(HOME);
    let (view, title) = sky(lat, lon, now(), found);
    let mut p = starmap::picture(&view, &Opts::default(), &[], &[], 1, 1, cols, rows, Some((10, 20)));
    // The ring the picker puts round the star under its crosshair.
    if let Some(&(_, x, y)) = found.and_then(|f| f.star).and_then(|i| p.placed.iter().find(|&&(j, _, _)| j == i)) {
        let dot = (p.canvas.cell_w() / 2.0 + p.canvas.cell_h() / 4.0) / 2.0;
        let (x, y) = (x as f64 + 0.5, y as f64 + 0.5);
        p.canvas.ring(x, y, 3.0 * dot, (255, 220, 120), 1.0);
        p.canvas.ring(x, y, 3.0 * dot + 1.0, (255, 220, 120), 1.0);
    }
    // The names are text in a terminal, over holes in the picture. A file
    // has no text, so the picture stays whole under them.
    for a in p.canvas.rgba.iter_mut().skip(3).step_by(4) {
        *a = 255;
    }
    eprintln!("{title} ({}x{} px)", p.canvas.w, p.canvas.h);
    match std::fs::write(out, p.canvas.png()) {
        Ok(()) => 0,
        Err(e) => {
            eprintln!("{out}: {e}");
            1
        }
    }
}

/// "59.91,10.75" as a latitude and a longitude.
fn parse_at(s: &str) -> Option<(f64, f64)> {
    let (a, o) = s.split_once(',')?;
    let (a, o) = (a.trim().parse::<f64>().ok()?, o.trim().parse::<f64>().ok()?);
    ((-90.0..=90.0).contains(&a) && (-180.0..=180.0).contains(&o)).then_some((a, o))
}

fn now() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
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
