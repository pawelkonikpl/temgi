//! In-process implementations of domain contracts whose state need not survive a restart.

mod call_rooms;

pub use call_rooms::MemoryCallRooms;
