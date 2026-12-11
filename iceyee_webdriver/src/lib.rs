// **************************************************
// *  Author: Iceyee                                *
// *  Mail: iceyee.studio@qq.com                    *
// *  Git: https://github.com/iceyee                *
// **************************************************
//

/* Use. */

use iceyee_random::Random;
use std::process::Child;
use thirtyfour::common::capabilities::desiredcapabilities::DesiredCapabilities;
use thirtyfour::common::capabilities::desiredcapabilities::Proxy as WebProxy;
use thirtyfour::prelude::*;
use tokio::io::AsyncWriteExt;

static mut VERBOSE: bool = true;

/* Enum. */

/* Trait. */

/* Struct. */

/// 子进程的RAII包装, drop时自动kill并回收, 避免僵尸进程.
pub struct DropChild(Option<Child>);

impl DropChild {
    fn new(child: Child) -> Self {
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

/// verbose.
pub fn set_verbose(v: bool) {
    unsafe { VERBOSE = v };
    return;
}

fn verbose() -> bool {
    return unsafe { VERBOSE };
}

/// 随机挑一个当前空闲的端口, 最多尝试 10 次.
fn pick_free_port() -> u16 {
    for _ in 0..10 {
        let port: u16 = (Random::next() % 0x7FFF) as u16 + 0xFFF;
        if std::net::TcpListener::bind(("127.0.0.1", port)).is_ok() {
            return port;
        }
    }
    panic!("pick_free_port: 连续 10 次随机端口都被占用");
}

/// 启动 webdriver 子进程.
///
/// - @param port
///   - None: 随机挑选端口
///   - Some: 使用指定端口
/// - @return $0 子进程的 RAII 守卫, drop 时自动 kill 并回收
/// - @return $1 实际监听的端口
pub fn start_webdriver(port: Option<u16>) -> (DropChild, u16) {
    let port: u16 = match port {
        Some(p) => p,
        None => pick_free_port(),
    };
    let child = std::process::Command::new("webdriver")
        .arg("--log-level=WARNING")
        .arg(format!("--port={}", port))
        .spawn()
        .expect("start webdriver");
    return (DropChild::new(child), port);
}

/// 打开浏览器.
///
/// - Linux 下使用 Chrome, Windows 下使用 Edge (编译期选择).
/// - @param port webdriver 监听端口 (先用 `start_webdriver` 启动, 或连接已有服务)
/// - @param headless 是否使用无头模式
/// - @param http_proxy 形如 `http://127.0.0.1:1081`
/// - @param socks5_proxy 形如 `socks5://127.0.0.1:1082`
/// - @return WebDriver 实例
pub async fn open_browser(
    port: u16,
    headless: bool,
    http_proxy: Option<&str>,
    socks5_proxy: Option<&str>,
) -> WebDriverResult<WebDriver> {
    let http_proxy = http_proxy.map(|x| x.to_string());
    let socks5_proxy = socks5_proxy.map(|x| x.to_string());
    #[cfg(unix)]
    let mut options = DesiredCapabilities::chrome();
    #[cfg(windows)]
    let mut options = DesiredCapabilities::edge();
    options.set_ignore_certificate_errors()?;
    options.set_no_sandbox()?;
    options.add_arg(&format!(
        "--user-agent=\
        Mozilla/5.0 (X11; Ubuntu; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) \
        Chrome/158.0.0.0 Safari/537.36 iceyee/{}",
        Random::next() % 0xFFFFFFFF
    ))?;
    if headless {
        options.set_headless()?;
    }
    if http_proxy.is_none() && socks5_proxy.is_none() {
        options.set_proxy(WebProxy::Direct)?;
    } else {
        let proxy: WebProxy = WebProxy::Manual {
            ftp_proxy: None,
            http_proxy: http_proxy.clone(),
            ssl_proxy: http_proxy.clone(),
            socks_proxy: socks5_proxy.clone(),
            socks_version: Some(5),
            socks_username: None,
            socks_password: None,
            no_proxy: None,
        };
        options.set_proxy(proxy)?;
    }
    if verbose() {
        iceyee_logger::info!("打开浏览器");
        iceyee_logger::info_object!(&options);
    }
    let caps: Capabilities = options.into();
    let url: String = format!("http://localhost:{port}");
    // webdriver 可能刚启动尚未监听, 重试至多约 10 秒
    let mut last: Option<WebDriverError> = None;
    for x in 0..20 {
        if x != 0 {
            iceyee_time::sleep(500).await;
        }
        match WebDriver::new(&url, caps.clone()).await {
            Ok(driver) => {
                if !headless {
                    let (sw, sh): (i64, i64) = driver
                        .execute("return [screen.width, screen.height];", Vec::new())
                        .await?
                        .json()
                        .as_array()
                        .map(|x| (x[0].as_i64().unwrap_or(1920), x[1].as_i64().unwrap_or(1080)))
                        .unwrap_or((1920, 1080));
                    driver
                        .set_window_rect(0, 0, sw as u32 - 100, sh as u32 - 200)
                        .await?;
                }
                return Ok(driver);
            }
            Err(e) => {
                if verbose() {
                    iceyee_logger::info!("等待 webdriver 就绪", e.to_string());
                }
                last = Some(e);
            }
        }
    }
    return Err(last.expect("NEVER"));
}

/// 等待URL变化.
///
/// - @param url 用于与当前页面url比较.
/// - @param equal
///   - true 当`current_url==url`时返回
///   - false 当`current_url!=url`时返回
/// - @param t 等待超时，单位:秒.
pub async fn wait_url(driver: &WebDriver, url: &str, equal: bool, t: usize) -> WebDriverResult<()> {
    if verbose() {
        iceyee_logger::info!("wait_url", url, t);
    }
    let mut stdout = tokio::io::stdout();
    for x in 0..(t * 2) {
        if x != 0 {
            iceyee_time::sleep(500).await;
        }
        if verbose() {
            stdout
                .write_all(format!("\r{x}    ").as_bytes())
                .await
                .expect("Stdout::write_all");
            stdout.flush().await.expect("Stdout::flush");
        }
        let current = driver.current_url().await?;
        if (current.as_str() == url && equal) || (current.as_str() != url && !equal) {
            if verbose() {
                stdout
                    .write_all(b"\r    ")
                    .await
                    .expect("Stdout::write_all");
                stdout.flush().await.expect("Stdout::flush");
            }
            return Ok(());
        }
    }
    return Err(WebDriverError::Timeout("".to_string()));
}

/// 等待页面加载完毕.
///
/// - @param t 等待超时，单位:秒.
pub async fn wait_ready(driver: &WebDriver, t: usize) -> WebDriverResult<()> {
    if verbose() {
        iceyee_logger::info!("wait_ready", t);
    }
    let mut stdout = tokio::io::stdout();
    for x in 0..(t * 2) {
        if x != 0 {
            iceyee_time::sleep(500).await;
        }
        let state = driver
            .execute("return document.readyState;", Vec::new())
            .await?;
        if state.json().as_str() == Some("complete") {
            if verbose() {
                stdout
                    .write_all(b"\r    ")
                    .await
                    .expect("Stdout::write_all");
                stdout.flush().await.expect("Stdout::flush");
            }
            return Ok(());
        }
        if verbose() {
            stdout
                .write_all(format!("\r{x}    ").as_bytes())
                .await
                .expect("Stdout::write_all");
            stdout.flush().await.expect("Stdout::flush");
        }
    }
    return Err(WebDriverError::Timeout(
        "等待 document.readyState=complete 超时".to_string(),
    ));
}

/// 等待元素出现.
///
/// - @param css css选择器.
/// - @param number 数量不低于number时返回.
/// - @param t 等待超时，单位:秒.
pub async fn wait_element(
    driver: &WebDriver,
    css: &str,
    number: usize,
    t: usize,
) -> WebDriverResult<()> {
    if verbose() {
        iceyee_logger::info!("wait_element", css, number, t);
    }
    let mut stdout = tokio::io::stdout();
    for x in 0..(t * 2) {
        if x != 0 {
            iceyee_time::sleep(500).await;
        }
        if verbose() {
            stdout
                .write_all(format!("\r{x}    ").as_bytes())
                .await
                .expect("Stdout::write_all");
            stdout.flush().await.expect("Stdout::flush");
        }
        if number <= driver.find_all(By::Css(css)).await?.len() {
            if verbose() {
                stdout
                    .write_all(b"\r    ")
                    .await
                    .expect("Stdout::write_all");
                stdout.flush().await.expect("Stdout::flush");
            }
            return Ok(());
        }
    }
    return Err(WebDriverError::Timeout("".to_string()));
}

/// 判断css选择器匹配的元素是否存在.
pub async fn has_element(driver: &WebDriver, css: &str) -> WebDriverResult<bool> {
    return Ok(!driver.find_all(By::Css(css)).await?.is_empty());
}

/// 点击元素.
///
/// - @param css css选择器.
pub async fn click_element(driver: &WebDriver, css: &str) -> WebDriverResult<()> {
    if verbose() {
        iceyee_logger::info!("click_element", css);
    }
    let js = format!("document.querySelector('{}').click();", css);
    driver.execute(js, vec![]).await?;
    return Ok(());
}

/// 使用css选择器取得单个元素.
pub async fn get_element(
    driver: &WebDriver,
    css: &str,
    index: usize,
) -> WebDriverResult<WebElement> {
    let elements = driver.find_all(By::Css(css)).await?;
    let len = elements.len();
    return elements.get(index).cloned().ok_or_else(|| {
        thirtyfour::error::no_such_element(format!("索引越界: index={}, 元素数={}", index, len))
    });
}

/// 添加单个cookie.
pub async fn add_cookie(
    driver: &WebDriver,
    key: &str,
    value: &str,
    domain: &str,
) -> WebDriverResult<()> {
    if verbose() {
        iceyee_logger::info!("add_cookie", key, value, domain);
    }
    let mut cookie = Cookie::new(key.to_string(), value.to_string());
    cookie.set_domain(domain.to_string());
    cookie.set_path("/");
    cookie.set_same_site(SameSite::None);
    return driver.add_cookie(cookie).await;
}

/// 先清空所有旧cookie，然后添加新的cookie.
///
/// - @param cookie 格式同http请求头的cookie.
/// - @param domain
pub async fn set_cookie(driver: &WebDriver, cookie: &str, domain: &str) -> WebDriverResult<()> {
    if verbose() {
        iceyee_logger::info!("set_cookie", cookie, domain);
    }
    driver.delete_all_cookies().await?;
    for x in cookie.split(";") {
        let mut y = x.splitn(2, "=");
        if let Some(key) = y.next() {
            let key = key.trim().to_string();
            if let Some(value) = y.next() {
                let value = value.trim().to_string();
                let mut cookie = Cookie::new(key, value);
                cookie.set_domain(domain.to_string());
                cookie.set_path("/");
                cookie.set_same_site(SameSite::None);
                driver.add_cookie(cookie).await?;
            }
        }
    }
    return Ok(());
}

/// @return $0用于http请求头cookie, $1用浏览器控制台直接写入cookie.
pub async fn get_cookie(driver: &WebDriver) -> WebDriverResult<(String, String)> {
    use std::fmt::Write as _;
    let mut output_1: String = String::new();
    let mut output_2: String = String::new();
    for cookie in driver.get_all_cookies().await? {
        write!(output_1, "{}={}; ", cookie.name, cookie.value).ok();
        let name = cookie.name.replace('\\', "\\\\").replace('\'', "\\'");
        let value = cookie.value.replace('\\', "\\\\").replace('\'', "\\'");
        write!(
            output_2,
            "\r\ndocument.cookie='{}={}; path=/;' ",
            name, value
        )
        .ok();
    }
    return Ok((output_1, output_2));
}
