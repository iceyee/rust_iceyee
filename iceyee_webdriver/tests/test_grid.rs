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
pub async fn test_grid() {
    let (_child, port) = iceyee_webdriver::start_webdriver(None);
    let mut drivers = Vec::new();
    for x in 0..6 {
        let _driver = iceyee_webdriver::open_browser(port, false, None, None)
            .await
            .expect("");
        iceyee_webdriver::set_rect_grid(&_driver, 2, 3, x)
            .await
            .ok();
        drivers.push(_driver);
    }
    tokio::signal::ctrl_c().await.ok();
    for driver in drivers {
        driver.quit().await.ok();
    }
    return;
}
