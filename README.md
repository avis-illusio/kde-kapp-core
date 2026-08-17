# core/ — 共享核心（Cargo workspace）

本目录是**所有应用共享的 Rust Cargo workspace**，由第一个实现会话（kde-app-manager）于 2025-08-17 创建。

## 结构

```
core/
├── Cargo.toml            # workspace 根（虚拟清单，仅共享 crate）
└── crates/
    ├── kapp-core/        # 应用基础框架：配置、Plasma 主题跟随、日志、i18n
    ├── kapp-ipc/         # DBus IPC 层：服务注册/发现、消息总线、调用者校验
    ├── kapp-pkg/         # 包与版本模型（供 Application Manager 统一管理）
    └── kapp-common/      # 跨应用共享数据模型
```

## 应用如何接入

各应用 crate 位于 `projects/<name>/`，通过 **git 依赖**链接共享 crate（GOVERNANCE §7）：

```toml
kapp-core = { git = "https://github.com/avis-illusio/kde-kapp-core.git", rev = "<commit>" }
```

- 本仓库公开，HTTPS URL 拉取无需任何凭据；改私有后需换 `ssh://` URL 或配置凭据。
- 共享 crate 的 API 属于公共契约（ARCHITECTURE §1），变更须声明影响面（HANDSHAKE §5）。

## 规则

- 禁止在应用内复制共享代码（GOVERNANCE §7）；
- 修改共享 crate 必须声明影响面（HANDSHAKE §5）；
- workspace 内 `version/edition` 等由 `[workspace.package]` 统一定义（core 内部继承）；
  应用 crate 与 core 平级，不能继承，版本需人工同步（GOVERNANCE §8 发布时检查）。
