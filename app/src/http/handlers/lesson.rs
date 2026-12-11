use laravel::inertia::{self, Page, props};
use laravel::routing::Params;
use laravel::Result;
// use std::error::Error;

pub async fn check(Params(id): Params<u64>) -> Result<Page> {
    match id {
        1 => {
            // let text = "Результат урока 2";
            let volume: f32 = "7".parse().unwrap();
            let solution: f32  = "14".parse().unwrap();
            let litres_added: f32 = "9".parse().unwrap();

            let result: f32 = volume * solution / (volume + litres_added);

            Ok(
                inertia::render("Lesson", props! { lessonResult => format!("{:.1}", result) })
            )
        },
        2 => {
            let kg_need: f32 = 25.0;
            let water: f32 = 85.0;
            let water_need: f32 = 5.0;

            // x = 0.95 * 25 / 0.15
            let result: f32 = ((100.0 - water_need) / 100.0) * kg_need / ((100.0 - water) / 100.0);

            Ok(
                inertia::render("Lesson", props! { lessonResult => format!("{:.3}", result) })
            )
        },
        _ => Err(laravel::abort(404)),
    }
}