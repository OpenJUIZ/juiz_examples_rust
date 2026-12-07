# juiz_examples_rust

ロボット・IoT 向けミドルウェア [juiz](https://github.com/sugarsweetrobotics/juiz) の Rust 版サンプル集です。
juiz 本体は crates.io で公開されている版 ([juiz_sdk](https://crates.io/crates/juiz_sdk) / [juiz_app](https://crates.io/crates/juiz_app) 0.11.0) を使うので、juiz のソースを手元に置かずにビルドして試せます。

> **自分の部品を新しく作り始めるときは**、サンプルを写す代わりに `juiz pkg create my_robot -b rust` で雛形を作れます (juiz 0.2.6 から)。ビルド・起動・呼び出し・`.juizapp` での配布までそのまま通る形で、SDK の版も `juiz` コマンドと同じ版で書かれます。詳しくは公式サイトの [雛形から始める (juiz pkg)](https://openjuiz.github.io/ja/guides/pkg/) を見てください。
>
> juiz 0.3.5 からは、雛形と一緒に型の設計文書 `juizdesign.yaml` もできます。先に設計文書を書いて `juiz pkg design check` で確かめてから、`juiz pkg create -d juizdesign.yaml -b rust` で雛形を作ることもできます。詳しくは [設計文書 (juizdesign.yaml)](https://openjuiz.github.io/ja/guides/pkg/#設計文書juizdesignyaml) を見てください。

## 必要なもの

- Rust (stable)。インストールは https://rustup.rs/ を参照してください。
- Linux または macOS

## 1. juiz コマンドをインストールする

```sh
cargo install juiz_app
```

`juiz` コマンドが `~/.cargo/bin` に入ります。

## 2. サンプルをビルドする

```sh
git clone https://github.com/sugarsweetrobotics/juiz_examples_rust.git
cd juiz_examples_rust
cargo build
```

各サンプルは共有ライブラリ (`target/debug/lib*.so`、macOS では `*.dylib`) としてビルドされ、juiz がプラグインとして読み込みます。
設定ファイル (`*.conf`) は `./target/debug` からプラグインを探すので、**リポジトリのルートで** `juiz` を実行してください。

## 3. 動かしてみる

### Process: increment_process

引数に 1 を足して返すだけの Process です。

```sh
juiz -f increment_process.conf -d
```

`-d` を付けると HTTP ブローカー (8000 番ポート) を立ち上げて待機します (Ctrl+C で終了)。
別のターミナルから呼び出せます。

```sh
juiz process list
juiz process call "http://127.0.0.1:8000/process/increment0::increment_process" '{"arg1": 3}' -p
# => CapsulePtr((value:Value(4), option: []))
```

Swagger UI は http://127.0.0.1:8000/docs/ で開けます。API の定義 (OpenAPI) は http://127.0.0.1:8000/api-docs/openapi.json で取得できます。

`decrement_process.conf` も同じ使い方です (1 を引く Process)。

### Process の接続: talker / listener

`talker` の出力を `listener` の引数に Push 接続し、実行コンテキスト (main_loop_ec) で 1Hz で `talker` を動かします。

```sh
juiz -f talker_listener.conf -d
# talker: Hello World
# listener: Hello World
# ...
```

### Container: example_container

状態 (整数値) を持つ Container と、それを操作する ContainerProcess (`example_container_increment`、`example_container_get`) のサンプルです。

```sh
juiz -f example_container.conf -d
```

別のターミナルから呼び出すたびに値が増えていきます。

```sh
juiz container-process call "http://127.0.0.1:8000/container_process/increment0::example_container_increment:container0" '{"arg1": 5}' -p
# => CapsulePtr((value:Value(5), option: []))
```

### Component: example_component

1 つのライブラリに Process・Container・ContainerProcess をまとめて入れる Component のサンプルです。

```sh
juiz -f example_component.conf -d
juiz process call "http://127.0.0.1:8000/process/proc0::example_component_increment" '{"arg1": 1}' -p
# => CapsulePtr((value:Value(2), option: []))
juiz container-process call "http://127.0.0.1:8000/container_process/add0::example_component_container_add:container0" '{"arg1": 5}' -p
# => CapsulePtr((value:Value(105), option: []))
```

### ネームスペース: 同じ構成を並べて動かす

ネームスペースを使うと、同じ名前の Process を 1 つの System に並べて置けます。ID はクラスの後ろ・名前の前にネームスペースが入った `http://127.0.0.1:8000/process/robot1/talker0::talker` の形になります。

#### 1 つの設定ファイルで 2 台分を置く: namespace.conf

`talker0` と `listener0` を `robot1` と `robot2` の 2 つのネームスペースに置き、Topic `chatter` でつなぎます。Topic 名もネームスペースの中で解決される (`robot1/chatter` と `robot2/chatter`) ので、それぞれの `listener0` には同じネームスペースの `talker0` の出力だけが届きます。

```sh
juiz -f namespace.conf -d
# talker: Hello from robot1
# listener: Hello from robot1
# talker: Hello from robot2
# listener: Hello from robot2
# ...
```

別のターミナルから、ネームスペースの列つきで一覧を出したり、ネームスペース付きの ID で呼び出したりできます。

```sh
juiz process list --long
# NAMESPACE  NAME       TYPE      ID
# /robot1    talker0    talker    http://127.0.0.1:8000/process/robot1/talker0::talker
# ...
juiz process call "http://127.0.0.1:8000/process/robot1/talker0::talker" '{"message": "Hi"}' -p
# => CapsulePtr((value:Value("Hi"), option: []))
```

設定ファイルでは各要素に `namespace` を書きます (`/` で始めるとルートからの絶対指定)。トップレベルに `namespace` を書くと、全体の既定のネームスペースになります。

#### 同じ設定ファイルを 2 つ起動する: --namespace

`--namespace` を付けると、設定ファイルの既定のネームスペースを置き換えて起動できます。2 つのターミナルで次のように起動すると、2 つ目は 1 つ目のサブシステムになり (8001 番ポートで待ち受け)、1 つの System として扱えます。

```sh
juiz -f increment_process.conf --namespace robot1 -d
```

```sh
juiz -f increment_process.conf --namespace robot2 -d
```

```sh
juiz process list --namespace robot2
# => ["http://127.0.0.1:8001/process/robot2/increment0::increment_process"]
juiz process call "http://127.0.0.1:8000/process/robot1/increment0::increment_process" '{"arg1": 1}' -p
# => CapsulePtr((value:Value(2), option: []))
juiz process call "http://127.0.0.1:8001/process/robot2/increment0::increment_process" '{"arg1": 10}' -p
# => CapsulePtr((value:Value(11), option: []))
```

### Composition: 複数の Process を 1 つにまとめる

Composition を使うと、既にある Process / ContainerProcess を、関数を書き換えずに式の木として組み合わせ、1 つの Process の型 (Composite) にできます。設定ファイルの `composites:` に定義を書きます。子の Process のインスタンスは作らず、接続 (connections) も使いません。

#### Container を含まない例: composite.conf

```text
inc_twice(arg1) = increment_process(increment_process(arg1))
plus_one(x)     = decrement_process(inc_twice(x))
```

```yaml
composites:
  - type_name: inc_twice
    body:
      process: increment_process
      args:
        arg1: { process: increment_process }   # 書かなかった内側の arg1 は、元の名前のまま公開される
  - type_name: plus_one
    body:
      process: decrement_process
      args:
        arg1:
          process: inc_twice                     # 先に定義した Composite も子に使える
          args:
            arg1: { expose: x }                  # 公開する引数の名前を x に変える
processes:
  - { type_name: inc_twice, name: inc_twice0, trace: true }
  - { type_name: plus_one, name: plus_one0 }
```

```sh
RUST_LOG=info juiz -f composite.conf -d
```

```sh
juiz process call "http://127.0.0.1:8000/process/inc_twice0::inc_twice" '{"arg1": 3}' -p
# => CapsulePtr((value:Value(5), option: []))
juiz process call "http://127.0.0.1:8000/process/plus_one0::plus_one" '{"x": 3}' -p
# => CapsulePtr((value:Value(4), option: []))
juiz process list --long
# NAMESPACE  NAME        TYPE       ID
# /          plus_one0   plus_one   http://127.0.0.1:8000/process/plus_one0::plus_one
#     decrement_process
#     └─ arg1: inc_twice
#        └─ arg1 = $x
# ...
```

`trace: true` を付けた `inc_twice0` は、呼ばれるたびに各段の戻り値をログに出します (`RUST_LOG=info` のとき)。

```text
INFO ... Composite(inc_twice) body.arg1 (increment_process) -> 4
INFO ... Composite(inc_twice) body (increment_process) -> 5
```

#### 制御ループの例: control_loop.conf

「センサを読む → 制御則 → モータに出す」を 1 つの CompositeContainerProcess にまとめ、実行コンテキスト (main_loop_ec、20Hz) に bind します。3 段が毎周期この順番で 1 回ずつ実行されるので、接続で組むときのように段の間の順番やタイミングを気にする必要がありません。

部品は `component/example_control` にあります。本物のハードウェアの代わりに、ダミーのセンサ (`dummy_sensor`) とモータ (`dummy_motor`) を使います。2 つは同じライブラリの中の模擬的な世界 (ロボットの位置) を共有していて、モータを動かすとセンサで読める位置が変わります。

```text
follow_target(cc{sensor, motor}, target)
  = dummy_motor_drive(cc.motor,
        velocity = p_control(measured = dummy_sensor_read(cc.sensor), target, gain = 2.0))
```

ContainerProcess を含む Composite は、使う Container を「スロット」(`containers:` の `sensor`、`motor`) として宣言します。インスタンスを作るときは、`composite_containers:` で CompositeContainer を作り、スロットに既存の Container をつなぎます。

```yaml
composites:
  - type_name: follow_target
    containers: { sensor: dummy_sensor, motor: dummy_motor }   # スロット名 → Container の型
    body:
      process: dummy_motor_drive
      container: motor
      args:
        velocity:
          process: p_control
          args:
            measured: { process: dummy_sensor_read, container: sensor }
            gain: { const: 2.0 }                 # 定数で固定し、公開しない
containers:
  - { type_name: dummy_sensor, name: sensor0 }
  - { type_name: dummy_motor, name: motor0, dt: 0.05 }
composite_containers:
  - name: robot0
    slots: { sensor: sensor0, motor: motor0 }    # スロット → 既存の Container
    processes:
      - { type_name: follow_target, name: follow0 }
ecs:
  - name: ec0
    type_name: main_loop_ec
    rate: 20.0
    bind:
      # ContainerProcess は Container の名前 (container_name) も書く
      - { name: follow0, type_name: follow_target, container_name: robot0 }
    auto_start: true
```

```sh
juiz -f control_loop.conf -d
# dummy_motor: velocity=2.000 position=0.100
# dummy_motor: velocity=1.800 position=0.190
# ...
# dummy_motor: velocity=0.001 position=1.000
```

位置が目標 (`target` の既定値 1.0) に近づいていきます。中身は `--long` で確かめられます。

```sh
juiz container-process list --long
# NAMESPACE  NAME     TYPE                  ID
# /          follow0  follow_target:robot0  http://127.0.0.1:8000/container_process/follow0::follow_target:robot0
#     dummy_motor_drive [motor: dummy_motor]
#     └─ velocity: p_control
#        ├─ gain = 2.0
#        ├─ measured: dummy_sensor_read [sensor: dummy_sensor]
#        └─ target = $target
juiz container list --long
# /          robot0   composite_container  http://127.0.0.1:8000/container/robot0::composite_container
#     motor -> core://core/container/motor0::dummy_motor
#     sensor -> core://core/container/sensor0::dummy_sensor
# ...
```

EC に ContainerProcess を bind するときは、`container_name` (CompositeContainer の名前) も書きます。

### データ型: 言語をまたいで同じ型を使う

Process の引数と戻り値に型を付けられます。型は IDL (JIDL) で書き、`juiz idl` (と Rust では build.rs の `juiz_idl`) で各言語の型を作ります。
このリポジトリの [types/geometry.jidl](types/geometry.jidl) は、Rust・[Python](https://github.com/OpenJUIZ/juiz_examples_python)・[C++](https://github.com/OpenJUIZ/juiz_examples_cpp)・[Haskell](https://github.com/OpenJUIZ/juiz_examples_haskell) の 4 つのサンプルリポジトリで同じ中身にしてあり、どの言語で作っても型の指紋 (`@sha256:…`) が同じになります。指紋が同じ型どうしは、言語が違ってもそのままつながります。

```text
namespace examples.geometry;

record Point2D { double x = 0.0; double y = 0.0; }
record Pose2D  { Point2D position = {"x": 0.0, "y": 0.0}; double theta = 0.0; string frame_id = "map"; }
record Twist2D { double linear = 0.0; double angular = 0.0; }
```

> データ型は juiz 0.0.23 から使えます。juiz コマンドと、Python の Process が使う pyjuiz は 0.0.23 以降を入れてください。
>
> ```sh
> cargo install juiz_app --version 0.11.0 --locked
> pip install pyjuiz==0.11.0
> ```

Rust の Process [process/pose_move](process/pose_move/src/lib.rs) は、`build.rs` で types/geometry.jidl から作った型をそのまま引数と戻り値に使います。

```rust
// build.rs
fn main() {
    juiz_idl::build::compile(&["../../types/geometry.jidl"]).unwrap();
}
```

```rust
include!(concat!(env!("OUT_DIR"), "/juiz_idl.rs"));
use examples::geometry::{Point2D, Pose2D, Twist2D};

#[juiz_process(arguments = { default = "{\"pose\": {}, \"twist\": {}, \"dt\": 1.0}" })]
fn pose_move(pose: Pose2D, twist: Twist2D, dt: f64) -> JuizResult<Pose2D> { … }
```

#### Rust と Python をつなぐ: typed_pose.conf

Python の Process ([python/](python/)) が出した `Twist2D` を Rust の `pose_move` が受け取り、`pose_move` が出した `Pose2D` を Python の Process が受け取ります。Python の Process には pyjuiz が要ります (`pip install pyjuiz`)。

```text
twist0 (Python, Twist2D) --Pull--> move0 (Rust, pose_move) --Push--> print0 (Python, Pose2D を表示)
```

先に Python の型を `gen/` に作ってから起動します (設定ファイルの `option.pythonpath` で `gen/` を読みます)。

```sh
juiz idl -g python -o gen types/geometry.jidl
juiz -f typed_pose.conf -d
```

別のターミナルから `move0` を実行 (execute) すると、`twist0` から速度を取ってきて動き、結果を `print0` に送ります。

```sh
curl -X PATCH "http://127.0.0.1:8000/api/process/execute?identifier=core://core/process/move0::pose_move" -H "Content-Type: application/json" -d '{}'
# => {"frame_id":"map","position":{"x":0.5,"y":0.0},"theta":0.0}
```

```text
pose_move: (0.00, 0.00, 0.00) -> (0.50, 0.00, 0.00)
pose_print_python receives Pose2D(x=0.50, y=0.00, theta=0.00, frame_id=map)
```

型付きの引数も、CLI や curl からは今までどおり辞書で渡せます。書かなかったフィールドは既定値になります。

```sh
juiz process call "http://127.0.0.1:8000/process/move0::pose_move" '{"pose": {"position": {"x": 1.0, "y": 2.0}}, "twist": {"linear": 1.0}, "dt": 2.0}' -p
# => CapsulePtr((value:Value({"frame_id":"map","position":{"x":3.0,"y":2.0},"theta":0.0}), option: []))
```

読み込んだ型は `juiz type` で見られます。Rust と Python の型の指紋が同じなので、1 つの型として登録されています。

```sh
juiz type list
# => ["examples.geometry.Point2D@sha256:5649ab39…","examples.geometry.Pose2D@sha256:123b8c15…","examples.geometry.Twist2D@sha256:115b9e0f…"]
juiz type show examples.geometry.Twist2D
# // examples.geometry.Twist2D@sha256:115b9e0f…
# // used by: pose_move, twist_python
# namespace examples.geometry;
# ...
```

#### 型が合わないとつながらない: typed_mismatch.conf

`twist0` の `Twist2D` を `move0` の引数 `pose` (`Pose2D`) につなごうとする設定ファイルです。juiz は接続を作らず、エラーで終わります。

```sh
juiz -f typed_mismatch.conf -d
# Error:setup_objects() failed in setup in system.rs
# ...
#     2: Type examples.geometry.Twist2D@sha256:115b9e0f… cannot be read as examples.geometry.Pose2D@sha256:123b8c15… at 'Pose2D': record name examples.geometry.Twist2D does not match examples.geometry.Pose2D (add an alias to read it)
```

### Transformations: 部品の位置関係を木にする

ロボットの部品 (台車・雲台・カメラ) を Container にし、部品同士のつながり (Transform) と基点 (Anchor) を設定ファイルに書くと、juiz が各部品の位置姿勢 (ContainerPose) を計算します。

> juiz 0.2.0 から使える機能です。

`transformations.conf` の木は次のとおりです。`map` と `odom` は juiz に組み込みの Anchor で、プラグインは要りません。

```text
map (PeriodicExecutionAnchor, 10 Hz)      … 10 Hz で木をたどって位置姿勢を計算し直す
└─ odom (StaticAnchor)                    … 書き込みがあったときだけ計算し直す。map から (1, 2, 0) ずれている
   └─ base0 (台車 mobile_base)             … move0 がオドメトリを set_pose で書く
      └─ pantilt0 (雲台 pantilt)           … 台車の (0.1, 0, 0.3) に付く。pan0 がパン角を書く
         └─ camera0 (カメラ camera)        … 雲台の (0.05, 0, 0.02) に付く。Transform だけ
```

部品は `component/mobile_robot` の 1 つの Component です。ContainerProcess の中では `c.pose("map")` で読み、`c.set_pose("odom", pose)` で書きます。`set_pose` は親 → 自分の Transform を書き換えるので、子の雲台・カメラも一緒に動きます。

```rust
use juiz_sdk::geometry::{Pose, Quaternion, Vector3};

#[juiz_component_container_process(container_type = "mobile_base" arguments = {
    default = { vx = 0.0 omega = 0.0 dt = 1.0 reference = "odom" }
})]
fn mobile_base_move(c: &mut ContainerImpl<MobileBase>, vx: f64, omega: f64, dt: f64, reference: String) -> JuizResult<Capsule> {
    c.x += vx * c.theta.cos() * dt;
    c.y += vx * c.theta.sin() * dt;
    c.theta += omega * dt;
    let pose = Pose::new(Vector3::new(c.x, c.y, 0.0), Quaternion::from_rpy(0.0, 0.0, c.theta));
    Ok(c.set_pose(&reference, pose)?.into())
}
```

また `pose_listeners:` で、台車の位置姿勢が書かれたら Process `print0` (`pose_print`) を呼ぶ Pose 通知を登録しています。

```sh
juiz -f transformations.conf -d
```

別の端末で台車を動かし、雲台を 90 度回します。

```sh
juiz container-process call "http://127.0.0.1:8000/container_process/move0::mobile_base_move:base0" '{"vx": 1.0, "dt": 1.0}' -p
# => CapsulePtr((value:Value({"header":{"frame_id":"odom",...},"pose":{"orientation":{...},"position":{"x":1.0,"y":0.0,"z":0.0}}}), option: []))
juiz container-process call "http://127.0.0.1:8000/container_process/pan0::pantilt_set_pan:pantilt0" '{"pan": 1.5707963267948966}' -p
```

1 つ目の呼び出しで、juiz を起動した端末に Pose 通知の出力が出ます。

```text
pose_print: x=1.00 y=0.00 yaw=0.0deg (from odom)
```

カメラの位置姿勢を読みます。雲台が回ったので、カメラは台車の左 (y = 0.05) に来ています。`map` から見ると `map` → `odom` のずれ (1, 2, 0) が足されます。

```sh
juiz container pose camera0 --reference odom
# => position: x=1.1, y=0.05, z=0.32 (JSON の PoseStamped)
juiz container pose camera0 --reference map
# => position: x=2.1, y=2.05, z=0.32
juiz container-process call "http://127.0.0.1:8000/container_process/camera_pose0::camera_pose:camera0" '{"reference": "map"}' -p
juiz anchor tree map
# map  position (0, 0, 0)  orientation (0, 0, 0, 1)
# └─ odom  position (1, 2, 0)  orientation (0, 0, 0, 1)
#    └─ base0  position (2, 2, 0)  orientation (0, 0, 0, 1)
#       └─ pantilt0  position (2.1, 2, 0.3)  orientation (0, 0, 0.7071067811865475, 0.7071067811865476)
#          └─ camera0  position (2.1, 2.05, 0.32)  orientation (0, 0, 0.7071067811865475, 0.7071067811865476)
```

`map` は Periodic なので、書き込みの直後に読むと最大 1 周期 (0.1 秒) 古い値が返ります。`odom` は Static なので、`set_pose` が戻った時点で新しい値になっています。
管理画面 (`http://127.0.0.1:8000/ui`) の「変換木」でも木と位置姿勢を見られます。

#### 読むだけの ContainerProcess: readonly

カメラの `camera_pose` は位置姿勢を読むだけなので、readonly の ContainerProcess にしています。Container を `&mut ContainerImpl` ではなく `&ContainerImpl` で受け取ると、マクロが readonly にします。

```rust
#[juiz_component_container_process(container_type = "camera" arguments = {
    default = { reference = "map" }
})]
fn camera_pose(c: &ContainerImpl<Camera>, reference: String) -> JuizResult<Capsule> {
    Ok(c.pose(&reference)?.into())
}
```

juiz は readonly の ContainerProcess を Container の読み出しロックで呼ぶので、同じ Container の readonly 同士は並行に走ります (readonly でないものとは順番に走ります)。readonly の中では `set_pose` を呼べません。
readonly かどうかは ContainerProcess の情報 (HTTP の API) に出ます。

```sh
curl "http://127.0.0.1:8000/api/container_process/profile?identifier=core://core/container_process/camera_pose0::camera_pose:camera0"
# => {..."readonly":true,...}
```

`juiz container-process info` でも、ContainerProcess の行の下に `readonly` と出ます。

> juiz 0.2.2 から使える機能です。

#### 3D モデル: 部品の形を付ける

Container に 3D モデルのファイルを付けると、管理画面の「3D」で木を立体で見られます (OpenJUIZ/juiz#385)。設定ファイルの Container に `model:` を書くだけで、プラグインのコードは変えません。

> juiz 0.2.9 から使える機能です。

`transformations.conf` (と `transformations_map.conf`・`transformations_robot.conf`) では、形式をひととおり使っています。

| Container | ファイル | 形式 | 書き方の例 |
|---|---|---|---|
| `map` (床) | `models/floor.glb` | glTF (.glb) | glTF は Y 上なので、juiz が x 軸まわりに +90° 回して Z 上にそろえる (`up_axis` は書かない) |
| `base0` (台車) | `models/mobile_base.glb` | glTF (.glb) | 前 (+x) に黄色の三角の印 |
| `pantilt0` (雲台) | `models/pantilt.sdf` | SDF (手書き) | 円柱と箱を `<pose>` で並べる。`<material>` の無い台座は `color` で塗る |
| `camera0` (カメラ) | `models/camera.stl` | STL | mm で作ったものなので `scale: 0.001`。原点が背面なので `origin` で 15 mm 後ろにずらす |

```yaml
  - type_name: camera
    name: camera0
    model:
      path: models/camera.stl          # 設定ファイルからの相対パス
      scale: 0.001                     # mm → m
      origin:                          # Container の座標から見たモデルの位置
        translation: {x: -0.015, y: 0.0, z: 0.0}
      color: "#e0e0e0"                 # 色を持たない形式の表示色
```

.glb と .stl は `scripts/make_models.py` が箱と円柱から作ったものです (Python の標準ライブラリだけで動きます。`python3 scripts/make_models.py` で作り直せます)。座標は juiz と同じメートル・x 前・y 左・z 上です。

起動して、モデルの情報と中身を取り出せます。

```sh
juiz -f transformations.conf -d
juiz container list --long
# base0 の行の下に  model: glb 24.2 KiB (mobile_base.glb)
juiz container model camera0 --info
# => {"file_name": "camera.stl", "format": "stl", "scale": 0.001, ...}
juiz container model base0 -o .
# => wrote: ./mobile_base.glb (24760 bytes, glb)
juiz model check models/pantilt.sdf      # System を起動せずにファイルを確かめる
```

管理画面 (`http://127.0.0.1:8000/ui`) の中央の「3D」を押し、右上で Anchor (`map` や `odom`) を選ぶと、台車・雲台・カメラが位置姿勢のとおりに置かれます。台車を動かしたり雲台を回したりすると、表示も追いかけます。System をまたぐ版では、ロボットの System の管理画面で `map(写し)` を選ぶと、地図の System にある床のモデルも一緒に出ます。

#### System をまたぐ: transformations_map.conf と transformations_robot.conf

上の木を、地図の System とロボットの System の 2 つに分けた版です。地図 (`map`) を持つ System と、台車・雲台・カメラを持つ System を別のプロセスで動かし、ロボットの System から `map` を基準に読めます。

> juiz 0.2.1 から使える機能です。

```text
地図の System (transformations_map.conf、ポート 8000)
map (PeriodicExecutionAnchor, 10 Hz)
 ┊  map → odom の Transform はロボットの System が持ち、map の位置を取りに来る (写し)
ロボットの System (transformations_robot.conf、ポート 8001)
└─ odom (StaticAnchor) → base0 (台車) → pantilt0 (雲台) → camera0 (カメラ)
```

`map → odom` の Transform は、子の `odom` を持つロボットの System の設定ファイルに書きます。始点は地図の System の `map` をブローカー付きの ID で書き、取りに行く頻度 `rate` (Hz) と、つながらないときに写しを消すまでの `timeout` (秒) を付けます。地図の System の設定ファイルには `map` を置くだけです。

```yaml
# transformations_robot.conf (抜粋)
transforms:
  - source: http://127.0.0.1:8000/container/map::periodic_anchor
    destination: odom
    translation: {x: 1.0, y: 2.0, z: 0.0}
    rate: 10.0
    timeout: 3.0
```

2 つの端末で、地図の System、ロボットの System の順に起動します (逆の順でも、地図の System が起動した時点で取り込みが始まります)。

```sh
juiz -f transformations_map.conf -d
juiz -f transformations_robot.conf -d
```

別の端末で、上と同じく台車を動かし雲台を回します (ロボットの System はポート 8001)。

```sh
juiz container-process call "http://127.0.0.1:8001/container_process/move0::mobile_base_move:base0" '{"vx": 1.0, "dt": 1.0}' -p
juiz container-process call "http://127.0.0.1:8001/container_process/pan0::pantilt_set_pan:pantilt0" '{"pan": 1.5707963267948966}' -p
```

ロボットの System には `map` がありませんが、名前 `map` は地図の System の `map` の写しに解決します。基準 (`frame_id`) は写しの ID です。

```sh
juiz -s http://127.0.0.1:8001 container pose camera0 --reference map
# => position: x=2.1, y=2.05, z=0.32、frame_id: http://127.0.0.1:8000/container/map::periodic_anchor
juiz -s http://127.0.0.1:8001 transform list --long
# http://127.0.0.1:8000/container/map::periodic_anchor -> core://core/container/odom::static_anchor  translation (1, 2, 0)  rotation (0, 0, 0, 1)  (remote: ok)
# ...
juiz -s http://127.0.0.1:8001 anchor tree map
# map  position (0, 0, 0)  orientation (0, 0, 0, 1)
# └─ odom  position (1, 2, 0)  orientation (0, 0, 0, 1)
#    └─ ...
```

地図の System からも、ロボットの System の Container を ID で指定すれば `map` から見て読めます (ロボットの System に回ります)。地図の System の木にはロボットの部品は入らず、`map` に「取りに来ている System がある」印だけが付きます。

```sh
juiz container pose "http://127.0.0.1:8001/container/camera0::camera" --reference map
# => position: x=2.1, y=2.05, z=0.32、frame_id: map
juiz container list --long
# /          map   periodic_anchor  http://127.0.0.1:8000/container/map::periodic_anchor
#     anchor: periodic (10 Hz)
#     remote child: <ロボットの System の UUID> -> core://core/container/odom::static_anchor
```

地図の System を止めると、ロボットの System は `timeout` (3 秒) の後に写しを消し、`transform list --long` が `(remote: lost)` になります。`map` を基準に読むと「つながらない」エラーになりますが、`odom` を基準にした読み書きはそのまま続けられます。地図の System を起動し直すと、自動で写しが戻ります。
管理画面 (`http://127.0.0.1:8001/ui`) の「変換木」では、写しが破線と「写し」の印で表示されます。

### 条件付きデータフロー: 走った距離ごとに自己位置を直す

**juiz 0.6.0 から**使えます。オドメトリで走った距離を積算し、1 m 走るたびに自己位置を直します (`component/relocalization/src/lib.rs`)。
本物のセンサの代わりに、ファイルの中の模擬的な世界 (本当の位置) を使います。推定位置には向きの誤差が乗るので、走るほどずれていき、それを直します。

```text
integrate0 (odometry0 の ContainerProcess、10 Hz) -> Pose2D?
    1 m 走った周期だけ、今の推定位置 (hint) を返す。ほかの周期は値なし
  --apply--> relocalize0 の引数 hint
relocalize0 (2 Hz、run_on: updated) -> Pose2D
    hint が届いた周期だけ動き、本当の位置を返す (衛星測位やカメラの代わり)
  --apply--> integrate0 の引数 correction (次の周期で推定位置を直す)
```

使っている仕組みは 3 つです。

- **apply 接続** (`connection_type: Apply`): 上流の出力を下流の引数に入れるだけで、下流は実行しません。integrate0 の EC は relocalize0 の処理を待ちません。
- **値なし**: `odometry_integrate` は戻り値を `JuizResult<Option<Pose2D>>` にして、1 m に届かない周期は `Ok(None)` を返します。 値なしの周期は、apply の先に何も送られません。
- **`run_on: updated`**: relocalize0 は 2 Hz の周期のうち、新しい hint が届いた周期だけ動きます。

```sh
cargo build
juiz -f relocalization.conf -d
```

```text
odometry: hint (0.96, 0.23)
relocalize: hint (0.96, 0.23) -> (1.02, 0.21)
odometry: corrected (1.01, 0.26) -> (1.02, 0.21)
odometry: hint (1.77, 0.77)
relocalize: hint (1.77, 0.77) -> (1.84, 0.78)
odometry: corrected (1.80, 0.81) -> (1.84, 0.78)
```

apply で入れた値は、次の値が来るまで引数に残ります。サンプルは前に使った補正を覚えておき、同じ補正を 2 度使わないようにしています。
詳しくは公式サイトの [条件付きデータフロー](https://openjuiz.github.io/ja/guides/conditional-dataflow/) を見てください。

### 接続の case: 結果の種類ごとに流し先を分ける

**juiz 0.7.0 から**使えます。巡回するロボットが「次にすること」を返し、接続がその種類を見て流し先を選びます (`component/navigation_action/src/lib.rs`)。

結果の型は [types/navigation.jidl](types/navigation.jidl) のレコードの union です。

```text
record Relocalize { examples.geometry.Pose2D hint; }
record Hold { string reason = ""; }
union Action { null, Relocalize, Hold };
```

Rust では `enum Action { Relocalize(Relocalize), Hold(Hold) }` が生成され、null を含むので戻り値は `JuizResult<Option<Action>>` です。

```text
patrol0 (robot0 の ContainerProcess、10 Hz) -> Action?
    1 m 走るごとに Relocalize、模擬的な障害物が前にいる周期は Hold、ほかの周期は None (値なし)
  --push, case: examples.navigation.Relocalize--> relocalize0 の引数 hint  (Relocalize のときだけ動く)
  --push, case: examples.navigation.Hold      --> hold0 の引数 hold        (Hold のときだけ動く)
```

- Process は**どの種類の結果か**を値で返すだけで、どこを動かすかは接続の `case` (枝のレコードの完全名) が決めます。1 つの出口から `case` の違う接続を並べると、パターンマッチになります。
- `case` の先には、包みを外した中身 (`Relocalize` や `Hold` のレコード) が届きます。受け手の引数は union ではなくレコードにします。
- 枝が合わない周期と None の周期は、その接続にとって値なしです。push は送らず、下流も実行しません。

```yaml
connections:
  - connection_type: Push
    source: { name: patrol0, type_name: patrol_step, container_name: robot0 }
    destination: { name: relocalize0, type_name: relocalize_action }
    arg_name: hint
    case: examples.navigation.Relocalize
```

```sh
cargo build
juiz -f navigation_action.conf -d
```

```text
patrol: relocalize at (0.98, 0.19)
relocalize_action: hint (0.98, 0.19)
patrol: blocked at step 30
hold_action: obstacle ahead (step 30)
patrol: relocalize at (1.80, 0.74)
relocalize_action: hint (1.80, 0.74)
```

CLI で作るときは `juiz connection create ... --case examples.navigation.Hold` です。
詳しくは公式サイトの [条件付きデータフロー](https://openjuiz.github.io/ja/guides/conditional-dataflow/) を見てください。

### Composite の match: 結果の種類ごとに次に呼ぶ子を選ぶ

**juiz 0.8.0 から**使えます。上の `navigation_action.conf` の接続の `case` を、1 つの Composite の中の分岐にした版です (`navigation_match.conf`)。Process のコードは同じものを使います。

```text
patrol_dispatch(cc{robot}, twist, dt, interval) -> string?
  match on patrol_step(cc.robot)          -> Action? (= union { null, Relocalize, Hold })
    case Relocalize as r: relocalize_action(hint = r)
    case Hold as h:       hold_action(hold = h)
    (null の枝は書いていない → この周期の結果は null)
```

- `on` の子の結果 (レコードの union) の枝を見て、当てはまる `case` の `then` だけを評価します。選ばなかった枝の子は呼びません。
- `as` で包みを外した中身 (レコード) に名前を付け、`then` の中の引数に `{ ref: <名前> }` で渡します。
- 書いていない枝 (ここでは null) のときは、Composite の結果が null になります。そのため結果の型は省略可能 (`string?`) になり、外側の接続から見ると値なしです。
- 接続の `case` と違って、枝を選んで子を呼ぶところまでが 1 回の call (EC の 1 周期) の中で済みます。子の Process のインスタンスも接続も作りません。

```yaml
composites:
  - type_name: patrol_dispatch
    containers:
      robot: patrol
    body:
      match:
        on: { process: patrol_step, container: robot }
        cases:
          - case: examples.navigation.Relocalize
            as: r
            then:
              process: relocalize_action
              args:
                hint: { ref: r }
          - case: examples.navigation.Hold
            as: h
            then:
              process: hold_action
              args:
                hold: { ref: h }
```

```sh
cargo build
juiz -f navigation_match.conf -d
```

```text
patrol: relocalize at (0.98, 0.19)
relocalize_action: hint (0.98, 0.19)
patrol: blocked at step 30
hold_action: obstacle ahead (step 30)
```

`juiz container-process list --long` には式の木が出ます。

```text
    match
    ├─ on: patrol_step [robot: patrol]
    │  ├─ dt = $dt
    │  ├─ interval = $interval
    │  └─ twist = $twist
    ├─ case Relocalize as r: relocalize_action
    │  └─ hint = &r
    └─ case Hold as h: hold_action
       └─ hold = &h
```

詳しくは公式サイトの [Composition](https://openjuiz.github.io/ja/guides/composition/#match-結果の種類ごとに子を選ぶ) を見てください。

### OpenCV: juiz_opencv (任意)

カメラ画像の取得・表示・保存を行うサンプルです。OpenCV (と libclang) のインストールが必要なので、`cargo build` の対象からは外しています。

```sh
cargo build -p juiz_opencv
juiz -f opencv.conf -d
```

`opencv_capture_oneshot.conf` はカメラから 1 枚撮って保存する例です。

`opencv_capture_oneshot_composite.conf` は、その 3 段 (カメラから読む → 色変換 → ファイルに書く) を接続ではなく 1 つの CompositeContainerProcess `capture_save` にまとめた版です。カメラ (`video_capture`) とファイル (`filesystem`) の 2 つの Container をスロットで受け取り、呼び出すたびに 1 枚撮って保存します。

```sh
juiz -f opencv_capture_oneshot_composite.conf -d
juiz container-process call "http://127.0.0.1:8000/container_process/capture_save0::capture_save:cam_fs0" '{"path": "capture.png"}' -p
```

どこかの段で失敗すると、式の木の中の位置 (`body.img.img` など) 付きのエラーが返ります。

### アプリを .juizapp で配る

`packages/talker_listener/` を、1 つのファイル (`.juizapp`、zip) にまとめて配れます (juiz 0.0.28 から)。受け取った人は、ビルドしなくても `juiz run` だけで動かせます。

```sh
cargo build
python3 scripts/make_packages.py
# Packed talker_listener 0.1.0 (x86_64-unknown-linux-gnu; 5 files) into .../dist/talker_listener-0.1.0-x86_64-unknown-linux-gnu.juizapp
juiz run dist/talker_listener-0.1.0-x86_64-unknown-linux-gnu.juizapp
# talker: Hello World
# listener: Hello World
```

> juiz 0.3.0 から、`juiz associate` を 1 回実行しておくと `.juizapp` をダブルクリックで起動できます。ポートが使われていたときや、依存する基礎につながらないときは、起動した端末で選び直せます。詳しくは公式サイトの [アプリの配布 (.juizapp)](https://openjuiz.github.io/ja/guides/app-package/#ダブルクリックで起動する) を見てください。

`packages/talker_listener/` に置くのはマニフェスト `juizapp.yaml` と設定ファイル `app.conf` だけです。`app.conf` はプラグインを `path: "plugins/{target}"` で参照し、`scripts/make_packages.py` が `target/debug` のプラグインを `plugins/<この機械のターゲット>/` に写してから `juiz pack --target <ターゲット>` を呼びます。
タグ (`v*`) を付けると、CI が Linux (x86_64) と macOS (arm64) で作った `.juizapp` を [Releases](https://github.com/OpenJUIZ/juiz_examples_rust/releases) に載せます。

> juiz 0.0.30 から、Rust の Process・Container・Component のプラグインは C の関数の境界 (プラグインの C ABI) で読み込まれるので、受け取る側の juiz と rustc の版が違っても動きます。pip で入れた juiz (`pip install juiz-cli`) でも動きます。
> `juiz pack` はマニフェストに `rust.abi` (ABI の版) を書き、`juiz run` は起動する前にそれを確かめます。CI では、stable と違う版の rustc でビルドした `.juizapp` を pip の juiz で動かして確かめています。
> 実行コンテキスト (EC)・ブローカーを Rust で書いてパッケージに入れたときと、0.0.29 以前の juiz_sdk でビルドしたときは、今までどおり同じ版の juiz_sdk と同じ rustc でビルドした juiz でしか読み込めません。

## 構成

| ディレクトリ | 内容 |
| --- | --- |
| `process/` | Process (入力と出力を持つ冪等な関数) のサンプル |
| `container/` | Container (状態を持つ) と ContainerProcess のサンプル |
| `component/` | 複数の要素を 1 つのライブラリにまとめた Component のサンプル (`mobile_robot` は Transformations の部品) |
| `types/` | 4 つのサンプルリポジトリで共通に使う型 (JIDL) |
| `python/` | データ型のサンプルで Rust の Process とつなぐ Python の Process |
| `models/` | Transformations のサンプルの部品の 3D モデル (.glb・.stl・手書きの .sdf) |
| `*.conf` | 各サンプルを動かすための juiz の設定ファイル |
| `packages/` | `.juizapp` にするアプリのマニフェストと設定ファイル |
| `scripts/make_packages.py` | ビルドしたプラグインを `packages/` のアプリに写し、`dist/` に `.juizapp` を作るスクリプト |
| `scripts/make_models.py` | `models/` の .glb と .stl を箱と円柱から作るスクリプト |
| `tests/test_examples.py` | 上のサンプルを起動して呼び出し、結果を確かめるテスト (`cargo build` のあと `python3 tests/test_examples.py`。データ型のサンプルのために pyjuiz が要る)。CI でも実行する |

## 自分で書くときは

新しいクレートを作って `crate-type = ["cdylib"]` にし、`juiz_sdk` を依存に加えます。

```toml
[lib]
crate-type = ["cdylib"]

[dependencies]
juiz_sdk = "0.11.0"
```

```rust
use juiz_sdk::prelude::*;

#[juiz_process]
fn my_process(arg1: i64) -> JuizResult<JuizResponse> {
    Ok(jvalue!(arg1 * 2).into())
}
```

ワークスペースに追加する場合はルートの `Cargo.toml` の `members` に足してください。

## ライセンス

このリポジトリのサンプルは、次のどちらかのライセンスを選んで利用できます(デュアルライセンス)。

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE) または <https://www.apache.org/licenses/LICENSE-2.0>)
- MIT License ([LICENSE-MIT](LICENSE-MIT) または <https://opensource.org/licenses/MIT>)

Licensed under either of Apache License, Version 2.0 or MIT license at your option.

### コントリビューション

明示的に別の意思表示をしない限り、このリポジトリに提出されたコントリビューションは、Apache-2.0 ライセンスの定義に従い、追加の条件なしに上記と同じデュアルライセンスで提供されるものとします。

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in the work by you, as defined in the Apache-2.0 license, shall be dual licensed as above, without any additional terms or conditions.
