//! Worm tuning curves, shared spawn helper, and the body-segment sync.
//!
//! The tuning functions encode the slither.io feel: girth and body length
//! grow with mass, while agility *shrinks* with girth — big worms are
//! powerful but ponderous.

use crate::core::states::AppScreen;
use crate::core::theme;
use crate::core::world::WorldConfig;
use crate::game::components::*;
use crate::game::{Z_HEAD, Z_LABEL, Z_SEGMENT};
use bevy::prelude::*;
use std::f32::consts::{PI, TAU};

pub const START_MASS: f32 = 10.0;
pub const BASE_RADIUS: f32 = 10.0;
pub const MAX_RADIUS: f32 = 30.0;
pub const BASE_SPEED: f32 = 180.0;
pub const BOOST_SPEED: f32 = 320.0;
const BASE_TURN_RATE: f32 = 3.8;
pub const MIN_BOOST_MASS: f32 = 15.0;
pub const BOOST_DRAIN_PER_SEC: f32 = 6.0;

/// Girth from mass, capped so giants stay readable on screen.
pub fn radius_for_mass(mass: f32) -> f32 {
    (BASE_RADIUS * (1.0 + mass / 250.0)).min(MAX_RADIUS)
}

/// Body arc length from mass.
pub fn length_for_mass(mass: f32) -> f32 {
    120.0 + mass * 2.4
}

/// Distance between body circles; slightly above the radius so the body
/// reads as a chain of overlapping circles.
pub fn spacing_for_radius(radius: f32) -> f32 {
    radius * 1.1
}

/// Max turn rate in rad/s — fat worms corner slowly (slither.io rule).
pub fn turn_rate_for_radius(radius: f32) -> f32 {
    BASE_TURN_RATE * (BASE_RADIUS / radius).sqrt()
}

pub fn speed(boosting: bool) -> f32 {
    if boosting { BOOST_SPEED } else { BASE_SPEED }
}

/// Signed shortest rotation from `from` to `to`, in `(-PI, PI]`.
pub fn shortest_angle_diff(from: f32, to: f32) -> f32 {
    let d = (to - from).rem_euclid(TAU);
    if d > PI { d - TAU } else { d }
}

/// Shared mesh/material handles so hundreds of segments reuse one unit
/// circle mesh (scaled per entity) and one material per palette color.
#[derive(Resource)]
pub struct VisualAssets {
    pub unit_circle: Handle<Mesh>,
    worm_materials: Vec<Handle<ColorMaterial>>,
    food_materials: Vec<Handle<ColorMaterial>>,
}

impl VisualAssets {
    pub fn worm_material(&self, id: WormId) -> Handle<ColorMaterial> {
        self.worm_materials[id.0 as usize % self.worm_materials.len()].clone()
    }

    pub fn food_material(&self, value: f32) -> Handle<ColorMaterial> {
        let index = ((value - 1.0).max(0.0) as usize).min(self.food_materials.len() - 1);
        self.food_materials[index].clone()
    }
}

pub fn build_visual_assets(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    commands.insert_resource(VisualAssets {
        unit_circle: meshes.add(Circle::new(1.0)),
        worm_materials: theme::WORM_COLORS
            .iter()
            .map(|&color| materials.add(ColorMaterial::from_color(color)))
            .collect(),
        food_materials: theme::FOOD_COLORS
            .iter()
            .map(|&color| materials.add(ColorMaterial::from_color(color)))
            .collect(),
    });
}

/// Everything needed to bring a worm into the world. Used by local spawns
/// and by the net client when replicating server worms.
pub struct WormSpawnParams {
    pub id: u32,
    pub name: String,
    pub position: Vec2,
    pub heading: f32,
    pub mass: f32,
}

