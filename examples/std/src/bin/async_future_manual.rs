use std::future::Future;
use std::pin::Pin;
use std::sync::{Arc, Condvar, Mutex};
use std::task::{Context, Poll, Wake, Waker};

/// A future that is not ready the first two times it is polled.
struct CountDown {
    remaining: u32,
}

impl Future for CountDown {
    type Output = &'static str;

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        if self.remaining == 0 {
            return Poll::Ready("done");
        }
        println!("  poll: not ready, {} left", self.remaining);
        self.remaining -= 1;
        cx.waker().wake_by_ref(); // ask to be polled again; a real future would wake when I/O is ready
        Poll::Pending
    }
}

/// The smallest useful executor: poll, and sleep until woken.
struct Signal {
    woken: Mutex<bool>,
    cond: Condvar,
}

impl Wake for Signal {
    fn wake(self: Arc<Self>) {
        *self.woken.lock().unwrap() = true;
        self.cond.notify_one();
    }
}

fn block_on<F: Future>(fut: F) -> F::Output {
    let mut fut = std::pin::pin!(fut); // a future must not move once polled
    let signal = Arc::new(Signal { woken: Mutex::new(false), cond: Condvar::new() });
    let waker = Waker::from(Arc::clone(&signal));
    let mut cx = Context::from_waker(&waker);
    loop {
        if let Poll::Ready(out) = fut.as_mut().poll(&mut cx) {
            return out;
        }
        let mut woken = signal.woken.lock().unwrap();
        while !*woken {
            woken = signal.cond.wait(woken).unwrap(); // sleep until wake() is called
        }
        *woken = false;
    }
}

async fn two_steps() -> String {
    let a = CountDown { remaining: 2 }.await; // each .await is a point where the state machine can pause
    let b = CountDown { remaining: 1 }.await;
    format!("{a} and {b}")
}

fn main() {
    println!("result: {}", block_on(two_steps()));
    println!("size of the two_steps future: {} bytes", std::mem::size_of_val(&two_steps()));
}
