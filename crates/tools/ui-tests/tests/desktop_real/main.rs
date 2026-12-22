/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/10 07:44:20.156659
+ Revised: 	2026/12/22 19:55:50.245842
*/

//! Real-input UI tests (Windows, opt-in): the real mouse and keyboard, with the window shown, for
//! what posted messages can't prove. Nobody should use the computer while they run (about a
//! minute); the pointer is put back afterwards.
//!
//! ```sh
//! cargo build -p burnwarden && cargo test -p burnwarden-ui-tests --test desktop_real [-- <name filter>]
//! ```
//!
//! Everything a posted message can prove stays in the `rendered` group. Here: the system's own
//! title-bar drag and border resize (and that the window comes back there), the first click on a
//! window without the focus, a hover tooltip, and the tray icon's real clicks.

mod tray;
mod window;

use std::process::ExitCode;
use std::time::Instant;

use desktop::real_input::screen::see_physical_pixels;
use ui_tests::layout::{Colors, HeaderParts, header_parts};
use ui_tests::{Home, TestApp};

type Case = (&'static str, fn() -> Result<(), String>);

/// How long a newly opened window gets before real input meets it.
const SETTLE: std::time::Duration = std::time::Duration::from_secs(1);

/// Starts a shown app on `home`, with `extra` environment.
pub fn launch(home: &Home, extra: &[(&str, String)]) -> Result<TestApp, String> {
    let mut environment = vec![("BURNWARDEN_SHOW_TEST_WINDOW", "1".to_owned())];
    environment.extend(extra.iter().cloned());
    let app = home.launch(&environment)?;
    // A new window is still being placed and activated for a moment; real input meeting it then
    // lands on a window that is moving.
    std::thread::sleep(SETTLE);
    Ok(app)
}

/// The header's controls once two captures a moment apart agree. A window just opened can still be
/// drawing its icons (they are rasterised as they load): read too early, the rightmost control found
/// isn't the X, and real input pressed there does nothing.
pub fn settled_header(app: &mut TestApp) -> Result<HeaderParts, String> {
    const APART: std::time::Duration = std::time::Duration::from_millis(250);
    const TRIES: usize = 20;
    let colors = Colors::from_state(&app.state()?)?;
    let mut last = header_parts(&app.capture()?, &colors)?;
    for _ in 0..TRIES {
        std::thread::sleep(APART);
        let now = header_parts(&app.capture()?, &colors)?;
        if now == last {
            return Ok(now);
        }
        last = now;
    }
    Err("the header kept changing; its controls couldn't be read".to_owned())
}

fn main() -> ExitCode {
    if !cfg!(windows) {
        println!("real-input UI tests run on Windows only; skipped");
        return ExitCode::SUCCESS;
    }
    if let Err(error) = see_physical_pixels() {
        eprintln!("couldn't switch to physical pixels: {error}");
        return ExitCode::FAILURE;
    }
    let filter: Vec<String> = std::env::args().skip(1).filter(|a| !a.starts_with('-')).collect();
    let cases: Vec<Case> = window::cases()
        .into_iter()
        .chain(tray::cases())
        .filter(|(name, _)| filter.is_empty() || filter.iter().any(|f| name.contains(f.as_str())))
        .collect();
    let total = cases.len();
    if total == 0 {
        eprintln!("no case matches {filter:?}");
        return ExitCode::FAILURE;
    }
    let mut failures = 0;
    for (name, case) in cases {
        let started = Instant::now();
        // The desktop is shared: another program's window or the taskbar can get in the way of
        // one attempt. A second attempt is allowed, and said; a real break fails both.
        let outcome = match case() {
            Ok(()) => Ok(None),
            Err(first) => case().map(|()| Some(first)),
        };
        let seconds = started.elapsed().as_secs_f32();
        match outcome {
            Ok(None) => println!("ok      {name} ({seconds:.1} s)"),
            Ok(Some(first)) => println!("ok      {name} on the second try ({seconds:.1} s); the first: {first}"),
            Err(error) => {
                println!("FAILED  {name}: {error}");
                failures += 1;
            }
        }
    }
    println!("\n{} of {total} passed", total - failures);
    if failures == 0 { ExitCode::SUCCESS } else { ExitCode::FAILURE }
}
