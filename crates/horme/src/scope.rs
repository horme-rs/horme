//! Keep failure state with a callback future without changing its &mut C API.
//! Only an address and a flag are visible while polling. No connection is
//! stored here or handed out implicitly. A suspended future owns its state.

use std::cell::RefCell;
use std::future::{Future, poll_fn};
use std::pin::pin;

use diesel::result::Error;

struct Frame {
    connection: usize,
    blocked: bool,
}

thread_local! {
    static ACTIVE: RefCell<Vec<Frame>> = const { RefCell::new(Vec::new()) };
}

// Restore the enclosing scope even if a callback unwinds. Never borrow the
// stack across a poll: nested transactions and unrelated futures can run here.
struct PollGuard<'a>(&'a mut bool);

impl Drop for PollGuard<'_> {
    fn drop(&mut self) {
        *self.0 = ACTIVE.with_borrow_mut(|stack| stack.pop().expect("active poll").blocked);
    }
}

pub(crate) async fn run<T, E: From<Error>>(
    connection: usize,
    future: impl Future<Output = Result<T, E>>,
) -> Result<T, E> {
    let mut future = pin!(future);
    let mut blocked = false;
    let result = poll_fn(|cx| {
        ACTIVE.with_borrow_mut(|stack| {
            stack.push(Frame {
                connection,
                blocked,
            })
        });
        let _guard = PollGuard(&mut blocked);
        future.as_mut().poll(cx)
    })
    .await?;
    if blocked {
        return Err(Error::RollbackTransaction.into());
    }
    Ok(result)
}

// Arm before polling SQL so a dropped query cannot be mistaken for success.
// The address is compared only during the exclusive borrow, never dereferenced.
pub(crate) fn begin<C>(conn: &C) -> diesel::QueryResult<()> {
    let key = std::ptr::from_ref(conn).addr();
    ACTIVE.with_borrow_mut(|stack| {
        if let Some(frame) = stack.iter_mut().rev().find(|f| f.connection == key) {
            if frame.blocked {
                return Err(Error::RollbackTransaction);
            }
            frame.blocked = true;
        }
        Ok(())
    })
}

pub(crate) fn finish<C>(conn: &C) {
    let key = std::ptr::from_ref(conn).addr();
    ACTIVE.with_borrow_mut(|stack| {
        if let Some(frame) = stack.iter_mut().rev().find(|f| f.connection == key) {
            frame.blocked = false;
        }
    });
}
