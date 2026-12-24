use std::pin::pin;
use std::task::{Context, Poll, Waker};

// What a future that never waits answers, without a runtime.
pub(crate) fn ready<F: Future>(future: F) -> F::Output {
    match pin!(future).poll(&mut Context::from_waker(Waker::noop())) {
        Poll::Ready(output) => output,
        Poll::Pending => panic!("the future waited"),
    }
}
