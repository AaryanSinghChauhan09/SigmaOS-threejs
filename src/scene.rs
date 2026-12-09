//! three.js scene-graph model.
//!
//! Models the Object3D tree: nodes with local transform
//! (position/rotation-euler/quaternion/scale), parent-child hierarchy,
//! world-matrix composition, and mesh/light/camera payloads plus
//! material + geometry parameter tables used by three.js.

use std::collections::BTreeMap;

/// A 3-component vector.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Vec3 {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

impl Vec3 {
    pub const ZERO: Self = Self {
        x: 0.0,
        y: 0.0,
        z: 0.0,
    };
    pub fn new(x: f64, y: f64, z: f64) -> Self {
        Self { x, y, z }
    }
}

/// Quaternion (x,y,z,w).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Quat {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub w: f64,
}

impl Quat {
    pub const IDENTITY: Self = Self {
        x: 0.0,
        y: 0.0,
        z: 0.0,
        w: 1.0,
    };
    /// Quaternion from euler angles (XYZ order, radians) — three.js
    /// default 'XYZ' order.
    pub fn from_euler_xyz(rx: f64, ry: f64, rz: f64) -> Self {
        let (cx, sx) = ((rx / 2.0).cos(), (rx / 2.0).sin());
        let (cy, sy) = ((ry / 2.0).cos(), (ry / 2.0).sin());
        let (cz, sz) = ((rz / 2.0).cos(), (rz / 2.0).sin());
        // q = qz * qy * qx for XYZ application order
        Self {
            x: sx * cy * cz - cx * sy * sz,
            y: cx * sy * cz + sx * cy * sz,
            z: cx * cy * sz - sx * sy * cz,
            w: cx * cy * cz + sx * sy * sz,
        }
    }
    /// Rotate a vector by this quaternion.
    pub fn rotate(&self, v: Vec3) -> Vec3 {
        // q * v * q^-1 via vector form
        let qv = Vec3::new(self.x, self.y, self.z);
        let uv = cross(qv, v);
        let uuv = cross(qv, uv);
        Vec3::new(
            v.x + 2.0 * (self.w * uv.x + uuv.x),
            v.y + 2.0 * (self.w * uv.y + uuv.y),
            v.z + 2.0 * (self.w * uv.z + uuv.z),
        )
    }
}

fn cross(a: Vec3, b: Vec3) -> Vec3 {
    Vec3::new(
        a.y * b.z - a.z * b.y,
        a.z * b.x - a.x * b.z,
        a.x * b.y - a.y * b.x,
    )
}

/// Local transform of an Object3D.
#[derive(Debug, Clone, PartialEq)]
pub struct Transform {
    pub position: Vec3,
    pub rotation: Quat,
    pub scale: Vec3,
    pub visible: bool,
}

impl Default for Transform {
    fn default() -> Self {
        Self {
            position: Vec3::ZERO,
            rotation: Quat::IDENTITY,
            scale: Vec3::new(1.0, 1.0, 1.0),
            visible: true,
        }
    }
}

/// Node payload types.
#[derive(Debug, Clone, PartialEq)]
pub enum NodeKind {
    /// Plain Object3D/Group — transform only.
    Group,
    /// Mesh with geometry + material refs.
    Mesh { geometry: String, material: String },
    /// Light: directional/point/spot/ambient/hemisphere.
    Light {
        light_type: LightType,
        color: u32,
        intensity: f64,
    },
    /// Camera: perspective or orthographic.
    Camera(CameraSpec),
    /// Line/Points/Sprite/SkinnedMesh — keep kind name + params.
    Other(String, BTreeMap<String, String>),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LightType {
    Ambient,
    Directional,
    Point,
    Spot,
    Hemisphere,
    RectArea,
}

#[derive(Debug, Clone, PartialEq)]
pub enum CameraSpec {
    Perspective {
        fov: f64,
        near: f64,
        far: f64,
        aspect: f64,
    },
    Orthographic {
        left: f64,
        right: f64,
        top: f64,
        bottom: f64,
        near: f64,
        far: f64,
    },
}

/// A node in the scene graph.
#[derive(Debug, Clone)]
pub struct Node {
    pub name: String,
    pub kind: NodeKind,
    pub transform: Transform,
    pub children: Vec<usize>,
    /// Parent index (None = root).
    pub parent: Option<usize>,
}

/// Scene: flat node array + roots, plus material/geometry tables.
#[derive(Debug, Clone, Default)]
pub struct Scene {
    pub nodes: Vec<Node>,
    /// Material name -> properties.
    pub materials: BTreeMap<String, Material>,
    /// Geometry name -> parameters.
    pub geometries: BTreeMap<String, Geometry>,
}

/// Material properties (subset shared by MeshStandardMaterial etc).
#[derive(Debug, Clone, PartialEq)]
pub struct Material {
    /// THREE.Material type name.
    pub kind: String,
    pub color: Option<u32>,
    pub roughness: Option<f64>,
    pub metalness: Option<f64>,
    pub opacity: Option<f64>,
    pub transparent: bool,
    pub wireframe: bool,
    pub emissive: Option<u32>,
    pub map: Option<String>,
    pub extra: BTreeMap<String, String>,
}

/// Geometry parameters by kind.
#[derive(Debug, Clone, PartialEq)]
pub enum Geometry {
    /// BoxGeometry(w,h,d,ws,hs,ds)
    Box {
        w: f64,
        h: f64,
        d: f64,
        ws: u32,
        hs: u32,
        ds: u32,
    },
    /// SphereGeometry(r,ws,hs,phiStart,phiLen,thetaStart,thetaLen)
    Sphere {
        r: f64,
        ws: u32,
        hs: u32,
        phi_start: f64,
        phi_len: f64,
        theta_start: f64,
        theta_len: f64,
    },
    /// PlaneGeometry(w,h,ws,hs)
    Plane { w: f64, h: f64, ws: u32, hs: u32 },
    /// CylinderGeometry(rt,rb,h,rs,hs,open)
    Cylinder {
        rt: f64,
        rb: f64,
        h: f64,
        rs: u32,
        hs: u32,
        open: bool,
    },
    /// TorusGeometry(r,tube,radial,tubular,arc)
    Torus {
        r: f64,
        tube: f64,
        radial: u32,
        tubular: u32,
        arc: f64,
    },
    /// BufferGeometry with raw attributes (positions count).
    Buffer { vertex_count: u64 },
    /// Unknown/other — name kept.
    Other(String),
}

impl Scene {
    pub fn new() -> Self {
        Self::default()
    }

