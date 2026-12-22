/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 11:11:23.831658
+ Revised: 	2026/12/22 11:11:23.831658
*/

//! Usage promotions on now (2× usage and the like), checked at start and then every few hours:
//! they last days, and the answer that holds them is large. A failed check keeps the last notices
//! and is only logged, since nothing about the usage figures depends on it.

use std::time::Duration;

use gpui_kit::{AppContext, Context, Task};
use std::sync::Arc;

use usage::{Promotion, ReadPromotions, UsageError};

use crate::Session;

const LOG: &str = "burnwarden::promotions";

/// How often promotions are checked.
pub const PROMOTIONS_EVERY: Duration = Duration::from_secs(3 * 60 * 60);

/// The notices last read, and the loop that reads them.
#[derive(Default)]
pub(crate) struct PromotionsState {
    pub shown: Vec<Promotion>,
    pub checker: Option<Task<()>>,
}

async fn read_promotions(source: Arc<dyn ReadPromotions>) -> Result<Vec<Promotion>, UsageError> {
    source.promotions()
}

impl Session {
    /// The promotions on now, as last read.
    pub fn promotions(&self) -> &[Promotion] {
        &self.promotions.shown
    }

    /// Starts the checks: one now, then one every [`PROMOTIONS_EVERY`] for as long as the session.
    pub(crate) fn start_promotion_checks(&mut self, cx: &mut Context<Self>) {
        let source = self.services.promotions.clone();
        self.promotions.checker = Some(cx.spawn(async move |this, cx| {
            let mut read = cx.background_spawn(read_promotions(source.clone())).await;
            // Ends when the session does.
            while this.update(cx, |session, cx| session.take_promotions(read, cx)).is_ok() {
                cx.background_executor().timer(PROMOTIONS_EVERY).await;
                read = cx.background_spawn(read_promotions(source.clone())).await;
            }
        }));
    }

    fn take_promotions(&mut self, read: Result<Vec<Promotion>, UsageError>, cx: &mut Context<Self>) {
        match read {
            Ok(promotions) => {
                if promotions != self.promotions.shown {
                    tracing::info!(target: LOG, count = promotions.len(), "promotions changed");
                    self.promotions.shown = promotions;
                    cx.notify();
                }
            }
            Err(error) => tracing::warn!(target: LOG, %error, "promotions not read; the last ones stay"),
        }
    }
}
