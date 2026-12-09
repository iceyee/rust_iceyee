// **************************************************
// *  Author: Iceyee                                *
// *  Mail: iceyee.studio@qq.com                    *
// *  Git: https://github.com/iceyee                *
// **************************************************
//

/* Use. */

use thirtyfour::error::WebDriverResult;
use thirtyfour::WebDriver;

/* Enum. */

/* Trait. */

/* Struct. */

/* Function. */

#[tokio::test]
pub async fn test_1() {
    let (_child, port) = iceyee_webdriver::start_webdriver(None);
    let driver = iceyee_webdriver::open_browser(port, false, None, Some("localhost:1082"))
        .await
        .expect("");
    driver.goto("https://steamcommunity.com/").await.ok();
    tokio::signal::ctrl_c().await.ok();
    driver.quit().await.ok();
    return;
}
