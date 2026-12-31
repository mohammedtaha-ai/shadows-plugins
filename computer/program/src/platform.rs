//! What Windows needs before the first call.

pub fn init() {
    wingmode_capture::ensure_dpi_awareness();
}

/// The accessibility tree, or none if UI Automation is unavailable.
pub fn tree() -> Box<dyn wingmode_core::UiTree> {
    match wingmode_a11y::UiaTree::new() {
        Ok(t) => Box::new(t),
        Err(e) => {
            tracing::warn!("no accessibility tree, using pixels only: {e}");
            Box::new(wingmode_core::NoTree)
        }
    }
}
