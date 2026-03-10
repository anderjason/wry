// Copyright 2020-2024 Tauri Programme within The Commons Conservancy
// SPDX-License-Identifier: Apache-2.0
// SPDX-License-Identifier: MIT

#[cfg(target_os = "macos")]
use std::{fs::OpenOptions, io::Write};

#[cfg(target_os = "macos")]
use objc2::DefinedClass;
use objc2::{define_class, msg_send, rc::Retained, MainThreadOnly};
#[cfg(target_os = "macos")]
use objc2_app_kit::{NSApplication, NSEvent, NSView, NSWindow, NSWindowButton};
use objc2_foundation::MainThreadMarker;
#[cfg(target_os = "macos")]
use objc2_foundation::{NSRect, NSSize};
#[cfg(target_os = "ios")]
use objc2_ui_kit::UIView as NSView;

pub struct WryWebViewParentIvars {
  #[cfg(target_os = "macos")]
  traffic_light_inset: std::cell::Cell<Option<(f64, f64)>>,
}

#[cfg(target_os = "macos")]
const TRAFFIC_LIGHT_LOG_PATH: &str = "/tmp/listen-traffic-lights.log";

define_class!(
  #[unsafe(super(NSView))]
  #[name = "WryWebViewParent"]
  #[ivars = WryWebViewParentIvars]
  pub struct WryWebViewParent;

  /// Overridden NSView methods.
  impl WryWebViewParent {
    #[cfg(target_os = "macos")]
    #[unsafe(method(keyDown:))]
    fn key_down(&self, event: &NSEvent) {
      let mtm = MainThreadMarker::new().unwrap();
      let app = NSApplication::sharedApplication(mtm);
      unsafe {
        if let Some(menu) = app.mainMenu() {
          menu.performKeyEquivalent(event);
        }
      }
    }

    #[cfg(target_os = "macos")]
    #[unsafe(method(drawRect:))]
    fn draw(&self, _dirty_rect: NSRect) {
      self.update_traffic_light_inset("drawRect");
    }

    #[cfg(target_os = "macos")]
    #[unsafe(method(viewDidMoveToWindow))]
    fn view_did_move_to_window(&self) {
      debug_log_message("WryWebViewParent viewDidMoveToWindow");
      unsafe {
        let () = msg_send![super(self), viewDidMoveToWindow];
      }
      if let Some(window) = self.window() {
        unsafe {
          debug_log_traffic_lights(&window, "after viewDidMoveToWindow");
        }
      } else {
        debug_log_message("WryWebViewParent viewDidMoveToWindow window=none");
      }
    }

    #[cfg(target_os = "macos")]
    #[unsafe(method(setFrameSize:))]
    fn set_frame_size(&self, new_size: NSSize) {
      debug_log_message(&format!(
        "WryWebViewParent setFrameSize width={:.1} height={:.1}",
        new_size.width, new_size.height
      ));
      unsafe {
        let () = msg_send![super(self), setFrameSize: new_size];
      }
      self.update_traffic_light_inset("setFrameSize");
    }
  }
);

impl WryWebViewParent {
  #[allow(dead_code)]
  pub fn new(mtm: MainThreadMarker) -> Retained<Self> {
    let delegate = WryWebViewParent::alloc(mtm).set_ivars(WryWebViewParentIvars {
      #[cfg(target_os = "macos")]
      traffic_light_inset: Default::default(),
    });
    unsafe { msg_send![super(delegate), init] }
  }

  #[cfg(target_os = "macos")]
  pub fn set_traffic_light_inset(&self, ns_window: &NSWindow, position: dpi::Position) {
    let scale_factor = NSWindow::backingScaleFactor(ns_window);
    let position = position.to_logical(scale_factor);
    debug_log_message(&format!(
      "WryWebViewParent set_traffic_light_inset scale_factor={scale_factor:.3} logical_x={:.1} logical_y={:.1}",
      position.x, position.y
    ));
    unsafe {
      debug_log_traffic_lights(ns_window, "before set_traffic_light_inset");
    }
    self
      .ivars()
      .traffic_light_inset
      .replace(Some((position.x, position.y)));

    unsafe {
      inset_traffic_lights(ns_window, position.x, position.y);
      debug_log_traffic_lights(ns_window, "after set_traffic_light_inset");
    }
  }

