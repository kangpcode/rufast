//! ID helpers (fastid) for Rufast.

pub fn new_uuid() -> String {
    uuid::Uuid::new_v4().to_string()
}

pub fn short_id() -> String {
    uuid::Uuid::new_v4().simple().to_string()[..12].to_string()
}
