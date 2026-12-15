//! In-process implementations of domain contracts whose state need not survive a restart.

mod call_rooms;
mod presence;
mod sessions;

pub use call_rooms::MemoryCallRooms;
pub use presence::MemoryPresence;
pub use sessions::MemorySessions;
