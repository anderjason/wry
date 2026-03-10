# Listen Fork Notes

This fork mirrors the Tao macOS traffic-light layout semantics for the
`WindowContent` path and reapplies the inset when the parent view attaches to a
window or changes size.

Key behavior:

- `traffic_light_position(x, y)` is treated as a true top-left inset
- the inset is reapplied from `drawRect:`, `viewDidMoveToWindow`, and
  `setFrameSize:`
- the layout math intentionally matches the Tao fork

When rebasing, inspect:

- `src/wkwebview/class/wry_web_view_parent.rs`

Validation:

- rebuild the dependent Tauri test and `listen-app`
