use std::time::Duration;

use xilem::core::fork;
use xilem::view::{button, flex, label, task};
use xilem::winit::error::EventLoopError;
use xilem::{EventLoop, WidgetView, WindowOptions, Xilem, tokio};

#[derive(Default)]
struct Counter {
    num: i32,
}

fn app_logic(data: &mut Counter) -> impl WidgetView<Counter> + use<> {
    let view = flex((
        label(format!("{}", data.num)),
        button("increment", |data: &mut Counter| data.num += 1),
    ));
    fork(
        view,
        task(
            |proxy| async move {
                let mut interval = tokio::time::interval(Duration::from_secs(1));
                loop {
                    println!("calling proxy");
                    interval.tick().await;
                    let Ok(()) = proxy.message(()) else {
                        break;
                    };
                }
                // proxy.message(());
            },
            |data: &mut Counter, ()| {
                println!("calling adding");
                data.num += 1;
            },
        ),
    )
}

fn main() -> Result<(), EventLoopError> {
    let mut counter = Counter::default();
    let app = Xilem::new_simple(counter, app_logic, WindowOptions::new("Counter app"));
    app.run_in(EventLoop::with_user_event())?;
    Ok(())
}
