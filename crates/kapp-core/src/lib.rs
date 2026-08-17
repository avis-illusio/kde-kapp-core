//! kapp-core — KDE KApp 应用基础框架
//!
//! 职责（ARCHITECTURE §1）：
//! - 配置（XDG 兼容，可选 KConfig 风格）
//! - Plasma 配色主题跟随
//! - 日志
//! - i18n
//!
//! 当前为骨架：M1 实现时按上述职责填充模块。

/// 共享核心 crate 自身版本（用于 Version() 契约与调试输出）。
pub const CORE_VERSION: &str = env!("CARGO_PKG_VERSION");

/// 骨架占位：返回 crate 版本号。
pub fn version() -> &'static str {
    CORE_VERSION
}
