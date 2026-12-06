async fn greet() -> &'static str {
    println!("greet body runs");
    "hello"
}

fn main() {
    let fut = greet(); // nothing printed: calling an async fn only builds the future
    println!("future created, not run yet");
    let out = run(fut);
    println!("got {out}");
}

fn run<F: std::future::Future>(fut: F) -> F::Output {
    // a no-op waker is enough for futures that never return Pending
    let mut cx = std::task::Context::from_waker(std::task::Waker::noop());
    let mut fut = std::pin::pin!(fut);
    match fut.as_mut().poll(&mut cx) {
        std::task::Poll::Ready(v) => v,
        std::task::Poll::Pending => unreachable!("this future never waits"),
    }
}
