//! 条件付きデータフローのサンプル (juiz 0.6.0 から): 走った距離を積算し、一定の距離ごとに自己位置を直す。
//!
//! ```text
//! odometry_integrate (odometry0 の ContainerProcess、10 Hz) -> Pose2D?
//!     走った距離が interval を超えた周期だけ、今の推定位置 (hint) を返す。ほかの周期は None (値なし)
//!   --apply--> relocalize の hint     (relocalize は 2 Hz の EC で、run_on: updated なので hint が届いた周期だけ動く)
//! relocalize -> Pose2D
//!     衛星測位やカメラの代わりに、模擬的な世界から本当の位置を読んで返す
//!   --apply--> odometry_integrate の correction  (次の周期で推定位置を直す)
//! ```
//!
//! 本物のロボットの代わりに、このライブラリの中の模擬的な世界 (本当の位置) を使う。
//! odometry_integrate は世界の位置も同じ速度で動かすが、推定位置には向きの誤差 (drift) が乗るので、
//! 走るほど本当の位置からずれていき、relocalize が直す。
use std::sync::Mutex;

use juiz_sdk::prelude::*;

// types/geometry.jidl から build.rs が作った型。名前空間 examples.geometry がモジュール examples::geometry になる
include!(concat!(env!("OUT_DIR"), "/juiz_idl.rs"));
use examples::geometry::{Point2D, Pose2D, Twist2D};

/// 模擬的な世界: ロボットの本当の位置 (x [m], y [m], 向き [rad])
static TRUTH: Mutex<(f64, f64, f64)> = Mutex::new((0.0, 0.0, 0.0));

/// 推定位置の向きに毎秒乗る誤差 [rad/s] (オドメトリの誤差の代わり)
const DRIFT: f64 = 0.05;

fn moved(pose: &Pose2D, twist: &Twist2D, dt: f64, drift: f64) -> Pose2D {
    let distance = twist.linear * dt;
    Pose2D {
        position: Point2D {
            x: pose.position.x + distance * pose.theta.cos(),
            y: pose.position.y + distance * pose.theta.sin(),
        },
        theta: pose.theta + (twist.angular + drift) * dt,
        frame_id: pose.frame_id.clone(),
    }
}

/// オドメトリ: 推定位置と、前の hint から走った距離を持つ
#[repr(Rust)]
pub struct Odometry {
    pub pose: Pose2D,
    pub distance: f64,
    /// 前に使った補正。apply で届いた値は inlet に残るので、同じ補正を 2 度使わないように覚えておく
    pub last_correction: Option<Pose2D>,
}

#[juiz_component_container]
fn odometry() -> JuizResult<Box<Odometry>> {
    Ok(Box::new(Odometry {
        pose: Pose2D {
            position: Point2D { x: 0.0, y: 0.0 },
            theta: 0.0,
            frame_id: "map".to_owned(),
        },
        distance: 0.0,
        last_correction: None,
    }))
}

/// 速度 twist で dt 秒動いた位置を積算する。走った距離が interval を超えた周期だけ推定位置 (hint) を返し、
/// ほかの周期は None (値なし) を返す。戻り値が Pose2D? なので、None の周期は apply の先に何も送られない。
///
/// correction (Pose2D?) は relocalize からの補正。新しい補正が届いていたら、推定位置をそれで置き換える。
#[juiz_component_container_process(
    container_type = "odometry"
    description = "Integrates the twist. Returns a hint pose every interval meters, otherwise none."
    arguments = {
        default = "{\"twist\": {\"linear\": 0.5, \"angular\": 0.2}, \"dt\": 0.1, \"interval\": 1.0, \"correction\": null}"
    }
)]
fn odometry_integrate(
    container: &mut ContainerImpl<Odometry>,
    twist: Twist2D,
    dt: f64,
    interval: f64,
    correction: Option<Pose2D>,
) -> JuizResult<Option<Pose2D>> {
    if let Some(c) = correction {
        if container.last_correction.as_ref() != Some(&c) {
            println!(
                "odometry: corrected ({:.2}, {:.2}) -> ({:.2}, {:.2})",
                container.pose.position.x, container.pose.position.y, c.position.x, c.position.y
            );
            container.pose = c.clone();
            container.last_correction = Some(c);
        }
    }
    {
        let mut t = TRUTH.lock().unwrap_or_else(|e| e.into_inner());
        let truth = Pose2D {
            position: Point2D { x: t.0, y: t.1 },
            theta: t.2,
            frame_id: String::new(),
        };
        let next = moved(&truth, &twist, dt, 0.0);
        *t = (next.position.x, next.position.y, next.theta);
    }
    container.pose = moved(&container.pose, &twist, dt, DRIFT);
    container.distance += (twist.linear * dt).abs();
    if container.distance < interval {
        return Ok(None);
    }
    container.distance = 0.0;
    println!(
        "odometry: hint ({:.2}, {:.2})",
        container.pose.position.x, container.pose.position.y
    );
    Ok(Some(container.pose.clone()))
}

/// 自己位置を直す。衛星測位やカメラの代わりに、模擬的な世界から本当の位置を読んで返す。
/// 重い処理を想定しているので、odometry_integrate とは別の EC で動かし、hint が届いた周期だけ動く (run_on: updated)
#[juiz_component_process(
    description = "Relocalizes from the hint pose. Returns the true pose of the simulated world."
    arguments = {
        default = "{\"hint\": {}}"
    }
)]
fn relocalize(hint: Pose2D) -> JuizResult<Pose2D> {
    let t = *TRUTH.lock().unwrap_or_else(|e| e.into_inner());
    let fixed = Pose2D {
        position: Point2D { x: t.0, y: t.1 },
        theta: t.2,
        frame_id: hint.frame_id.clone(),
    };
    println!(
        "relocalize: hint ({:.2}, {:.2}) -> ({:.2}, {:.2})",
        hint.position.x, hint.position.y, fixed.position.x, fixed.position.y
    );
    Ok(fixed)
}

juiz_component_manifest!(
    component_name = "relocalization"
    containers = {
        odometry = [
            odometry_integrate
        ]
    }
    processes = [
        relocalize
    ]
);
