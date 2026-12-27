/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:29.861412
+ Revised: 	2026/12/27 20:21:31.694459
*/

/// A problem with the app itself the user needs to see, kept until dismissed.
/// Usage problems are not notices: the meter shows them in place, beside the last figures.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Notice {
    /// Settings could not be written.
    SettingsNotSaved,
    /// The settings file was damaged at start-up; defaults are in use.
    SettingsDamaged,
    /// The settings file couldn't be read at start-up (locked, no permission); defaults are in
    /// use and it is left as it is, never saved over.
    SettingsUnreadable,
    /// The libraries' licences couldn't be written to their file, or it couldn't be opened.
    LicencesNotOpened,
    /// The log file couldn't be opened; the app runs on without one.
    LogsUnavailable,
}

/// The notices waiting to be dismissed, oldest first; the oldest shows.
#[derive(Debug, Default)]
pub(crate) struct Notices(Vec<Notice>);

impl Notices {
    pub(crate) fn new(waiting: Vec<Notice>) -> Self {
        let mut notices = Self::default();
        waiting.into_iter().for_each(|notice| notices.add(notice));
        notices
    }

    pub(crate) fn shown(&self) -> Option<&Notice> {
        self.0.first()
    }

    /// After those waiting; one already waiting isn't added twice.
    pub(crate) fn add(&mut self, notice: Notice) {
        if !self.0.contains(&notice) {
            self.0.push(notice);
        }
    }

    /// Takes away the one shown, so the next shows.
    pub(crate) fn dismiss(&mut self) {
        if !self.0.is_empty() {
            self.0.remove(0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_later_notice_waits_behind_the_one_shown() {
        let mut notices = Notices::new(vec![Notice::SettingsDamaged, Notice::LogsUnavailable]);
        notices.add(Notice::SettingsNotSaved);
        notices.add(Notice::SettingsNotSaved);
        assert_eq!(notices.shown(), Some(&Notice::SettingsDamaged));
        notices.dismiss();
        assert_eq!(notices.shown(), Some(&Notice::LogsUnavailable));
        notices.dismiss();
        assert_eq!(notices.shown(), Some(&Notice::SettingsNotSaved));
        notices.dismiss();
        notices.dismiss();
        assert_eq!(notices.shown(), None);
    }
}