/// Spawns a worm head (body segments materialize on the next
/// [`update_bodies`] run) plus its floating name label. Controller markers
/// (`PlayerControlled` / `AiControlled` / `NetControlled` / `Ghost`) are the
/// caller's job.
pub fn spawn_worm(
    commands: &mut Commands,
    assets: &VisualAssets,
    params: WormSpawnParams,
) -> Entity {
    let radius = radius_for_mass(params.mass);
    let head = commands
        .spawn((
            Name::new(format!("Worm {} ({})", params.id, params.name)),
            WormId(params.id),
            WormName(params.name.clone()),
            Heading(params.heading),
            TargetHeading(params.heading),
            WormMass(params.mass),
            WormRadius(radius),
            Boosting(false),
            BoostTrail::default(),
            WormBody::new(params.position),
            Mesh2d(assets.unit_circle.clone()),
            MeshMaterial2d(assets.worm_material(WormId(params.id))),
            Transform::from_translation(params.position.extend(Z_HEAD))
                .with_scale(Vec3::splat(radius * 1.12)),
            DespawnOnExit(AppScreen::InGame),
        ))
        .id();
    commands.spawn((
        Name::new(format!("Label {}", params.id)),
        LabelOf(head),
        Text2d::new(params.name),
        TextFont {
            font_size: FontSize::Px(14.0),
            ..default()
        },
        TextColor(theme::TEXT_PRIMARY),
        Transform::from_translation(params.position.extend(Z_LABEL)),
        DespawnOnExit(AppScreen::InGame),
    ));
    head
}

/// Keeps `WormRadius`, head scale and head rotation in sync with mass and
/// heading. Runs right after movement so visuals never lag the simulation.
pub fn sync_head_visuals(
    mut worms: Query<(&WormMass, &Heading, &mut WormRadius, &mut Transform), With<WormBody>>,
) {
    for (mass, heading, mut radius, mut transform) in &mut worms {
        radius.0 = radius_for_mass(mass.0);
        transform.scale = Vec3::splat(radius.0 * 1.12);
        transform.rotation = Quat::from_rotation_z(heading.0);
    }
}

/// Grows/shrinks the segment entity list to match the worm's length and
/// re-places every segment along the head's path.
pub fn update_bodies(
    mut commands: Commands,
    world: Res<WorldConfig>,
    assets: Res<VisualAssets>,
    mut worms: Query<(Entity, &WormId, &WormMass, &WormRadius, &mut WormBody)>,
    mut segment_transforms: Query<&mut Transform, (With<WormSegment>, Without<WormBody>)>,
) {
    for (worm, &id, mass, radius, mut body) in &mut worms {
        let spacing = spacing_for_radius(radius.0);
        let desired = ((length_for_mass(mass.0) / spacing) as usize).max(3);

        while body.segments.len() > desired {
            if let Some(segment) = body.segments.pop() {
                commands.entity(segment).despawn();
            }
        }
        while body.segments.len() < desired {
            let segment = commands
                .spawn((
                    WormSegment { owner: worm },
                    Mesh2d(assets.unit_circle.clone()),
                    MeshMaterial2d(assets.worm_material(id)),
                    Transform::from_translation(body.tail().extend(Z_SEGMENT))
                        .with_scale(Vec3::splat(radius.0)),
                    DespawnOnExit(AppScreen::InGame),
                ))
                .id();
            body.segments.push(segment);
        }

        let positions = body.sample_segments(spacing, body.segments.len(), &world);
        for (segment, position) in body.segments.iter().zip(positions) {
            if let Ok(mut transform) = segment_transforms.get_mut(*segment) {
                transform.translation = position.extend(Z_SEGMENT);
                transform.scale = Vec3::splat(radius.0);
            }
        }
    }
}

/// Keeps each name label floating above its worm's head.
pub fn follow_labels(
    heads: Query<(&Transform, &WormRadius), (With<WormBody>, Without<LabelOf>)>,
    mut labels: Query<(&LabelOf, &mut Transform), Without<WormBody>>,
) {
    for (label_of, mut transform) in &mut labels {
        if let Ok((head, radius)) = heads.get(label_of.0) {
            transform.translation =
                (head.translation.truncate() + Vec2::Y * (radius.0 + 18.0)).extend(Z_LABEL);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shortest_angle_diff_wraps_correctly() {
        assert!((shortest_angle_diff(0.1, TAU - 0.1) - (-0.2)).abs() < 1e-5);
        assert!((shortest_angle_diff(TAU - 0.1, 0.1) - 0.2).abs() < 1e-5);
        assert!((shortest_angle_diff(1.0, 2.0) - 1.0).abs() < 1e-5);
    }

    #[test]
    fn tuning_curves_are_monotonic_and_capped() {
        assert!(radius_for_mass(100.0) > radius_for_mass(10.0));
        assert_eq!(radius_for_mass(100_000.0), MAX_RADIUS);
        assert!(length_for_mass(100.0) > length_for_mass(10.0));
        assert!(turn_rate_for_radius(MAX_RADIUS) < turn_rate_for_radius(BASE_RADIUS));
    }
}
