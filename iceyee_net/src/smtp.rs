// **************************************************
// *  Author: Iceyee                                *
// *  Mail: iceyee.studio@qq.com                    *
// *  Git: https://github.com/iceyee                *
// **************************************************
//

//! SMTP协议.

/* Use. */

use iceyee_error::CString;
use lettre::address::Address;
use lettre::message::Message;
use lettre::transport::smtp::authentication::Credentials;
use lettre::transport::smtp::AsyncSmtpTransport;
use lettre::AsyncTransport;
use lettre::Tokio1Executor;

/* Enum. */

/* Trait. */

/* Struct. */

pub struct MailAgent;

impl MailAgent {
    /// 发送邮件.
    pub async fn send(
        server: &str,
        name: &str,
        auth: &str,
        to: &str,
        title: &str,
        body: &str,
    ) -> bool {
        if let Err(e) = Self::send_(server, name, auth, to, title, body).await {
            iceyee_logger::error!(e);
            return false;
        } else {
            return true;
        }
    }

    async fn send_(
        server: &str,
        name: &str,
        auth: &str,
        to: &str,
        title: &str,
        body: &str,
    ) -> Result<(), CString> {
        let message = Message::builder()
            .sender(name.parse::<Address>().unwrap().into())
            .from(name.parse::<Address>().unwrap().into())
            .to(to.parse::<Address>().unwrap().into())
            .subject(title)
            .body(body.to_string())
            .map_err(|e| iceyee_error::c!(e))?;
        let formatted: Vec<u8> = message.formatted();
        AsyncSmtpTransport::<Tokio1Executor>::relay(server)
            .map_err(|e| iceyee_error::c!(e))?
            .credentials(Credentials::new(name.to_string(), auth.to_string()))
            .build()
            .send(message)
            .await
            .map_err(|e| iceyee_error::c!(e))?;
        /* 日志放在发送之后, 失败仅跳过日志, 不影响发送结果. */
        if let Ok(a002) = String::from_utf8(formatted) {
            iceyee_logger::warn!("\n", a002);
        }
        return Ok(());
    }
}

/* Function. */
