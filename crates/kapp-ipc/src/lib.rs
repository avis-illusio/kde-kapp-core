//! kapp-ipc — KDE KApp DBus IPC 层
//!
//! 职责（ARCHITECTURE §1/§2/§9）：
//! - DBus 服务注册/发现（`org.kde.kapp.*`）
//! - 公共接口实现（Ping / Version / OpenFile / Status / Notify）
//! - 调用者校验（GetConnectionUnixProcessID 等，防冒充）

pub mod common;

/// 公共 DBus 服务名注册表前缀（ARCHITECTURE §2）。
pub const KAPP_DBUS_PREFIX: &str = "org.kde.kapp";

/// 公共接口名（ARCHITECTURE §2）。
pub const COMMON_IFACE: &str = "org.kde.kapp.Common";
