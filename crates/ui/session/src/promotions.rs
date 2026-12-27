/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 11:11:23.831658
+ Revised: 	2026/12/27 20:21:31.744282
*/

//! Usage promotions on now (2× usage and the like), checked at start, then every few hours while
//! none is on and only around its end while one is (another won't start meanwhile); the answer
//! that holds them is large. A failed check keeps the last notices and is only logged, since
//! nothing about the usage figures depends on it.

use std::time::Duration;

use gpui_kit::{AppContext, Context, Task};
use std::sync::Arc;

use usage::{Promotion, ReadPromotions, UsageError};

use crate::{Session, wall_timer};

const LOG: &str = "burnwarden::promotions";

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

    /// Starts the checks: one now, then as [`usage::next_promotion_check`] says, for as long as the
    /// session.
    pub(crate) fn start_promotion_checks(&mut self, cx: &mut Context<Self>) {
        let source = self.services.promotions.clone();
        self.promotions.checker = Some(cx.spawn(async move |this, cx| {
            let mut read = cx.background_spawn(read_promotions(source.clone())).await;
            // Ends when the session does.
            while let Ok(wait) = this.update(cx, |session, cx| session.take_promotions(read, cx)) {
                wall_timer::wait(wait, cx).await;
                read = cx.background_spawn(read_promotions(source.clone())).await;
            }
        }));
    }

    /// Keeps what was read, and says how long until the next check.
    fn take_promotions(&mut self, read: Result<Vec<Promotion>, UsageError>, cx: &mut Context<Self>) -> Duration {
        let is_unreached = matches!(read, Err(UsageError::Unreachable(_)));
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
        let wait = usage::next_promotion_check(&self.promotions.shown, self.now());
        // As the usage itself: a computer that wakes often has no network yet.
        let wait = if is_unreached { wait.min(usage::MAX_WAIT_UNREACHED) } else { wait };
        tracing::debug!(target: LOG, minutes = wait.as_secs() / 60, "next promotion check");
        wait
    }
}
