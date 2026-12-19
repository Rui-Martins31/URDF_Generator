# TODO

Running list of things to fix or reconsider later. Not a spec, just notes so we don't lose track.

---

## Technical Debt

| File | Function / Line | Issue | Notes |
|---|---|---|---|
| [robot.rs](../src/backend/robot.rs) | `RobotModel::new` (L42-44) | Each `Link`'s `material`, `origin`, and `mass` are hardcoded to defaults (`None`, `Transform::default()`, `0.0`) instead of being derived from scene/mesh data. | |
| [robot.rs](../src/backend/robot.rs) | `RobotModel::new` (L30-47) | Assumes a 1:1 mapping between meshes and links (`LinkId(idx)` == mesh index). No real link-grouping/hierarchy logic yet. | |
| [robot.rs](../src/backend/robot.rs) | `RobotModel::new` (L51) | `base_link` is hardcoded to `LinkId(0)` regardless of actual scene structure. | |
| [robot.rs](../src/backend/robot.rs) | `RobotModel::new` (L53) | `joints` is never populated — joints aren't parsed/derived from the scene at all yet. | |
| [link.rs](../src/backend/link.rs) | `Link` struct (L12) | Missing `inertia`, `center_of_mass`, `collision_geometry` fields. | Already flagged with inline `TODO`. |