  #[cfg(target_os = "macos")]
  fn update_traffic_light_inset(&self, reason: &str) {
    let Some((x, y)) = self.ivars().traffic_light_inset.get() else {
      debug_log_message(&format!(
        "WryWebViewParent update_traffic_light_inset skipped reason={reason} inset=none"
      ));
      return;
    };

    let Some(window) = self.window() else {
      debug_log_message(&format!(
        "WryWebViewParent update_traffic_light_inset skipped reason={reason} window=none inset=({x:.1},{y:.1})"
      ));
      return;
    };

    unsafe {
      debug_log_message(&format!(
        "WryWebViewParent update_traffic_light_inset reason={reason} inset=({x:.1},{y:.1})"
      ));
      debug_log_traffic_lights(&window, &format!("before update_traffic_light_inset {reason}"));
      inset_traffic_lights(&window, x, y);
      debug_log_traffic_lights(&window, &format!("after update_traffic_light_inset {reason}"));
    }
  }
}

#[cfg(target_os = "macos")]
pub unsafe fn inset_traffic_lights(window: &NSWindow, x: f64, y: f64) {
  debug_log_message(&format!("inset_traffic_lights start x={x:.1} y={y:.1}"));
  let Some(close) = window.standardWindowButton(NSWindowButton::CloseButton) else {
    debug_log_message("inset_traffic_lights aborted close_button=none");
    #[cfg(feature = "tracing")]
    tracing::warn!("skipping inset_traffic_lights, close button not found");
    return;
  };
  let Some(miniaturize) = window.standardWindowButton(NSWindowButton::MiniaturizeButton) else {
    debug_log_message("inset_traffic_lights aborted miniaturize_button=none");
    #[cfg(feature = "tracing")]
    tracing::warn!("skipping inset_traffic_lights, miniaturize button not found");
    return;
  };
  let zoom = window.standardWindowButton(NSWindowButton::ZoomButton);

  let title_bar_container_view = close.superview().unwrap().superview().unwrap();

  let close_rect = NSView::frame(&close);
  let title_bar_frame_height = close_rect.size.height + y;
  let mut title_bar_rect = NSView::frame(&title_bar_container_view);
  title_bar_rect.size.height = title_bar_frame_height;
  title_bar_rect.origin.y = window.frame().size.height - title_bar_frame_height;
  title_bar_container_view.setFrame(title_bar_rect);

  let space_between = NSView::frame(&miniaturize).origin.x - close_rect.origin.x;

  let mut window_buttons = vec![close, miniaturize];
  if let Some(zoom) = zoom {
    window_buttons.push(zoom);
  }

  for (i, button) in window_buttons.into_iter().enumerate() {
    let mut rect = NSView::frame(&button);
    rect.origin.x = x + (i as f64 * space_between);
    button.setFrameOrigin(rect.origin);
  }

  debug_log_traffic_lights(window, "after inset_traffic_lights");
}

#[cfg(target_os = "macos")]
pub(crate) unsafe fn debug_log_traffic_lights(window: &NSWindow, reason: &str) {
  if !cfg!(debug_assertions) {
    return;
  }

  let close = window.standardWindowButton(NSWindowButton::CloseButton);
  let mini = window.standardWindowButton(NSWindowButton::MiniaturizeButton);
  let zoom = window.standardWindowButton(NSWindowButton::ZoomButton);

  let window_frame = window.frame();
  let close_frame = close.as_ref().map(|button| NSView::frame(button));
  let mini_frame = mini.as_ref().map(|button| NSView::frame(button));
  let zoom_frame = zoom.as_ref().map(|button| NSView::frame(button));
  let titlebar_frame = close
    .as_ref()
    .and_then(|button| button.superview())
    .and_then(|view| view.superview())
    .map(|view| NSView::frame(&view));

  append_traffic_light_log_line(&format!(
    "[wry traffic-lights] {reason} window=({:.1},{:.1},{:.1},{:.1}) close={:?} mini={:?} zoom={:?} titlebar={:?}",
    window_frame.origin.x,
    window_frame.origin.y,
    window_frame.size.width,
    window_frame.size.height,
    close_frame,
    mini_frame,
    zoom_frame,
    titlebar_frame
  ));
}

#[cfg(target_os = "macos")]
pub(crate) fn debug_log_message(message: &str) {
  if cfg!(debug_assertions) {
    append_traffic_light_log_line(&format!("[wry traffic-lights] {message}"));
  }
}

#[cfg(target_os = "macos")]
fn append_traffic_light_log_line(line: &str) {
  if !cfg!(debug_assertions) {
    return;
  }

  if let Ok(mut file) = OpenOptions::new()
    .create(true)
    .append(true)
    .open(TRAFFIC_LIGHT_LOG_PATH)
  {
    let _ = writeln!(file, "{line}");
  }
}
