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
pub async fn test_buff_grid() {
    let (_child, port) = iceyee_webdriver::start_webdriver(None);
    let driver = iceyee_webdriver::open_browser(port, false, None, None)
        .await
        .expect("");
    iceyee_webdriver::set_rect_grid(&driver, 2, 3, 0).await.ok();
    driver
        .goto("https://buff.163.com/goods/42998#tab=history")
        .await
        .ok();
    iceyee_webdriver::wait_ready(&driver, 60).await.ok();
    iceyee_webdriver::click(&driver, ".nav_entries ul li a", 0)
        .await
        .ok();
    iceyee_webdriver::wait_element(&driver, "iframe", 1, 60)
        .await
        .ok();
    iceyee_webdriver::scroll(&driver, "iframe").await.ok();
    tokio::signal::ctrl_c().await.ok();
    driver.quit().await.ok();
    return;
}
