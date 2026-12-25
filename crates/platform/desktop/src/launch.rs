/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:26.943418
+ Revised: 	2026/12/25 01:33:07.248243
*/

use std::io;
use std::path::Path;
use std::process::{Command, Stdio};

/// Starts `program` on its own: no inherited input or output, and on Windows outside this
/// console and process group, so closing this copy doesn't close it. The error never names the
/// path: it is logged, and the path holds the user's name.
pub fn launch_detached(program: &Path, arguments: &[String]) -> io::Result<()> {
    detached(program, arguments)?.spawn().map(drop)
}

/// [`launch_detached`] with `folder` as the place for the program's temporary files. A setup unpacks itself there and
/// runs what it unpacked: started as an administrator, that must be where only administrators write, not the user's
/// own Temp folder.
pub fn launch_detached_unpacking_in(folder: &Path, program: &Path, arguments: &[String]) -> io::Result<()> {
    unpacking_in(folder, program, arguments)?.spawn().map(drop)
}

/// The variables that name the folder for temporary files.
const TEMP_VARS: [&str; 2] = ["TMP", "TEMP"];

fn unpacking_in(folder: &Path, program: &Path, arguments: &[String]) -> io::Result<Command> {
    let mut command = detached(program, arguments)?;
    for name in TEMP_VARS {
        // The setup gives an app it reopens its own back (`Reopen` in packaging/windows/burnwarden.iss).
        command.env(format!("BURNWARDEN_USER_{name}"), std::env::var_os(name).unwrap_or_default()).env(name, folder);
    }
    Ok(command)
}

/// The command both start: no input or output, on its own.
fn detached(program: &Path, arguments: &[String]) -> io::Result<Command> {
    if !program.is_file() {
        return Err(io::Error::new(io::ErrorKind::NotFound, "the program doesn't exist".to_owned()));
    }
    let mut command = Command::new(program);
    command.args(arguments).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const DETACHED_PROCESS: u32 = 0x0000_0008;
        const CREATE_NEW_PROCESS_GROUP: u32 = 0x0000_0200;
        command.creation_flags(DETACHED_PROCESS | CREATE_NEW_PROCESS_GROUP);
    }
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        command.process_group(0);
    }
    Ok(command)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_program_unpacking_elsewhere_gets_both_variables_and_the_users_own_to_give_back() {
        let program = std::env::current_exe().unwrap();
        let folder = Path::new("unpack-here");
        let command = unpacking_in(folder, &program, &[]).unwrap();
        let given = |name: &str| command.get_envs().find(|(key, _)| *key == name).and_then(|(_, value)| value);
        for name in ["TMP", "TEMP"] {
            assert_eq!(given(name), Some(folder.as_os_str()));
            let own = std::env::var_os(name).unwrap_or_default();
            assert_eq!(given(&format!("BURNWARDEN_USER_{name}")), Some(own.as_os_str()));
        }
    }

    #[test]
    fn a_missing_program_is_reported() {
        let error = launch_detached(Path::new("no/such/program"), &[]).unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::NotFound);
        assert!(!error.to_string().contains("such"), "{error}");
    }
}
