/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 20:08:13.166990
+ Revised: 	2026/12/27 20:21:31.579376
*/

//! The libraries' licences, opened as a text file in the user's own editor: written anew each time, so
//! it is always this version's, and kept, so it opens without a connection.

use std::path::Path;

use gpui_kit::{AppContext, Context};

use crate::{Notice, Session};

const LOG: &str = "burnwarden::session";

impl Session {
    /// Writes `text` to the licences' file off the UI thread, then opens it.
    pub fn open_licences(&mut self, text: &'static str, cx: &mut Context<Self>) {
        let (file, open_file) = (self.services.licences_file.clone(), self.services.open_file);
        let task = cx.spawn(async move |this, cx| {
            let opened = cx.background_spawn(async move { write(&file, text).and_then(|()| open_file(&file)) }).await;
            let Err(error) = opened else { return };
            tracing::error!(target: LOG, %error, "the third-party licences couldn't be opened");
            if this.update(cx, |session, cx| session.report(Notice::LicencesNotOpened, cx)).is_err() {
                tracing::debug!(target: LOG, "session closed before the licences' error was shown");
            }
        });
        self.keep(task);
    }
}

fn write(file: &Path, text: &str) -> std::io::Result<()> {
    if let Some(folder) = file.parent() {
        std::fs::create_dir_all(folder)?;
    }
    std::fs::write(file, text)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_file_is_written_anew_in_a_folder_made_for_it() {
        let folder = tempfile::tempdir().unwrap();
        let file = folder.path().join("data").join("licences.txt");
        write(&file, "an older version's longer text").unwrap();
        write(&file, "new").unwrap();
        assert_eq!(std::fs::read_to_string(&file).unwrap(), "new");
    }
}
