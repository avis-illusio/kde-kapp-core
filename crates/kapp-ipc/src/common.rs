//! 公共 DBus 接口 `org.kde.kapp.Common`（ARCHITECTURE §2）
//!
//! 全部应用必须注册该接口：
//! - `Ping() -> "pong"`
//! - `Version() -> "x.y.z"`
//! - `OpenFile(path, hints) -> bool`
//! - `Status() -> "idle" | "busy" | "hidden" | ...`
//! - `Notify(text) -> void`
//!
//! 本结构体提供默认实现，应用通过 builder 注入版本与回调。

use std::collections::HashMap;
use std::sync::Arc;

use zbus::zvariant::OwnedValue;

/// 各应用公共接口的共享实现。用 `Common::new(version)` 构建，
/// 再以 `with_*` 注入应用特定行为，最后注册到 DBus object server。
pub struct Common {
    version: String,
    status: Arc<dyn Fn() -> String + Send + Sync>,
    open_file: Arc<dyn Fn(&str) -> bool + Send + Sync>,
    notify: Arc<dyn Fn(&str) + Send + Sync>,
}

impl Common {
    pub fn new(version: impl Into<String>) -> Self {
        Self {
            version: version.into(),
            status: Arc::new(|| "idle".to_string()),
            open_file: Arc::new(|_| false),
            notify: Arc::new(|_| {}),
        }
    }

    /// 注入 Status() 取值（如来自共享状态：idle/busy/hidden）
    pub fn with_status(mut self, f: impl Fn() -> String + Send + Sync + 'static) -> Self {
        self.status = Arc::new(f);
        self
    }

    /// 注入 OpenFile() 处理（规范化校验路径后决定是否接收）
    pub fn with_open_file(mut self, f: impl Fn(&str) -> bool + Send + Sync + 'static) -> Self {
        self.open_file = Arc::new(f);
        self
    }

    /// 注入 Notify() 处理（发桌面通知）
    pub fn with_notify(mut self, f: impl Fn(&str) + Send + Sync + 'static) -> Self {
        self.notify = Arc::new(f);
        self
    }

    pub fn version_str(&self) -> &str {
        &self.version
    }
}

#[zbus::interface(name = "org.kde.kapp.Common")]
impl Common {
    fn ping(&self) -> &str {
        "pong"
    }

    fn version(&self) -> &str {
        &self.version
    }

    /// 用本应用打开文件（hints 可带 app 指定；此处做路径规范化校验）
    fn open_file(&self, path: &str, _hints: HashMap<String, OwnedValue>) -> bool {
        // 安全边界（ARCHITECTURE §9）：拒绝空路径/相对路径穿越；只放行存在的普通文件
        let normalized = std::path::Path::new(path).canonicalize();
        let Ok(p) = normalized else {
            return false;
        };
        if !p.is_file() {
            return false;
        }
        (self.open_file)(p.to_str().unwrap_or(path))
    }

    fn status(&self) -> String {
        (self.status)()
    }

    fn notify(&self, text: &str) {
        (self.notify)(text);
    }
}
