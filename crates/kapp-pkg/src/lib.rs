//! kapp-pkg — KDE KApp 包与版本模型
//!
//! 职责（ARCHITECTURE §1）：
//! - 应用元数据（名称/版本/来源）
//! - 供 Application Manager（枢纽）统一管理 `kde-kapp-*` 应用
//!
//! 当前为骨架：M1 实现时填充包模型结构。

/// `kde-kapp-*` 应用命名前缀（GOVERNANCE §8）。
pub const KAPP_APP_PREFIX: &str = "kde-kapp-";
