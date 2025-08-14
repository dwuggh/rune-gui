use keyboard_types::KeyboardEvent;
use masonry::core::PointerEvent;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Ime {
    /// Notifies when the IME was enabled.
    ///
    /// After getting this event you could receive [`Preedit`][Self::Preedit] and
    /// [`Commit`][Self::Commit] events. You should also start performing IME related requests
    /// like [`RenderRootSignal::ImeMoved`](crate::app::RenderRootSignal::ImeMoved).
    Enabled,

    /// Notifies when a new composing text should be set at the cursor position.
    ///
    /// The value represents a pair of the preedit string and the cursor begin position and end
    /// position. When it's `None`, the cursor should be hidden. When `String` is an empty string
    /// this indicates that preedit was cleared.
    ///
    /// The cursor position is byte-wise indexed.
    Preedit(String, Option<(usize, usize)>),

    /// Notifies when text should be inserted into the editor widget.
    ///
    /// Right before this event winit will send empty [`Self::Preedit`] event.
    Commit(String),

    /// Notifies when the IME was disabled.
    ///
    /// After receiving this event you won't get any more [`Preedit`][Self::Preedit] or
    /// [`Commit`][Self::Commit] events until the next [`Enabled`][Self::Enabled] event.
    Disabled,
}

impl From<masonry::core::Ime> for Ime {
    fn from(value: masonry::core::Ime) -> Self {
        match value {
            masonry::core::Ime::Enabled => Self::Enabled,
            masonry::core::Ime::Preedit(a, b) => Self::Preedit(a, b),
            masonry::core::Ime::Commit(c) => Self::Commit(c),
            masonry::core::Ime::Disabled => Self::Disabled,
        }
    }
}

/// A text-related event.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum TextEvent {
    /// A keyboard event.
    Keyboard(KeyboardEvent),
    /// An IME event.
    Ime(Ime),
    /// The window took or lost focus.
    WindowFocusChange(bool),
    // TODO - Handle rich text copy-pasting
    /// The user pasted content in.
    ClipboardPaste(String),
}

impl From<masonry::core::TextEvent> for TextEvent {
    fn from(value: masonry::core::TextEvent) -> Self {
        match value {
            masonry::core::TextEvent::Keyboard(keyboard_event) => Self::Keyboard(keyboard_event),
            masonry::core::TextEvent::Ime(ime) => Self::Ime(ime.into()),
            masonry::core::TextEvent::WindowFocusChange(v) => Self::WindowFocusChange(v),
            masonry::core::TextEvent::ClipboardPaste(v) => Self::ClipboardPaste(v),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum InputEvent {
    TextEvent(TextEvent),
    PointerEvent,
}

pub trait EventHandler: Send + Sync {
    fn handle_event(&self, event: InputEvent) -> anyhow::Result<()>;
}

impl<T: Fn(InputEvent) -> anyhow::Result<()> + Send + Sync> EventHandler for T {
    fn handle_event(&self, event: InputEvent) -> anyhow::Result<()> {
        self(event)
    }
}
