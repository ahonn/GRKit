//! The answers of the runtime to the mailbox commands: little-endian words,
//! a result code that each command shares, and lists that come a page at a
//! time.

use crate::{
    protocol::{Problem, ProblemCode},
    runtime_backend::{camera_busy, RuntimeBackend},
};
use grkit_core::abi::{CONTROL_BUSY, CONTROL_CHANGED, CONTROL_INVALID, CONTROL_UNSUPPORTED};

type Result<T> = std::result::Result<T, Problem>;

fn problem(status: u16, code: ProblemCode, detail: &'static str) -> Problem {
    Problem::new(status, code, detail)
}

/// The word at the byte `at` of `bytes`.
pub(crate) fn word(bytes: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_le_bytes(bytes.get(at..at + 4)?.try_into().ok()?))
}

/// The problems of the result codes of one resource.
pub(crate) struct Codes {
    /// What the camera lists, as in "The recipe list of the camera".
    pub list: &'static str,
    /// The detail of `CONTROL_CHANGED`.
    pub changed: &'static str,
    /// The detail of `CONTROL_UNSUPPORTED`.
    pub unsupported: &'static str,
    /// The problem of `CONTROL_INVALID`, when the resource has one.
    pub invalid: Option<fn() -> Problem>,
}

impl Codes {
    /// An answer that does not have the form of the command.
    pub(crate) fn malformed(&self) -> Problem {
        Problem::new(
            503,
            ProblemCode::RuntimeInvalid,
            format!("{} of the camera is malformed.", self.list),
        )
    }

    /// The answer `bytes` of a command whose result is `result`.
    pub(crate) fn checked(&self, (result, bytes): (u32, Vec<u8>)) -> Result<Vec<u8>> {
        match result {
            0 => Ok(bytes),
            CONTROL_BUSY => Err(camera_busy()),
            CONTROL_CHANGED => Err(problem(409, ProblemCode::RuntimeChanged, self.changed)),
            CONTROL_INVALID => Err(self.invalid.map_or_else(rejected, |invalid| invalid())),
            CONTROL_UNSUPPORTED => Err(problem(
                503,
                ProblemCode::RuntimeProtocolUnsupported,
                self.unsupported,
            )),
            _ => Err(rejected()),
        }
    }

    /// Reads a list that the command `command` answers a page at a time,
    /// from the row of its payload. `page` reads one answer: it keeps its
    /// entries, from none at the page of row 0, and gives the number of
    /// rows, the first row of the page, the number of its entries, and the
    /// count of changes of the list. The list can change between two pages:
    /// then the read starts again, a few times, else the list changed.
    /// Returns the last answer, for the words of its header.
    pub(crate) fn read_pages(
        &self,
        backend: &mut dyn RuntimeBackend,
        command: u32,
        mut page: impl FnMut(&[u8]) -> Result<Page>,
    ) -> Result<Vec<u8>> {
        const READS: u32 = 3;
        let (mut first, mut revision, mut reads) = (0u32, None, 1);
        loop {
            let bytes = self.checked(backend.exchange(command, &first.to_le_bytes())?)?;
            let Page {
                count,
                at,
                entries,
                revision: changes,
            } = page(&bytes)?;
            if at != first {
                return Err(self.malformed());
            }
            if *revision.get_or_insert(changes) != changes {
                if reads == READS {
                    return Err(problem(409, ProblemCode::RuntimeChanged, self.changed));
                }
                (first, revision, reads) = (0, None, reads + 1);
                continue;
            }
            first += entries;
            if first >= count || entries == 0 {
                if first != count {
                    return Err(self.malformed());
                }
                return Ok(bytes);
            }
        }
    }
}

fn rejected() -> Problem {
    problem(
        503,
        ProblemCode::RuntimeInvalid,
        "The camera rejected the command.",
    )
}

/// What a page of a list gives.
pub(crate) struct Page {
    /// The number of rows of the list.
    pub count: u32,
    /// The first row of the page.
    pub at: u32,
    /// The number of entries of the page.
    pub entries: u32,
    /// The count of changes of the list, the same on each page of one list.
    pub revision: u32,
}
