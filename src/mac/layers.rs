//! Transparent windows and the Core Animation layers drawn in them.

use super::{rect, string, Id};
use objc2::{
    class, define_class, msg_send, rc::Retained, runtime::AnyObject, MainThreadMarker, MainThreadOnly,
};
use objc2_app_kit::*;
use objc2_core_graphics::CGPath;
use objc2_foundation::*;
use objc2_quartz_core::*;

define_class!(
    /// macOS pushes ordinary windows down below the menu bar; ours must stay exactly where it is put.
    #[unsafe(super(NSWindow))]
    #[thread_kind = MainThreadOnly]
    #[name = "CrewWindow"]
    struct CrewWindow;

    impl CrewWindow {
        #[unsafe(method(constrainFrameRect:toScreen:))]
        fn constrain(&self, frame: NSRect, _screen: Option<&NSScreen>) -> NSRect {
            frame
        }
    }
);

/// A see-through window without borders, and the layer to draw in.
pub fn window(mtm: MainThreadMarker, frame: NSRect, level: isize) -> (Retained<NSWindow>, Retained<CALayer>) {
    let win: Retained<CrewWindow> = unsafe {
        msg_send![
            CrewWindow::alloc(mtm),
            initWithContentRect: frame,
            styleMask: NSWindowStyleMask::Borderless,
            backing: NSBackingStoreType::Buffered,
            defer: false
        ]
    };
    let win = win.into_super();
    unsafe { win.setReleasedWhenClosed(false) };
    win.setOpaque(false);
    win.setBackgroundColor(Some(&NSColor::clearColor()));
    win.setHasShadow(false);
    win.setLevel(level);
    let view = NSView::initWithFrame(NSView::alloc(mtm), rect(0.0, 0.0, frame.size.width, frame.size.height));
    view.setWantsLayer(true);
    win.setContentView(Some(&view));
    let layer = view.layer().expect("layer-backed view");
    (win, layer)
}

pub fn color(hex: u32, alpha: f64) -> Retained<NSColor> {
    let part = |shift: u32| (hex >> shift & 255) as f64 / 255.0;
    NSColor::colorWithSRGBRed_green_blue_alpha(part(16), part(8), part(0), alpha)
}

/// Load a picture from the assets folder. Without its pictures the program is of no use, so it stops.
pub fn image(assets: &str, name: &str) -> Id {
    let file = format!("{assets}/{name}.png");
    let image: Option<Id> = unsafe {
        let new: *mut AnyObject = msg_send![class!(NSImage), alloc];
        Retained::from_raw(msg_send![new, initWithContentsOfFile: &*string(&file)])
    };
    image.unwrap_or_else(|| {
        eprintln!("crew: cannot read {file}");
        std::process::exit(1)
    })
}

/// Change layers at once, without Core Animation adding its own fades.
pub fn still(f: impl FnOnce()) {
    CATransaction::begin();
    CATransaction::setDisableActions(true);
    f();
    CATransaction::commit()
}

pub fn add_layer(parent: &CALayer, frame: NSRect) -> Retained<CALayer> {
    let layer = CALayer::new();
    layer.setFrame(frame);
    parent.addSublayer(&layer);
    layer
}

/// A layer that shows a picture.
pub fn add_picture(parent: &CALayer, picture: &AnyObject, frame: NSRect) -> Retained<CALayer> {
    let layer = add_layer(parent, frame);
    layer.setContentsScale(2.0);
    unsafe {
        let _: () = msg_send![&layer, setContentsGravity: &*string("resizeAspect")];
        let _: () = msg_send![&layer, setMinificationFilter: &*string("trilinear")];
    }
    set_picture(&layer, picture);
    layer
}

pub fn set_picture(layer: &CALayer, picture: &AnyObject) {
    unsafe {
        let _: () = msg_send![layer, setContents: picture];
    }
}

/// A layer that draws a line, once [`set_path`] gives it one.
pub fn add_line(parent: &CALayer, hex: u32, alpha: f64, width: f64) -> Retained<CAShapeLayer> {
    let line = CAShapeLayer::new();
    line.setFillColor(None);
    line.setStrokeColor(Some(&color(hex, alpha).CGColor()));
    line.setLineWidth(width);
    parent.addSublayer(&line);
    line
}

pub fn set_path(layer: &CAShapeLayer, path: &NSBezierPath) {
    unsafe {
        let path: *const CGPath = msg_send![path, CGPath];
        layer.setPath(path.as_ref())
    }
}

/// Four short strokes, one round each corner of `r`; `arm` is how far each reaches along the sides.
pub fn corner_strokes(r: NSRect, radius: f64, arm: f64) -> Retained<NSBezierPath> {
    let (x0, y0) = (r.origin.x, r.origin.y);
    let (x1, y1) = (x0 + r.size.width, y0 + r.size.height);
    let bend = radius * 0.448; // where a Bézier curve comes closest to a quarter circle
    let path = NSBezierPath::bezierPath();
    for (x, y, sx, sy) in [(x0, y0, 1.0, 1.0), (x1, y0, -1.0, 1.0), (x1, y1, -1.0, -1.0), (x0, y1, 1.0, -1.0)]
    {
        let at = |a: f64, b: f64| NSPoint::new(x + sx * a, y + sy * b);
        path.moveToPoint(at(0.0, radius + arm));
        path.lineToPoint(at(0.0, radius));
        path.curveToPoint_controlPoint1_controlPoint2(at(radius, 0.0), at(0.0, bend), at(bend, 0.0));
        path.lineToPoint(at(radius + arm, 0.0));
    }
    path
}
