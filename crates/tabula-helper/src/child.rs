// SPDX-License-Identifier: AGPL-3.0-only
//! The side of the helper process.

use std::io::{self, Read, Write};

/// First of all: no crash may open a dialog, and the app learns that this is the helper.
pub fn begin() {
    crate::system::without_crash_dialogs();
    write(crate::HELLO);
}

/// Ends the process when the app is gone.
fn write(bytes: &[u8]) {
    let mut output = io::stdout().lock();
    if output
        .write_all(bytes)
        .and_then(|()| output.flush())
        .is_err()
    {
        std::process::exit(0);
    }
}

/// The next frame without its length. `None`: the input is closed or is not for us, and the helper should end.
pub fn read(longest: usize) -> Option<Vec<u8>> {
    let mut input = io::stdin().lock();
    let mut length = [0; 4];
    input.read_exact(&mut length).ok()?;
    let length = u32::from_le_bytes(length) as usize;
    if length == 0 || length > longest {
        return None;
    }
    let mut frame = vec![0; length];
    input.read_exact(&mut frame).ok()?;
    Some(frame)
}

/// A whole answer, for [`crate::Helper::reply`].
pub fn reply(bytes: &[u8]) {
    let length = u32::try_from(bytes.len()).unwrap_or(u32::MAX);
    write(&length.to_le_bytes());
    write(bytes);
}

/// A part of an answer, sent at once, for [`crate::Helper::take`]: what hangs later then does not hide what is done.
pub fn piece(bytes: &[u8]) {
    write(bytes);
}
