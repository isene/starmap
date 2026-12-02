# Changelog

## 0.1.14 (2026-12-02)

- `starmap::find` finds a constellation by name or by its three
  letters, or a star by its proper name, and gives where it is and how
  far its figure reaches.
- The sky example takes `--at LAT,LON` to skip the question, and
  `--find TEXT` to open on a star or a constellation, over Oslo unless
  `--at` says where. Below the horizon now, it shows the sky at the
  hour the thing stands highest; if it never rises there, the map of its
  half of the sky.
- `sky --png FILE [--at LAT,LON] [--find TEXT] [--size 120x50]` writes
  that chart to a PNG file and exits, with no terminal needed.
