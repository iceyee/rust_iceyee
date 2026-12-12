// **************************************************
// *  Author: Iceyee                                *
// *  Mail: iceyee.studio@qq.com                    *
// *  Git: https://github.com/iceyee                *
// **************************************************
//

//! Shadowsocks 客户端.

/* Use. */

use iceyee_kit::DropChild;

/* Enum. */

/* Trait. */

/* Struct. */

/* Function. */

/// 启动 sslocal, 本地监听 socks5.
///
/// - @param server_host 服务器地址
/// - @param server_port 服务器端口
/// - @param local_port 本地监听端口
/// - @param auth 密码
/// - @return 子进程的 RAII 守卫, drop 时自动 kill 并回收
pub fn start_sslocal_socks(
    server_host: &str,
    server_port: u16,
    local_port: u16,
    auth: &str,
) -> DropChild {
    return start_sslocal(server_host, server_port, local_port, auth, "socks");
}

/// 启动 sslocal, 本地监听 http 代理.
///
/// - @param server_host 服务器地址
/// - @param server_port 服务器端口
/// - @param local_port 本地监听端口
/// - @param auth 密码
/// - @return 子进程的 RAII 守卫, drop 时自动 kill 并回收
pub fn start_sslocal_http(
    server_host: &str,
    server_port: u16,
    local_port: u16,
    auth: &str,
) -> DropChild {
    return start_sslocal(server_host, server_port, local_port, auth, "http");
}

/// 启动 sslocal.
///
/// - @param protocol 本地监听协议: `socks` / `http` / `tunnel`
fn start_sslocal(
    server_host: &str,
    server_port: u16,
    local_port: u16,
    auth: &str,
    protocol: &str,
) -> DropChild {
    let child = std::process::Command::new("sslocal")
        .arg("-s")
        .arg(format!("{}:{}", server_host, server_port))
        .arg("-m")
        .arg("aes-256-gcm")
        .arg("-k")
        .arg(auth)
        .arg("-b")
        .arg(format!("localhost:{}", local_port))
        .arg("--protocol")
        .arg(protocol)
        .spawn()
        .expect("start sslocal");
    return DropChild::new(child);
}
