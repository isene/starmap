# starmap

<img src="img/starmap.svg" align="right" width="150">

![Rust](https://img.shields.io/badge/language-Rust-f74c00) ![License](https://img.shields.io/badge/license-Unlicense-green) [![Fe2O3](https://img.shields.io/badge/suite-Fe%E2%82%82O%E2%82%83-b7410e)](https://github.com/isene/fe2o3)

The naked-eye sky in a terminal: real pixels through glow where the
terminal shows images, braille elsewhere. Star colours are black-body
colours for each star's temperature. Part of the
[Fe₂O₃](https://github.com/isene/fe2o3) Rust terminal suite.

Three tables live in the library, so nothing is fetched and nothing is
cached:

- **9,096 stars** from the Yale Bright Star Catalogue, with Hipparcos
  distances for 7,369 of them, plus B−V colour, spectral type, HD / HIP
  numbers and IAU proper names.
- **150 constellation strokes** from d3-celestial.
- **219 deep-sky objects**: every Messier and every Caldwell object,
  with kind, magnitude, size and tilt.

![the star picker](img/screenshot-pick.png)

## Two skies

```rust
use starmap::{panel, Opts, Projection, View};

// What is over your head right now.
let sky = View::new(Projection::Horizon { lst_deg: 212.4, lat_deg: 59.9 });
print!("{}", panel(&sky, &Opts::default(), &[], 1, 1, 100, 30));

// The northern half of the celestial sphere, as a map.
let map = View::new(Projection::Hemisphere { north: true });
print!("{}", panel(&map, &Opts::default(), &[], 1, 1, 100, 30));
```

`Horizon` puts the zenith at the centre and the horizon at the rim, north
up and east to the left, which is what you get looking up rather than at
a map. `Hemisphere` puts the pole at the centre and the equator at the
rim, and reaches 30° past it so Orion stays whole on both halves.

Both are azimuthal equidistant, so zoom is a plain multiplication:

```rust
let mut v = View::new(Projection::Hemisphere { north: true });
v.zoom = 6.0;                       // six times in
v.pan = v.place(101.3, -16.7).unwrap();   // centred on Sirius
```

## Picking a star

```rust
if let Some(p) = starmap::pick(map, Opts::default(), "Pick a star") {
    println!("{} at {:?} pc", p.star.label(), p.star.dist_pc);
}
```

Arrows walk a crosshair, `+` / `-` zoom about it, `f` flips north and
south, `c` and `n` toggle the figures and the names, `0` resets, Enter
takes the star under the cross. The star nearest the crosshair is named
in the footer as you move, with its magnitude, spectral type and
distance in light years.

`cargo run --release --example sky` asks for a latitude and a longitude
and opens the picker on the sky over that place now. It is the sky on
the [try page](https://isene.github.io/fe2o3/try/app.html?a=sky).

```
sky [--at LAT,LON] [--find TEXT]
sky --png FILE [--at LAT,LON] [--find TEXT] [--size 120x50]
```

`--at 59.91,10.75` skips the question. `--find orion` opens the chart
centred on a star or a constellation, zoomed to it, over Oslo unless
`--at` says where. If it is below the horizon now, the chart shows the
sky at the hour it stands highest; if it never rises there, the map of
its half of the sky. If nothing matches, sky asks for the place as usual.

`--png FILE` writes that chart to a PNG file and exits, with no
terminal needed. The size is in character cells of 10 by 20 pixels, so
`--size 160x45` gives 1600 by 900. A star found is ringed, as the
picker rings the star under its crosshair; the names, which are text in
a terminal, are left out.

## Finding a star or a constellation

```rust
let f = starmap::find("orion").unwrap();   // or "Sirius", "Ori", "bootes"
let mut v = View::new(Projection::Hemisphere { north: f.dec >= 0.0 });
v.pan = v.place(f.ra, f.dec).unwrap();
```

`find` knows the 88 constellations by name and by their three letters,
and the 334 stars with a proper name. Case and accents do not matter.
An exact name wins, then a name that starts with the text, then one
that holds it; at each step the constellations come first, then the
stars, brightest first. It gives the middle of the thing, how far its
figure reaches in degrees (0 for a star), and the star's index in
`stars()`.

## What you get per star

```rust
pub struct Star {
    pub ra: f64, pub dec: f64,   // J2000 degrees
    pub mag: f64,                // apparent visual magnitude
    pub bv: Option<f64>,         // B−V colour index
    pub spectral: &'static str,  // "A1Vm"
    pub hd: u32, pub hip: u32,   // cross-ids, 0 if none
    pub dist_pc: Option<f64>,    // None where the parallax is not trustworthy
    pub name: &'static str,      // IAU proper name, or empty
}
```

`absmag()` gives absolute visual magnitude where the distance is known,
which is what an HR diagram needs. `label()` always returns something to
print: the proper name, else `HD 48915`, else `HIP 32349`.

Distance is `None` for 19% of the catalogue, either because the parallax
came out negative or because it is worse than 20% uncertain. Betelgeuse
is in that group: 7.63 ± 1.64 mas, which is exactly why its distance is
still argued about. The library says it does not know rather than
printing a number nobody should trust.

## Drawing your own things on it

`panel` takes a slice of `Body`, for anything that is not a catalogue
star:

```rust
let bodies = vec![starmap::Body {
    name: "jupiter".into(), ra: 128.4, dec: 19.2, rgb: (240, 205, 150), size: 1,
}];
```

That is how [astro](https://github.com/isene/astro) puts the sun, moon
and planets on the sky it draws for the selected hour.

## Deep-sky objects

`Opts { dso: true, .. }` draws the Messier and Caldwell objects under
the stars, each at its true size on the sky: a galaxy as a tilted
ellipse, an open cluster dashed, a globular crossed. One too small to
see gets a small ring. The brightest are labelled on the whole sky;
closer in, more are, and then with their common names.

`starmap::dsos()` gives the list, for a caller that wants to look one up.

## Star colours

A star is drawn in the colour of a black body at its temperature, which
on a small dot looks nearly white. `Opts { tint: 2.0, .. }` pushes each
colour twice as far from white, so the blue B stars and the red M stars
show. The default, 1.0, is the true colour.

## Marks

`panel_marked` and `panel_pixels_marked` take a slice of `Mark` and draw
each over the chart: a circle of `radius_deg` laid out on the sky, so it
bends with the chart as the stars do, or with radius 0 a crosshair.
astro draws eyepiece fields with them. `View::centre()` says which sky
position sits in the middle of the screen.

## Cost

A braille frame is arithmetic over the two tables and one canvas: about
2 ms for a full screen. A pixel frame of a full screen takes about
30 ms, most of it the soft edges of the stars.

Nothing at all runs between keypresses. The chart
scales how faint it goes to the room it has and the zoom it is at, so a
pane fifteen rows high shows the constellation stars and a full screen
shows the sky.

## Used by

- [astro](https://github.com/isene/astro) — the sky for the selected hour
- [stars](https://github.com/isene/stars) — pick a star off the sky and
  land on it in the Hertzsprung-Russell diagram

## Data

Yale Bright Star Catalogue (public domain), Hipparcos parallaxes (ESA
1997, via VizieR), IAU Catalog of Star Names, d3-celestial's
constellation lines (BSD 3-clause, © Olaf Frohn), and for the deep-sky
objects NASA HEASARC's Messier table and SIMBAD (CDS, Strasbourg). Full attribution in
[`data/README.md`](data/README.md).

## License

Public domain (Unlicense), except the constellation-line table, which
carries Olaf Frohn's BSD notice.

— [Geir Isene](https://isene.com)
