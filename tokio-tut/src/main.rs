#[tokio::main]
async fn main() {
    let racer01 = F1Racer::new();
    let mut racer02 = F1Racer::new();

    racer02.name = "Lewis Hamilton".to_string();
    racer02.lap_times.pop();
    racer02.lap_times.push(57);

    let handle01 = tokio::task::spawn(racer01);
    let handle02 = tokio::task::spawn(racer02);

    let (result01, result02) = tokio::join!(handle01, handle02);

    if let Ok(lap) = result01 {
        println!("Best lap time for 01 was: {}", lap);
    }

    if let Ok(lap) = result02 {
        println!("Best lap time for 02 was: {}", lap);
    }
}

struct F1Racer {
    name: String,
    completed_laps: u8,
    laps: u8,
    best_lap_time: u8,
    lap_times: Vec<u8>,
}

impl F1Racer {
    fn new() -> F1Racer {
        F1Racer {
            name: "Max Verstappen".to_string(),
            laps: 5,
            completed_laps: 0,
            best_lap_time: 255,
            lap_times: vec![87, 64, 126, 95, 76],
        }
    }

    fn do_lap(&mut self) {
        println!("{} is doing a new lap...", self.name);
        let lap_time = self.lap_times.pop();

        if let Some(i) = lap_time
            && i < self.best_lap_time
        {
            self.best_lap_time = i;
        }

        self.completed_laps += 1;
    }
}

impl std::future::Future for F1Racer {
    type Output = u8;

    fn poll(
        self: std::pin::Pin<&mut Self>,
        cx: &mut std::task::Context<'_>,
    ) -> std::task::Poll<Self::Output> {
        println!("Thread assigned is: {:?}", std::thread::current().id());

        if self.completed_laps < self.laps {
            self.get_mut().do_lap();
            cx.waker().wake_by_ref();
            return std::task::Poll::Pending;
        }

        println!("{} has completed all laps!", self.name);
        std::task::Poll::Ready(self.best_lap_time)
    }
}
