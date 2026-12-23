//! The widget's two building blocks. Both touch the screen only when what they show really changes.

use crate::mac::{layers::*, rect, string};
use crate::theme::*;
use objc2::{msg_send, rc::Retained};
use objc2_foundation::NSRect;
use objc2_quartz_core::*;
use std::cell::{Cell, RefCell};

/// How a [`Label`] looks.
#[derive(Clone, Copy)]
pub struct Style {
    pub size: f64,
    pub color: u32,
    pub bold: bool,
    pub right: bool,
}

/// One line of text.
pub struct Label {
    layer: Retained<CATextLayer>,
    last: RefCell<String>,
}

impl Label {
    pub fn new(parent: &CALayer, frame: NSRect, style: Style) -> Label {
        let layer = CATextLayer::new();
        layer.setFrame(frame);
        layer.setContentsScale(2.0);
        layer.setFontSize(style.size);
        layer.setForegroundColor(Some(&color(style.color, 1.0).CGColor()));
        let font = if style.bold { "AmericanTypewriter-Bold" } else { "AmericanTypewriter" };
        unsafe {
            let _: () = msg_send![&layer, setFont: &*string(font)];
            let _: () =
                msg_send![&layer, setAlignmentMode: &*string(if style.right { "right" } else { "left" })];
            let _: () = msg_send![&layer, setTruncationMode: &*string("end")];
        }
        parent.addSublayer(&layer);
        Label { layer, last: RefCell::new(String::new()) }
    }

    pub fn set(&self, text: impl Into<String>) {
        let text = text.into();
        if *self.last.borrow() != text {
            unsafe {
                let _: () = msg_send![&self.layer, setString: &*string(&text)];
            }
            self.last.replace(text);
        }
    }
}

/// A thin bar that fills from the left.
pub struct Bar {
    fill: Retained<CALayer>,
    frame: NSRect,
    last: Cell<f64>,
}

impl Bar {
    pub fn new(parent: &CALayer, frame: NSRect) -> Bar {
        let part = |hex: u32| {
            let layer = add_layer(parent, frame);
            layer.setCornerRadius(frame.size.height / 2.0);
            layer.setBackgroundColor(Some(&color(hex, 1.0).CGColor()));
            layer
        };
        part(BAR_EMPTY);
        Bar { fill: part(BAR), frame, last: Cell::new(-1.0) }
    }

    /// `share` from 0 to 1; above nine tenths the bar turns amber.
    pub fn set(&self, share: f64) {
        let share = (share.clamp(0.0, 1.0) * 100.0).round() / 100.0;
        if self.last.replace(share) == share {
            return;
        }
        let NSRect { origin, size } = self.frame;
        self.fill.setFrame(rect(origin.x, origin.y, (size.width * share).max(size.height), size.height));
        let hex = if share > 0.9 { WARNING } else { BAR };
        self.fill.setBackgroundColor(Some(&color(hex, 1.0).CGColor()))
    }
}
