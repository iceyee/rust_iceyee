// **************************************************
// *  Author: Iceyee                                *
// *  Mail: iceyee.studio@qq.com                    *
// *  Git: https://github.com/iceyee                *
// **************************************************
//

/* Use. */

/* Enum. */

/* Trait. */

/* Struct. */

/* Function. */

#[tokio::test]
pub async fn test_browser_steam() {
    let (_child, port) = iceyee_webdriver::start_webdriver(None);
    // iceyee_webdriver::set_disable_images(true);
    let driver = iceyee_webdriver::open_browser(port, false, None, Some("localhost:1082"))
        .await
        .expect("");
    iceyee_webdriver::intercept_images(&driver, &[]).await.ok();
    iceyee_webdriver::set_rect_default(&driver).await.ok();
    driver.goto("https://steamcommunity.com/").await.ok();
    iceyee_webdriver::click(&driver, "#global_actions .global_action_link", 0)
        .await
        .ok();
    tokio::signal::ctrl_c().await.ok();
    driver.quit().await.ok();
    return;
}
