# Reposition Traffic Lights

This branch carries the macOS traffic-light repositioning fix on top of
upstream `dev`.

The intended behavior is:

- `traffic_light_position(x, y)` is treated as a true top-left inset
- the inset is reapplied when the hosting view attaches to a window or changes
  size
- the layout math matches the Tao implementation

Primary patch site:

- `src/wkwebview/class/wry_web_view_parent.rs`
