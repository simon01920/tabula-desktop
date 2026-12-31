// SPDX-License-Identifier: AGPL-3.0-only
//! Tabula must come back (UPDATES §5.3): the installer starts it again only when it succeeds. A copy of this program
//! waits beside it and starts whatever is installed, should nobody else do so. Windows only.

use std::ffi::OsString;
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use super::site::RELEASES;
use super::start::{AFTER_GUARD, Lock};
use super::{recovery, system};

const FLAG: &str = "--update-guard";
const HELLO: &str = "guard: here";
/// Not the name of the program: the installer closes that one.
pub const FILE: &str = "tabula-desktop-guard.exe";

const STEP: Duration = Duration::from_secs(1);
/// The old Tabula must let go of the lock, else there was no installation. In steps.
const LEAVES: u32 = 60;
/// Somebody else who only looks at the lock holds it for a moment. A running Tabula keeps it.
const STEADY: u32 = 10;
const COMES_BACK: u32 = 3 * 60;
/// For a slow installer, which would close the program that the guard starts.
const INSTALLS: u32 = 10 * 60;

/// What the guard sees and does. The tests have their own.
pub trait World {
    fn sleep(&mut self);
    /// Whether a Tabula runs.
    fn is_held(&mut self) -> bool;
    fn is_installing(&mut self) -> bool;
    /// Whether the installed program could be started.
    fn start(&mut self) -> bool;
    fn give_up(&mut self);
}

pub fn watch(world: &mut dyn World) {
    let mut left = 0;
    while world.is_held() {
        left += 1;
        if left > LEAVES {
            // The installation never began, and Tabula still runs.
            return;
        }
        world.sleep();
    }
    if is_back(world, COMES_BACK) {
        return;
    }
    let mut waited = COMES_BACK;
    while world.is_installing() && waited < INSTALLS {
        waited += 1;
        world.sleep();
    }
    // The installer may have started it just now.
    if is_back(world, STEADY) || (world.start() && is_back(world, COMES_BACK)) {
        return;
    }
    world.give_up();
}

/// Whether somebody takes the lock within `patience` and keeps it.
fn is_back(world: &mut dyn World, patience: u32) -> bool {
    let (mut held, mut waited) = (0, 0);
    while waited < patience || held > 0 {
        held = if world.is_held() { held + 1 } else { 0 };
        if held >= STEADY {
            return true;
        }
        waited += 1;
        world.sleep();
    }
    false
}

struct Real {
    /// `updates/`
    directory: PathBuf,
    program: PathBuf,
}

impl World for Real {
    fn sleep(&mut self) {
        thread::sleep(STEP);
    }

    fn is_held(&mut self) -> bool {
        // Given back at once.
        matches!(Lock::take(&self.directory), Ok(None))
    }

    fn is_installing(&mut self) -> bool {
        system::leftovers().iter().any(|folder| {
            let files = std::fs::read_dir(folder).into_iter().flatten().flatten();
            // A program that runs cannot be opened for writing.
            files.into_iter().any(|file| {
                let path = file.path();
                path.extension().is_some_and(|end| end == "exe")
                    && std::fs::File::options().write(true).open(path).is_err()
            })
        })
    }

    fn start(&mut self) -> bool {
        Command::new(&self.program).arg(AFTER_GUARD).spawn().is_ok()
    }

    fn give_up(&mut self) {
        recovery::say_install_again();
        system::open(RELEASES);
    }
}

/// Called before anything else. `true`: this process was a guard and has finished.
pub fn is_one() -> bool {
    let mut arguments = std::env::args_os().skip(1);
    if arguments.next().is_none_or(|flag| flag != FLAG) {
        return false;
    }
    let (Some(directory), Some(program)) = (arguments.next(), arguments.next()) else {
        return true;
    };
    // The one who started it waits for this line.
    let _ = writeln!(std::io::stdout(), "{HELLO}");
    let _ = std::io::stdout().flush();
    watch(&mut Real {
        directory: directory.into(),
        program: program.into(),
    });
    true
}

/// Copies this program into `directory`, starts it as a guard and waits until it answers.
pub fn start(directory: &Path) -> std::io::Result<()> {
    let program = std::env::current_exe()?;
    let copy = directory.join(FILE);
    std::fs::copy(&program, &copy)?;
    let arguments: [OsString; 3] = [FLAG.into(), directory.into(), program.into()];
    let mut child = Command::new(&copy)
        .args(arguments)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()?;
    let output = child.stdout.take();
    let (answer, answered) = mpsc::channel();
    thread::spawn(move || {
        let line = output.and_then(|output| BufReader::new(output).lines().next()?.ok());
        let _ = answer.send(line);
    });
    match answered.recv_timeout(Duration::from_secs(5)) {
        Ok(Some(line)) if line == HELLO => Ok(()),
        _ => {
            let _ = child.kill();
            Err(std::io::ErrorKind::TimedOut.into())
        }
    }
}
