//! Save the frames of one good episode as PNG files, for the README demos.
//!
//! Run it through `scripts/record-demo.sh`. A random agent never climbs the
//! hill, so each environment gets a short hand-written rule.
use gymnasia::{
    core::{Env, Renderable},
    envs::classical_control::{cartpole::CartPoleEnv, mountain_car::MountainCarEnv},
    render::{renderer::RenderMode, RenderEnv},
};
use macroquad::prelude::*;

fn window_conf() -> Conf {
    Conf {
        window_title: "gymnasia demo".to_string(),
        window_width: 600,
        window_height: 400,
        window_resizable: false,
        high_dpi: true,
        sample_count: 4,
        ..Default::default()
    }
}

/// Run `policy` for up to `steps` steps and save every `stride`th frame.
async fn record<E>(
    env: E,
    dir: &str,
    steps: usize,
    stride: usize,
    policy: fn(&E::Observation) -> i64,
) where
    E: Env<Action = i64> + Renderable,
{
    std::fs::create_dir_all(dir).expect("create the frame folder");
    let mut env = RenderEnv::new(env, RenderMode::Human);
    let mut observation = env.reset(Some(7), Default::default());
    next_frame().await;
    for step in 0..steps {
        let result = env.step(policy(&observation));
        observation = result.observation;
        if step % stride == 0 {
            get_screen_data().export_png(&format!("{dir}/{:04}.png", step / stride));
        }
        next_frame().await;
        if result.terminated {
            break;
        }
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let out = std::env::args()
        .nth(1)
        .expect("usage: record_demo <folder>");

    // Push the cart toward the side that the pole falls to.
    record(
        CartPoleEnv::new(),
        &format!("{out}/cartpole"),
        300,
        2,
        |o| {
            let lean = 3.0 * *o.theta + 0.6 * *o.theta_dot + 0.05 * *o.x + 0.15 * *o.x_dot;
            i64::from(lean > 0.0)
        },
    )
    .await;

    // Push the way the car already moves, so each swing climbs higher.
    record(
        MountainCarEnv::new(),
        &format!("{out}/mountain-car"),
        200,
        1,
        |o| {
            if *o.velocity < 0.0 {
                0
            } else {
                2
            }
        },
    )
    .await;
}
