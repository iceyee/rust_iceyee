// **************************************************
// *  Author: Iceyee                                *
// *  Mail: iceyee.studio@qq.com                    *
// *  Git: https://github.com/iceyee                *
// **************************************************
//

/* Use. */

use futures_util::StreamExt;
use iceyee_kit::DropChild;
use iceyee_random::Random;
use serde_json::json;
use std::sync::Once;
use thirtyfour::cdp::domains::fetch;
use thirtyfour::cdp::domains::network::ErrorReason;
use thirtyfour::cdp::domains::network::ResourceType;
use thirtyfour::cdp::events::RequestPaused;
use thirtyfour::common::capabilities::desiredcapabilities::DesiredCapabilities;
use thirtyfour::common::capabilities::desiredcapabilities::Proxy as WebProxy;
use thirtyfour::prelude::*;
use tokio::io::AsyncWriteExt;

static mut DISABLE_IMAGES: bool = false;
static mut VERBOSE: bool = true;

/* Enum. */

/* Trait. */

/* Struct. */

pub struct Rect {
    pub screen_width: i64,
    pub screen_height: i64,
    pub outer_width: i64,
    pub outer_height: i64,
    pub inner_width: i64,
    pub inner_height: i64,
    pub avail_left: i64,
    pub avail_top: i64,
    pub avail_width: i64,
    pub avail_height: i64,
}

/* Function. */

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

/// 清除value.
pub async fn clear_value(driver: &WebDriver, css: &str, index: usize) -> WebDriverResult<()> {
    if verbose() {
        iceyee_logger::info!("click_element", css);
    }
    let js = "document.querySelectorAll(arguments[0])[arguments[1]].value = '';";
    driver.execute(js, vec![json!(css), json!(index)]).await?;
    return Ok(());
}