    /// Add a node; returns index. Parent links auto-set.
    pub fn add_node(&mut self, node: Node, parent: Option<usize>) -> usize {
        let idx = self.nodes.len();
        if let Some(p) = parent {
            self.nodes[p].children.push(idx);
        }
        let mut n = node;
        n.parent = parent;
        self.nodes.push(n);
        idx
    }

    /// Roots (no parent).
    pub fn roots(&self) -> Vec<usize> {
        self.nodes
            .iter()
            .enumerate()
            .filter(|(_, n)| n.parent.is_none())
            .map(|(i, _)| i)
            .collect()
    }

    /// World transform of node = parent_world * local.
    /// Returns (position, quaternion) composed through ancestors.
    pub fn world_transform(&self, idx: usize) -> Transform {
        let mut chain = Vec::new();
        let mut cur = Some(idx);
        while let Some(i) = cur {
            chain.push(i);
            cur = self.nodes[i].parent;
        }
        let mut world = Transform::default();
        for &i in chain.iter().rev() {
            world = compose(&world, &self.nodes[i].transform);
        }
        world
    }

    /// All nodes under root idx (DFS pre-order).
    pub fn subtree(&self, idx: usize) -> Vec<usize> {
        let mut out = Vec::new();
        let mut stack = vec![idx];
        while let Some(i) = stack.pop() {
            out.push(i);
            for &c in self.nodes[i].children.iter().rev() {
                stack.push(c);
            }
        }
        out
    }

    /// Find node by name (first match).
    pub fn find(&self, name: &str) -> Option<usize> {
        self.nodes.iter().position(|n| n.name == name)
    }

