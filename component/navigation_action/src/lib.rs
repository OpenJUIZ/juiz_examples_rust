//! 接続の case のサンプル (juiz 0.7.0 から): 巡回するロボットが「次にすること」を返し、接続が流し先を選ぶ。
//!
//! ```text
//! patrol_step (patrol0 の ContainerProcess、10 Hz) -> Action? (= union { null, Relocalize, Hold })
//!     1 m 走るごとに Relocalize、模擬的な障害物が前にいる周期は Hold、ほかの周期は null (値なし)
//!   --push, case: examples.navigation.Relocalize--> relocalize_action の hint  (Relocalize のときだけ動く)
//!   --push, case: examples.navigation.Hold      --> hold_action の hold        (Hold のときだけ動く)
//! ```
//!
//! patrol_step はどの種類の結果かを値で返すだけで、どこを動かすかは接続の case が決める。
//! case の接続には包みを外した中身 (Relocalize や Hold のレコード) が届く。
use juiz_sdk::prelude::*;

// types/navigation.jidl から build.rs が作った型。名前空間 examples.navigation がモジュール examples::navigation になる。
// union Action は enum Action { Relocalize(Relocalize), Hold(Hold) } になり、null を含むので戻り値は Option<Action>
include!(concat!(env!("OUT_DIR"), "/juiz_idl.rs"));
use examples::geometry::{Point2D, Pose2D, Twist2D};
use examples::navigation::{Action, Hold, Relocalize};

/// 模擬的な障害物が前を横切る間隔 (周期の数)
const OBSTACLE_EVERY: u64 = 30;

/// 巡回するロボット: 推定位置と、前の Relocalize から走った距離と、周期の数を持つ
#[repr(Rust)]
pub struct Patrol {
    pub pose: Pose2D,
    pub distance: f64,
    pub step: u64,
}

#[juiz_component_container]
fn patrol() -> JuizResult<Box<Patrol>> {
    Ok(Box::new(Patrol {
        pose: Pose2D {
            position: Point2D { x: 0.0, y: 0.0 },
            theta: 0.0,
            frame_id: "map".to_owned(),
        },
        distance: 0.0,
        step: 0,
    }))
}

/// 1 周期ぶん進み、次にすることを返す。
/// 障害物が前にいる周期は止まって Hold、1 m 走るごとに Relocalize、ほかの周期は None (値なし)。
#[juiz_component_container_process(
    container_type = "patrol"
    description = "Moves one cycle and returns the next action: Relocalize every interval meters, Hold when blocked, otherwise none."
    arguments = {
        default = "{\"twist\": {\"linear\": 0.5, \"angular\": 0.2}, \"dt\": 0.1, \"interval\": 1.0}"
    }
)]
fn patrol_step(
    container: &mut ContainerImpl<Patrol>,
    twist: Twist2D,
    dt: f64,
    interval: f64,
) -> JuizResult<Option<Action>> {
    container.step += 1;
    if container.step % OBSTACLE_EVERY == 0 {
        println!("patrol: blocked at step {}", container.step);
        return Ok(Some(Action::Hold(Hold {
            reason: format!("obstacle ahead (step {})", container.step),
        })));
    }
    let d = twist.linear * dt;
    let p = &mut container.pose;
    p.position.x += d * p.theta.cos();
    p.position.y += d * p.theta.sin();
    p.theta += twist.angular * dt;
    container.distance += d.abs();
    if container.distance < interval {
        return Ok(None);
    }
    container.distance = 0.0;
    println!(
        "patrol: relocalize at ({:.2}, {:.2})",
        container.pose.position.x, container.pose.position.y
    );
    Ok(Some(Action::Relocalize(Relocalize {
        hint: container.pose.clone(),
    })))
}

/// Relocalize のときだけ動く (case: examples.navigation.Relocalize の接続の先)。
/// 引数は union ではなく、包みを外した Relocalize のレコード
#[juiz_component_process(
    description = "Runs only for the Relocalize branch. Receives the Relocalize record."
    arguments = {
        default = "{\"hint\": {\"hint\": {}}}"
    }
)]
fn relocalize_action(hint: Relocalize) -> JuizResult<String> {
    let message = format!(
        "relocalize_action: hint ({:.2}, {:.2})",
        hint.hint.position.x, hint.hint.position.y
    );
    println!("{message}");
    Ok(message)
}

/// Hold のときだけ動く (case: examples.navigation.Hold の接続の先)
#[juiz_component_process(
    description = "Runs only for the Hold branch. Receives the Hold record."
    arguments = {
        default = "{\"hold\": {}}"
    }
)]
fn hold_action(hold: Hold) -> JuizResult<String> {
    let message = format!("hold_action: {}", hold.reason);
    println!("{message}");
    Ok(message)
}

juiz_component_manifest!(
    component_name = "navigation_action"
    containers = {
        patrol = [
            patrol_step
        ]
    }
    processes = [
        relocalize_action,
        hold_action
    ]
);
