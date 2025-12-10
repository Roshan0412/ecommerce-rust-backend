use anyhow::{Result};
use lettre::transport::smtp::authentication::Credentials;
use lettre::{Message, SmtpTransport, Transport};
use std::env;

pub async fn send_email(to: &str, subject: &str, body: &str) -> Result<()> {

    let smtp_host = env::var("SMTP_HOST")?;
    let smtp_user = env::var("SMTP_USER")?;
    let smtp_pass = env::var("SMTP_PASS")?;

    let email = Message::builder()
        .from(smtp_user.parse()?)
        .to(to.parse()?)
        .subject(subject)
        .header(lettre::message::header::ContentType::TEXT_HTML)
        .body(body.to_string())?;

    let creds: Credentials = Credentials::new(smtp_user.clone(), smtp_pass);

    let mailer = SmtpTransport::relay(&smtp_host)?
        .credentials(creds)
        .build();

    mailer.send(&email)?;

    Ok(())
}