    /// Mesh count, light count, camera count.
    pub fn stats(&self) -> SceneStats {
        let mut s = SceneStats::default();
        for n in &self.nodes {
            match &n.kind {
                NodeKind::Mesh { .. } => s.meshes += 1,
                NodeKind::Light { .. } => s.lights += 1,
                NodeKind::Camera(_) => s.cameras += 1,
                _ => {}
            }
        }
        s
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct SceneStats {
    pub meshes: usize,
    pub lights: usize,
    pub cameras: usize,
    pub nodes: usize,
}

/// Compose parent * child transforms.
/// TRS composition: world_pos = parent_pos + parent_rot*(parent_scale*child_pos)
/// world_rot = parent_rot * child_rot; world_scale = parent_scale * child_scale
/// (uniform-ish approximation — non-uniform parent scale rotation shear
/// is ignored, matching three.js Matrix4 compose for TRS).
pub fn compose(parent: &Transform, child: &Transform) -> Transform {
    // scale child pos by parent scale, rotate by parent rot, translate
    let scaled = Vec3::new(
        child.position.x * parent.scale.x,
        child.position.y * parent.scale.y,
        child.position.z * parent.scale.z,
    );
    let rotated = parent.rotation.rotate(scaled);
    let position = Vec3::new(
        parent.position.x + rotated.x,
        parent.position.y + rotated.y,
        parent.position.z + rotated.z,
    );
    // quaternion multiply parent * child
    let rotation = quat_mul(parent.rotation, child.rotation);
    let scale = Vec3::new(
        parent.scale.x * child.scale.x,
        parent.scale.y * child.scale.y,
        parent.scale.z * child.scale.z,
    );
    Transform {
        position,
        rotation,
        scale,
        visible: parent.visible && child.visible,
    }
}

fn quat_mul(a: Quat, b: Quat) -> Quat {
    Quat {
        x: a.w * b.x + a.x * b.w + a.y * b.z - a.z * b.y,
        y: a.w * b.y - a.x * b.z + a.y * b.w + a.z * b.x,
        z: a.w * b.z + a.x * b.y - a.y * b.x + a.z * b.w,
        w: a.w * b.w - a.x * b.x - a.y * b.y - a.z * b.z,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quaternion_from_euler() {
        // 90° about Y: rotating +X should give -Z? In three.js Y-up
        // right-handed: +90° yaw maps +X → -Z? Actually +X rotated +90°
        // about Y → (cos90*1, 0, -sin90*1) = (0,0,-1).
        let q = Quat::from_euler_xyz(0.0, std::f64::consts::FRAC_PI_2, 0.0);
        let v = q.rotate(Vec3::new(1.0, 0.0, 0.0));
        assert!((v.x).abs() < 1e-9);
        assert!((v.z + 1.0).abs() < 1e-9);
        assert!(v.y.abs() < 1e-9);
    }

    #[test]
    fn identity_quat() {
        let v = Quat::IDENTITY.rotate(Vec3::new(1.0, 2.0, 3.0));
        assert_eq!(v, Vec3::new(1.0, 2.0, 3.0));
    }

    #[test]
    fn scene_hierarchy_world_transform() {
        let mut s = Scene::new();
        let root = s.add_node(
            Node {
                name: "root".into(),
                kind: NodeKind::Group,
                transform: Transform {
                    position: Vec3::new(10.0, 0.0, 0.0),
                    ..Default::default()
                },
                children: vec![],
                parent: None,
            },
            None,
        );
        let child = s.add_node(
            Node {
                name: "child".into(),
                kind: NodeKind::Mesh {
                    geometry: "box".into(),
                    material: "mat".into(),
                },
                transform: Transform {
                    position: Vec3::new(0.0, 5.0, 0.0),
                    ..Default::default()
                },
                children: vec![],
                parent: None,
            },
            Some(root),
        );
        let w = s.world_transform(child);
        assert_eq!(w.position, Vec3::new(10.0, 5.0, 0.0));
        assert_eq!(s.roots(), vec![root]);
        assert_eq!(s.subtree(root), vec![root, child]);
    }

    #[test]
    fn rotated_parent_affects_child() {
        let mut s = Scene::new();
        let root = s.add_node(
            Node {
                name: "r".into(),
                kind: NodeKind::Group,
                transform: Transform {
                    position: Vec3::ZERO,
                    rotation: Quat::from_euler_xyz(0.0, std::f64::consts::FRAC_PI_2, 0.0),
                    scale: Vec3::new(1.0, 1.0, 1.0),
                    visible: true,
                },
                children: vec![],
                parent: None,
            },
            None,
        );
        let child = s.add_node(
            Node {
                name: "c".into(),
                kind: NodeKind::Group,
                transform: Transform {
                    position: Vec3::new(1.0, 0.0, 0.0),
                    ..Default::default()
                },
                children: vec![],
                parent: None,
            },
            Some(root),
        );
        let w = s.world_transform(child);
        // child +X rotated 90° about Y → world position ≈ (0,0,-1)
        assert!(w.position.x.abs() < 1e-9);
        assert!((w.position.z + 1.0).abs() < 1e-9);
    }

    #[test]
    fn stats_and_find() {
        let mut s = Scene::new();
        s.add_node(
            Node {
                name: "m".into(),
                kind: NodeKind::Mesh {
                    geometry: "g".into(),
                    material: "m".into(),
                },
                transform: Default::default(),
                children: vec![],
                parent: None,
            },
            None,
        );
        s.add_node(
            Node {
                name: "l".into(),
                kind: NodeKind::Light {
                    light_type: LightType::Directional,
                    color: 0xffffff,
                    intensity: 1.0,
                },
                transform: Default::default(),
                children: vec![],
                parent: None,
            },
            None,
        );
        s.add_node(
            Node {
                name: "c".into(),
                kind: NodeKind::Camera(CameraSpec::Perspective {
                    fov: 60.0,
                    near: 0.1,
                    far: 100.0,
                    aspect: 1.0,
                }),
                transform: Default::default(),
                children: vec![],
                parent: None,
            },
            None,
        );
        let st = s.stats();
        assert_eq!((st.meshes, st.lights, st.cameras), (1, 1, 1));
        assert_eq!(s.find("l"), Some(1));
        assert_eq!(s.find("nope"), None);
    }

    #[test]
    fn compose_scale_and_visibility() {
        let p = Transform {
            position: Vec3::new(1.0, 1.0, 1.0),
            scale: Vec3::new(2.0, 2.0, 2.0),
            visible: true,
            ..Default::default()
        };
        let c = Transform {
            position: Vec3::new(1.0, 0.0, 0.0),
            visible: false,
            ..Default::default()
        };
        let w = compose(&p, &c);
        assert_eq!(w.position, Vec3::new(3.0, 1.0, 1.0));
        assert!(!w.visible);
        assert_eq!(w.scale, Vec3::new(2.0, 2.0, 2.0));
    }
}
