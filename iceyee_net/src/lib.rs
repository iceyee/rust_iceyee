// **************************************************
// *  Author: Iceyee                                *
// *  Mail: iceyee.studio@qq.com                    *
// *  Git: https://github.com/iceyee                *
// **************************************************
//

//! 网络相关.

pub mod http;
pub mod smtp;
pub mod ss;

/* Use. */

/* Enum. */

/* Trait. */

/* Struct. */

/* Function. */

/// 等待端口可用 (能建立 TCP 连接).
///
/// - @param port 端口
/// - @return
///   - true 端口可用
///   - false 等待超时 (最长 60 秒, 每 200 毫秒探测一次)
pub async fn wait_port(port: u16) -> bool {
    const STEP: u64 = 200;
    for _ in 0..(60_000 / STEP) {
        if tokio::net::TcpStream::connect(("127.0.0.1", port))
            .await
            .is_ok()
        {
            return true;
        }
        iceyee_time::sleep(STEP).await;
    }
    return false;
}
