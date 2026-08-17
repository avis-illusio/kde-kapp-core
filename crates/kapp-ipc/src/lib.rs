//! kapp-ipc — KDE KApp DBus IPC 层
//!
//! 职责（ARCHITECTURE §1/§2/§9）：
//! - DBus 服务注册/发现（`org.kde.kapp.*`）
//! - 公共接口实现（Ping / Version / OpenFile / Status / Notify）
//! - 调用者校验（GetConnectionUnixProcessID 等，防冒充）
//!
//! 当前为骨架：M1 实现时引入 zbus 并落地上述职责。

/// 公共 DBus 服务名注册表前缀（ARCHITECTURE §2）。
pub const KAPP_DBUS_PREFIX: &str = "org.kde.kapp";
