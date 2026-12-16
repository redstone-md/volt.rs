//! Outgoing email over SMTP, or printed to the log in development.

use lettre::message::{Mailbox, header::ContentType};
use lettre::{AsyncSmtpTransport, AsyncTransport, Message, Tokio1Executor};
use voltrs::{Result, log};

use crate::app::ResultExt;
use crate::config::Config;

/// A plain-text email.
pub struct Email {
    pub to: String,
    pub subject: String,
    pub body: String,
}

#[derive(Clone)]
pub struct Mailer {
    from: Mailbox,
    transport: Option<AsyncSmtpTransport<Tokio1Executor>>,
}

impl Mailer {
    pub fn new(config: &Config) -> Result<Self> {
        let from = config.mail_from.parse().or_internal("MAIL_FROM is not a valid address")?;
        let transport = match &config.smtp_url {
            Some(url) => {
                Some(AsyncSmtpTransport::<Tokio1Executor>::from_url(url).or_internal("invalid SMTP_URL")?.build())
            }
            None => None,
        };
        Ok(Self { from, transport })
    }

    pub fn kind(&self) -> &'static str {
        if self.transport.is_some() { "smtp" } else { "log" }
    }

    pub async fn send(&self, email: Email) -> Result<()> {
        let Some(transport) = &self.transport else {
            log::info(&format!("email to {}: {}\n{}", email.to, email.subject, email.body));
            return Ok(());
        };
        let message = Message::builder()
            .from(self.from.clone())
            .to(email.to.parse().or_internal("invalid recipient")?)
            .subject(email.subject)
            .header(ContentType::TEXT_PLAIN)
            .body(email.body)
            .or_internal("cannot build the email")?;
        transport.send(message).await.or_internal("cannot send the email")?;
        Ok(())
    }
}