/// 点击元素.
pub async fn click(driver: &WebDriver, css: &str, index: usize) -> WebDriverResult<()> {
    if verbose() {
        iceyee_logger::info!("click_element", css);
    }
    let js = "document.querySelectorAll(arguments[0])[arguments[1]].click();";
    driver.execute(js, vec![json!(css), json!(index)]).await?;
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

/// 使用css选择器取得单个元素.
pub async fn get_element(
    driver: &WebDriver,
    css: &str,
    index: usize,
) -> WebDriverResult<WebElement> {
    let elements = driver.find_all(By::Css(css)).await?;
    let len = elements.len();
    return elements.get(index).cloned().ok_or_else(|| {
        thirtyfour::error::no_such_element(format!(
            "索引越界: index={}, 元素数={}, css='{}'",
            index, len, css
        ))
    });
}

/// 判断css选择器匹配的元素是否存在.
pub async fn has_element(driver: &WebDriver, css: &str) -> WebDriverResult<bool> {
    return Ok(!driver.find_all(By::Css(css)).await?.is_empty());
}

/// 拦截图片请求, 只放行URL包含白名单内容的图片.
///
/// 白名单为空时拦截全部图片, 每个driver只应调用一次.
pub async fn intercept_images(driver: &WebDriver, white_list: &[&str]) -> WebDriverResult<()> {
    let session = driver.cdp().connect().await?;
    let mut requests = session.subscribe::<RequestPaused>().await?;
    session
        .send(fetch::Enable {
            patterns: Some(vec![fetch::RequestPattern {
                url_pattern: Some("*".to_string()),
                resource_type: Some(ResourceType::Image),
                request_stage: Some(fetch::RequestStage::Request),
            }]),
            handle_auth_requests: Some(false),
        })
        .await?;
    let white_list: Vec<String> = white_list.iter().map(|x| x.to_string()).collect();
    tokio::spawn(async move {
        println!("测试点 985");
        while let Some(event) = requests.next().await {
            let url = event.request["url"].as_str().unwrap_or("").to_string();
            let allowed = white_list.iter().any(|x| url.contains(x));
            let result = if allowed {
                session
                    .send(fetch::ContinueRequest {
                        request_id: event.request_id,
                        url: None,
                        method: None,
                        post_data: None,
                        headers: None,
                    })
                    .await
            } else {
                session
                    .send(fetch::FailRequest {
                        request_id: event.request_id,
                        error_reason: ErrorReason::BlockedByClient,
                    })
                    .await
            };
            if let Err(error) = result {
                iceyee_logger::error!(error);
                break;
            }
        }
    });
    return Ok(());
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
    const STEP: u64 = 500;
    const TIMEOUT: u64 = 10_000;
    let http_proxy = http_proxy.map(|x| x.to_string());
    let socks5_proxy = socks5_proxy.map(|x| x.to_string());
    #[cfg(unix)]
    let mut options = DesiredCapabilities::chrome();
    #[cfg(windows)]
    let mut options = DesiredCapabilities::edge();
    /* 不显示“自动测试软件正在控制浏览器”的提示条 */
    options.add_experimental_option("excludeSwitches", vec!["enable-automation"])?;
    options.set_ignore_certificate_errors()?;
    options.set_no_sandbox()?;
    if unsafe { DISABLE_IMAGES } {
        options.add_arg("--blink-settings=imagesEnabled=false")?;
    }
    if headless {
        options.set_headless()?;
        options.add_arg(&format!(
            "--user-agent=\
            Mozilla/5.0 (X11; Ubuntu; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) \
            Chrome/158.0.0.0 Safari/537.36 headless iceyee/{}",
            Random::next_less_than(0xFFFFFFFF)
        ))?;
    } else {
        options.add_arg(&format!(
            "--user-agent=\
            Mozilla/5.0 (X11; Ubuntu; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) \
            Chrome/158.0.0.0 Safari/537.36 iceyee/{}",
            Random::next_less_than(0xFFFFFFFF)
        ))?;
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
    /* webdriver 可能刚启动尚未监听, 重试至多约 10 秒 */
    let mut last: Option<WebDriverError> = None;
    for x in 0..(TIMEOUT / STEP) {
        if x != 0 {
            iceyee_time::sleep(STEP).await;
        }
        match WebDriver::new(&url, caps.clone()).await {
            Ok(driver) => {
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

/// 随机挑一个当前空闲的端口, 最多尝试 10 次.
fn pick_free_port() -> u16 {
    for _ in 0..10 {
        let port: u16 = Random::next_range(0xFFF..0xFFFF) as u16;
        if std::net::TcpListener::bind(("127.0.0.1", port)).is_ok() {
            return port;
        }
    }
    panic!("pick_free_port: 连续 10 次随机端口都被占用");
}

/// 获取屏幕和窗口尺寸.
///
/// 返回值依次为screen.width、screen.height、window.outerWidth、window.outerHeight、
/// window.innerWidth、window.innerHeight.
pub async fn screen(driver: &WebDriver) -> WebDriverResult<Rect> {
    let js = "return [\
        screen.width, \
        screen.height, \
        window.outerWidth, \
        window.outerHeight, \
        window.innerWidth, \
        window.innerHeight, \
        screen.availLeft, \
        screen.availTop, \
        screen.availWidth, \
        screen.availHeight \
        ];";
    let result = driver.execute(js, Vec::new()).await?;
    let values = result.json();
    let read = |index: usize, name: &str| -> WebDriverResult<i64> {
        values
            .get(index)
            .and_then(|value| value.as_i64())
            .ok_or_else(|| WebDriverError::FatalError(format!("无法读取{name}")))
    };
    let rect = Rect {
        screen_width: read(0, "screen.width")?,
        screen_height: read(1, "screen.height")?,
        outer_width: read(2, "window.outerWidth")?,
        outer_height: read(3, "window.outerHeight")?,
        inner_width: read(4, "window.innerWidth")?,
        inner_height: read(5, "window.innerHeight")?,
        avail_left: read(6, "screen.availLeft")?,
        avail_top: read(7, "screen.availTop")?,
        avail_width: read(8, "screen.availWidth")?,
        avail_height: read(9, "screen.availHeight")?,
    };
    return Ok(rect);
}

/// 滚动页面, 使CSS选择器命中的元素在水平和垂直方向尽可能居中.
///
/// 选择器没有命中目标, 或选择器本身无效时返回异常.
pub async fn scroll(driver: &WebDriver, css: &str) -> WebDriverResult<()> {
    if verbose() {
        iceyee_logger::info!("scroll", css);
    }
    driver
        .execute(
            r#"
                const element = document.querySelector(arguments[0]);
                if (element === null) {
                    throw new Error("CSS选择器未命中目标: " + arguments[0]);
                }
                element.scrollIntoView({
                    behavior: "instant",
                    block: "center",
                    inline: "center"
                });
            "#,
            vec![json!(css)],
        )
        .await?;
    return Ok(());
}

/// 对元素输入.
pub async fn send_keys(
    driver: &WebDriver,
    css: &str,
    index: usize,
    input: &str,
) -> WebDriverResult<()> {
    if verbose() {
        iceyee_logger::info!("send_key", css);
    }
    get_element(driver, css, index)
        .await?
        .send_keys(input)
        .await?;
    return Ok(());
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

/// 禁止加载图片, 这个接口影响后面执行的[open_browser], 默认是false.
pub fn set_disable_images(v: bool) {
    unsafe { DISABLE_IMAGES = v };
    return;
}

/// 按照默认设置窗口尺寸.
pub async fn set_rect_default(driver: &WebDriver) -> WebDriverResult<()> {
    let js = "return navigator.userAgent.includes('headless');";
    let headless = driver
        .execute(js, Vec::new())
        .await?
        .json()
        .as_bool()
        .unwrap_or(false);
    if headless {
        return Ok(());
    }
    let rect = screen(driver).await?;
    driver
        .set_window_rect(
            rect.avail_left + 30,
            rect.avail_top + 0,
            rect.avail_width as u32 - 60,
            rect.avail_height as u32 - 200,
        )
        .await?;
    return Ok(());
}

/// 将固定尺寸的窗口均匀铺开, 空间不足时允许窗口部分堆叠.
///
/// 窗口尺寸固定为600×500, 左右各预留20像素, 底部预留100像素.
/// index从0开始, 按从左到右、从上到下的顺序排列.
/// 只有一行或一列时, 窗口在对应方向居中.
pub async fn set_rect_grid(
    driver: &WebDriver,
    rows: usize,
    columns: usize,
    index: usize,
) -> WebDriverResult<()> {
    const WINDOW_WIDTH: i64 = 600;
    const WINDOW_HEIGHT: i64 = 500;
    const HORIZONTAL_MARGIN: i64 = 20;
    const BOTTOM_MARGIN: i64 = 100;
    let js = "return navigator.userAgent.includes('headless');";
    let headless = driver
        .execute(js, Vec::new())
        .await?
        .json()
        .as_bool()
        .unwrap_or(false);
    if headless {
        return Ok(());
    }
    if rows == 0 || columns == 0 {
        return Err(WebDriverError::FatalError(
            "rows和columns必须大于0".to_string(),
        ));
    }
    let count = rows
        .checked_mul(columns)
        .ok_or_else(|| WebDriverError::FatalError("网格数量溢出".to_string()))?;
    if count <= index {
        return Err(WebDriverError::FatalError(format!(
            "index超出网格范围: index={index}, rows={rows}, columns={columns}"
        )));
    }
    let result = driver
        .execute(
            "return [screen.availLeft, screen.availTop, screen.availWidth, screen.availHeight];",
            Vec::new(),
        )
        .await?;
    let values = result.json();
    let read = |index: usize, name: &str| -> WebDriverResult<i64> {
        values
            .get(index)
            .and_then(|value| value.as_i64())
            .ok_or_else(|| WebDriverError::FatalError(format!("无法读取{name}")))
    };
    let avail_left = read(0, "screen.availLeft")?;
    let avail_top = read(1, "screen.availTop")?;
    let avail_width = read(2, "screen.availWidth")?;
    let avail_height = read(3, "screen.availHeight")?;
    let usable_width = avail_width - HORIZONTAL_MARGIN * 2;
    let usable_height = avail_height - BOTTOM_MARGIN;
    if usable_width <= 0 || usable_height <= 0 {
        return Err(WebDriverError::FatalError(format!(
            "桌面可用区域不足: usable_width={usable_width}, usable_height={usable_height}"
        )));
    }
    let x_start = avail_left + HORIZONTAL_MARGIN;
    let y_start = avail_top;
    let horizontal_range = usable_width - WINDOW_WIDTH;
    let vertical_range = usable_height - WINDOW_HEIGHT;
    let column = (index % columns) as i64;
    let row = (index / columns) as i64;
    let x = if columns == 1 {
        x_start + horizontal_range / 2
    } else {
        x_start + column * horizontal_range / (columns - 1) as i64
    };
    let y = if rows == 1 {
        y_start + vertical_range / 2
    } else {
        y_start + row * vertical_range / (rows - 1) as i64
    };
    driver
        .set_window_rect(x, y, WINDOW_WIDTH as u32, WINDOW_HEIGHT as u32)
        .await?;
    return Ok(());
}

/// 设置页面缩放比例.
///
/// scale为80时表示设置成80%.
pub async fn set_scale(driver: &WebDriver, scale: usize) -> WebDriverResult<()> {
    driver
        .execute(
            "document.documentElement.style.scale = arguments[0];",
            vec![json!(format!("{scale}%"))],
        )
        .await?;
    return Ok(());
}

/// 设置窗口标题.
pub async fn set_title(driver: &WebDriver, title: &str) -> WebDriverResult<()> {
    let js = "document.title = arguments[0];";
    driver.execute(js, vec![json!(title)]).await?;
    return Ok(());
}

/// verbose默认是true.
pub fn set_verbose(v: bool) {
    unsafe { VERBOSE = v };
    return;
}

/// 启动 webdriver 子进程.
///
/// - @param port
///   - None: 随机挑选端口
///   - Some: 使用指定端口
/// - @return $0 子进程的 RAII 守卫, drop 时自动 kill 并回收
/// - @return $1 实际监听的端口
pub fn start_webdriver(port: Option<u16>) -> (DropChild, u16) {
    static INIT_RUSTLS_PROVIDER: Once = Once::new();
    INIT_RUSTLS_PROVIDER.call_once(|| {
        rustls::crypto::aws_lc_rs::default_provider()
            .install_default()
            .ok();
    });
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

/// 获取元素的文本.
pub async fn text(driver: &WebDriver, css: &str, index: usize) -> WebDriverResult<String> {
    if verbose() {
        iceyee_logger::info!("text", css);
    }
    return Ok(get_element(driver, css, index).await?.text().await?);
}

fn verbose() -> bool {
    return unsafe { VERBOSE };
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
    t: u64,
) -> WebDriverResult<()> {
    const STEP: u64 = 500;
    if verbose() {
        iceyee_logger::info!("wait_element", css, number, t);
    }
    let mut stdout = tokio::io::stdout();
    for x in 0..(t * 1_000 / STEP) {
        if x != 0 {
            iceyee_time::sleep(STEP).await;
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
    return Err(WebDriverError::Timeout("wait_element".to_string()));
}

/// 等待页面加载完毕.
///
/// - @param t 等待超时，单位:秒.
pub async fn wait_ready(driver: &WebDriver, t: u64) -> WebDriverResult<()> {
    const STEP: u64 = 500;
    if verbose() {
        iceyee_logger::info!("wait_ready", t);
    }
    let mut stdout = tokio::io::stdout();
    for x in 0..(t * 1_000 / STEP) {
        if x != 0 {
            iceyee_time::sleep(STEP).await;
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

/// 等待URL变化.
///
/// - @param url 用于与当前页面url比较.
/// - @param contains
///   - true 当`current_url.contains(url)`时返回
///   - false 当`!current_url.contains(url)`时返回
/// - @param t 等待超时，单位:秒.
pub async fn wait_url_contains(
    driver: &WebDriver,
    url: &str,
    contains: bool,
    t: u64,
) -> WebDriverResult<()> {
    const STEP: u64 = 500;
    if verbose() {
        iceyee_logger::info!("wait_url_contains", url, t);
    }
    let mut stdout = tokio::io::stdout();
    for x in 0..(t * 1_000 / STEP) {
        if x != 0 {
            iceyee_time::sleep(STEP).await;
        }
        if verbose() {
            stdout
                .write_all(format!("\r{x}    ").as_bytes())
                .await
                .expect("Stdout::write_all");
            stdout.flush().await.expect("Stdout::flush");
        }
        let current = driver.current_url().await?;
        if (contains && current.as_str().contains(url))
            || (!contains && !current.as_str().contains(url))
        {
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
    return Err(WebDriverError::Timeout("wait_url_contains".to_string()));
}

/// 等待URL变化.
///
/// - @param url 用于与当前页面url比较.
/// - @param equals
///   - true 当`current_url==url`时返回
///   - false 当`current_url!=url`时返回
/// - @param t 等待超时，单位:秒.
pub async fn wait_url_equals(
    driver: &WebDriver,
    url: &str,
    equals: bool,
    t: u64,
) -> WebDriverResult<()> {
    const STEP: u64 = 500;
    if verbose() {
        iceyee_logger::info!("wait_url_equals", url, t);
    }
    let mut stdout = tokio::io::stdout();
    for x in 0..(t * 1_000 / STEP) {
        if x != 0 {
            iceyee_time::sleep(STEP).await;
        }
        if verbose() {
            stdout
                .write_all(format!("\r{x}    ").as_bytes())
                .await
                .expect("Stdout::write_all");
            stdout.flush().await.expect("Stdout::flush");
        }
        let current = driver.current_url().await?;
        if (equals && current.as_str() == url) || (!equals && current.as_str() != url) {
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
    return Err(WebDriverError::Timeout("wait_url_equals".to_string()));
}
