// **************************************************
// *  Author: Iceyee                                *
// *  Mail: iceyee.studio@qq.com                    *
// *  Git: https://github.com/iceyee                *
// **************************************************
//

//! 通用工具.

/* Use. */

pub use iceyee_kit_derive::ConstNew;

use std::process::Child;

/// 获取可变静态变量的引用.
///
/// 调用者必须自行保证同一时刻不存在别名引用或数据竞争.
#[macro_export]
macro_rules! global {
    ($name:ident) => {{
        unsafe { (&raw mut $name).as_mut().expect("NEVER") }
    }};
}

/* Struct. */

/// 子进程的RAII包装, drop时自动kill并回收, 避免僵尸进程.
pub struct DropChild(Option<Child>);

impl DropChild {
    /// 包装一个子进程, 在守卫drop时自动kill并回收.
    pub fn new(child: Child) -> Self {
        return DropChild(Some(child));
    }

    /// 立即结束子进程并回收, 效果等同于提前 drop.
    pub fn kill(mut self) {
        self.terminate();
    }

    fn terminate(&mut self) {
        if let Some(mut child) = self.0.take() {
            child.kill().ok();
            child.wait().ok();
        }
    }
}

impl Drop for DropChild {
    fn drop(&mut self) {
        self.terminate();
    }
}

/* Function. */

/// 用户主目录.
pub fn home_dir() -> String {
    #[cfg(target_os = "linux")]
    {
        return std::env::var("HOME").expect("std::env::var('HOME')");
    }
    #[cfg(target_os = "windows")]
    {
        return std::env::var("USERPROFILE").expect("std::env::var('USERPROFILE')");
    }
    #[cfg(not(any(target_os = "linux", target_os = "windows")))]
    {
        compile_error!("iceyee_kit 只支持 linux 和 windows.");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    static mut TEST_GLOBAL: String = String::new();

    #[test]
    fn test_global() {
        let value: &'static mut String = crate::global!(TEST_GLOBAL);
        value.push_str("hello");
        assert_eq!(value.as_str(), "hello");
    }

    #[test]
    fn test_home_dir() {
        #[cfg(target_os = "linux")]
        let variable: &str = "HOME";
        #[cfg(target_os = "windows")]
        let variable: &str = "USERPROFILE";
        assert_eq!(home_dir(), std::env::var(variable).expect("NEVER"));
    }

    #[cfg(target_os = "linux")]
    fn spawn_child() -> Child {
        return std::process::Command::new("sleep")
            .arg("60")
            .spawn()
            .expect("Command::spawn");
    }

    #[cfg(target_os = "linux")]
    fn assert_reaped(pid: u32) {
        assert!(!std::path::Path::new(&format!("/proc/{pid}")).exists());
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn test_drop_child_kill() {
        let child: Child = spawn_child();
        let pid: u32 = child.id();
        DropChild::new(child).kill();
        assert_reaped(pid);
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn test_drop_child_drop() {
        let child: Child = spawn_child();
        let pid: u32 = child.id();
        drop(DropChild::new(child));
        assert_reaped(pid);
    }
}
