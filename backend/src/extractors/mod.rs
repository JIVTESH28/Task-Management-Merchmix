//! Request extractors that fail with the API's error shape.

mod caller;
mod client_ip;
mod input;
mod refresh_cookie;

pub use caller::AdminUser;
pub use client_ip::ClientIp;
pub use input::{ApiJson, ApiPath, ApiQuery};
pub use refresh_cookie::{REFRESH_COOKIE, RefreshCookie};
