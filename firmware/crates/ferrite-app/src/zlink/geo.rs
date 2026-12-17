//! Z-Link's navigation math. No radio, storage, floating-point, heap or display dependencies.
//!
//! Coordinates use degrees × 1e7, as the application does. CORDIC uses radians
//! × 2^30 and a spherical earth; it wraps longitude naturally and remains
//! well-defined at the poles. This is straight-line navigation, not road
//! routing or a magnetic compass.

use crate::data::Pos;

const ONE: i64 = 1 << 30;
const PI: i64 = 3_373_259_426;
const HALF_PI: i64 = 1_686_629_713;
const K: i64 = 652_032_874;
const ATAN: [i64; 31] = [
    843_314_857, 497_837_829, 263_043_837, 133_525_159, 67_021_687, 33_543_516,
    16_775_851, 8_388_437, 4_194_283, 2_097_149, 1_048_576, 524_288, 262_144,
    131_072, 65_536, 32_768, 16_384, 8_192, 4_096, 2_048, 1_024, 512, 256, 128, 64,
    32, 16, 8, 4, 2, 1,
];
const EARTH_M: i64 = 6_371_000;

/// Distance in metres and initial true bearing. At coincident or antipodal
/// points the bearing is undefined. Invalid coordinates are rejected, never
/// clamped into an apparently valid position.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Navigation {
    pub distance_m: u32,
    pub bearing_deg: Option<u16>,
}

fn radians(deg_e7: i64) -> i64 {
    deg_e7 * PI / 1_800_000_000
}

fn mul(a: i64, b: i64) -> i64 {
    (a * b) >> 30
}

/// Sine and cosine in Q30. Reduce the whole circle to CORDIC's convergence
/// range first.
fn sin_cos(angle: i64) -> (i64, i64) {
    let mut z = (angle + PI).rem_euclid(2 * PI) - PI;
    let mut sign = 1;
    if z > HALF_PI {
        z -= PI;
        sign = -1;
    }
    if z < -HALF_PI {
        z += PI;
        sign = -1;
    }
    let (mut x, mut y) = (K, 0i64);
    for (i, step) in ATAN.iter().enumerate() {
        let (dx, dy) = (y >> i, x >> i);
        if z >= 0 {
            x -= dx;
            y += dy;
            z -= step;
        } else {
            x += dx;
            y -= dy;
            z += step;
        }
    }
    (y * sign, x * sign)
}

/// Signed atan2 in Q30 radians, including the quadrant. Inputs need not be
/// normalised.
fn atan2(mut y: i64, mut x: i64) -> i64 {
    if x == 0 && y == 0 {
        return 0;
    }
    let mut z = 0;
    if x < 0 {
        z = if y >= 0 { PI } else { -PI };
        x = -x;
        y = -y;
    }
    for (i, step) in ATAN.iter().enumerate() {
        let (dx, dy) = (y >> i, x >> i);
        if y > 0 {
            x += dx;
            y -= dy;
            z += step;
        } else {
            x -= dx;
            y += dy;
            z -= step;
        }
    }
    z
}

fn sqrt(n: u64) -> u64 {
    if n < 2 {
        return n;
    }
    let mut x = 1u64 << ((64 - n.leading_zeros()).div_ceil(2));
    loop {
        let y = (x + n / x) / 2;
        if y >= x {
            return x;
        }
        x = y;
    }
}

fn valid(p: Pos) -> bool {
    (-900_000_000..=900_000_000).contains(&p.lat)
        && (-1_800_000_000..=1_800_000_000).contains(&p.lon)
}

/// Shortest great-circle distance and initial bearing; all angles are true
/// north.
pub fn navigate(from: Pos, to: Pos) -> Option<Navigation> {
    if !valid(from) || !valid(to) {
        return None;
    }
    let (s1, c1) = sin_cos(radians(from.lat as i64));
    let (s2, c2) = sin_cos(radians(to.lat as i64));
    // Longitude differences can be 360 degrees, so wrap before converting to
    // fixed-point.
    let lon = (to.lon as i64 - from.lon as i64 + 1_800_000_000).rem_euclid(3_600_000_000) - 1_800_000_000;
    let (sd, cd) = sin_cos(radians(lon));
    // Put the first longitude at zero: the other unit vector is
    // (cos(lat2)cos(dlon), cos(lat2)sin(dlon), sin(lat2)). Cross and dot give
    // the central angle even at poles.
    let (x2, y2) = (mul(c2, cd), mul(c2, sd));
    let cross = (-mul(s1, y2), mul(s1, x2) - mul(c1, s2), mul(c1, y2));
    let norm2 = (cross.0 * cross.0 + cross.1 * cross.1 + cross.2 * cross.2) as u64;
    let norm = sqrt(norm2) as i64;
    let dot = mul(c1, x2) + mul(s1, s2);
    let central = atan2(norm, dot).clamp(0, PI);
    let distance_m = ((central * EARTH_M + ONE / 2) / ONE) as u32;
    let bearing_deg = if norm < 8 || distance_m == 0 {
        None
    } else {
        let east = y2;
        let north = mul(c1, s2) - mul(s1, x2);
        let angle = atan2(east, north).rem_euclid(2 * PI);
        Some(((angle * 180 + PI / 2) / PI % 360) as u16)
    };
    Some(Navigation { distance_m, bearing_deg })
}

/// Project a station within the selected radius. `up_deg` is true north (0) or
/// a reliable course. A destination outside the range is omitted instead of
/// being drawn beyond the radar circle.
pub fn project(nav: Navigation, range_m: u32, radius_px: u8, up_deg: u16) -> Option<(i16, i16)> {
    if range_m == 0 || nav.distance_m > range_m {
        return None;
    }
    if nav.distance_m == 0 {
        return Some((0, 0));
    }
    let bearing = nav.bearing_deg?;
    let relative = ((bearing as i64 - up_deg as i64) * 10_000_000 + 1_800_000_000).rem_euclid(3_600_000_000)
        - 1_800_000_000;
    let (s, c) = sin_cos(radians(relative));
    // Scale in two stages so even the largest u32 input cannot overflow i64.
    let r_q16 = nav.distance_m as i64 * radius_px as i64 * 65_536 / range_m as i64;
    Some(((r_q16 * s / (ONE * 65_536)) as i16, (-r_q16 * c / (ONE * 65_536)) as i16))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p(lat: i32, lon: i32) -> Pos {
        Pos { lat, lon }
    }

    fn near(a: u32, b: u32, tolerance: u32) {
        assert!(a.abs_diff(b) <= tolerance, "{a} vs {b}");
    }

    #[test]
    fn cardinal_and_coincident_positions() {
        let origin = p(0, 0);
        for (other, bearing) in [(p(10_000_000, 0), 0), (p(0, 10_000_000), 90), (p(-10_000_000, 0), 180), (p(0, -10_000_000), 270)] {
            let n = navigate(origin, other).unwrap();
            near(n.distance_m, 111_195, 30);
            assert_eq!(n.bearing_deg, Some(bearing));
        }
        assert_eq!(navigate(origin, origin), Some(Navigation { distance_m: 0, bearing_deg: None }));
    }

    #[test]
    fn wraps_the_date_line_and_handles_the_poles() {
        let n = navigate(p(0, 1_799_990_000), p(0, -1_799_990_000)).unwrap();
        near(n.distance_m, 222, 3);
        assert_eq!(n.bearing_deg, Some(90));
        let n = navigate(p(899_000_000, 0), p(899_000_000, 1_800_000_000)).unwrap();
        near(n.distance_m, 22_239, 12);
        assert_eq!(n.bearing_deg, Some(0));
        let pole = navigate(p(900_000_000, 0), p(900_000_000, 1_200_000_000)).unwrap();
        near(pole.distance_m, 0, 1);
        assert_eq!(pole.bearing_deg, None);
    }

    #[test]
    fn invalid_and_antipodal_positions_do_not_invent_a_bearing() {
        assert!(navigate(p(900_000_001, 0), p(0, 0)).is_none());
        assert!(navigate(p(0, 0), p(0, -1_800_000_001)).is_none());
        let n = navigate(p(0, 0), p(0, 1_800_000_000)).unwrap();
        near(n.distance_m, 20_015_087, 10);
        assert_eq!(n.bearing_deg, None);
    }

    #[test]
    fn fixed_point_matches_spherical_reference_worldwide() {
        let mut state = 0x213f_091d_3e57_c28du64;
        let mut next = || {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            state
        };
        for _ in 0..2000 {
            let a = p(
                (next() % 1_800_000_001) as i32 - 900_000_000,
                ((next() % 3_600_000_001) as i64 - 1_800_000_000) as i32,
            );
            let b = p(
                (next() % 1_800_000_001) as i32 - 900_000_000,
                ((next() % 3_600_000_001) as i64 - 1_800_000_000) as i32,
            );
            let rad = |v: i32| (v as f64 / 10_000_000.0).to_radians();
            let (la, lb, dl) = (rad(a.lat), rad(b.lat), rad(b.lon) - rad(a.lon));
            let h = ((lb - la) / 2.0).sin().powi(2) + la.cos() * lb.cos() * (dl / 2.0).sin().powi(2);
            let expected_m = (2.0 * h.clamp(0.0, 1.0).sqrt().asin() * 6_371_000.0).round() as u32;
            let n = navigate(a, b).unwrap();
            near(n.distance_m, expected_m, 3);
            if (40..19_990_000).contains(&expected_m) {
                let expected = ((dl.sin() * lb.cos()).atan2(la.cos() * lb.sin() - la.sin() * lb.cos() * dl.cos())
                    .to_degrees()
                    .rem_euclid(360.0)
                    .round() as i32)
                    .rem_euclid(360);
                let actual = n.bearing_deg.unwrap() as i32;
                let error = (actual - expected).rem_euclid(360);
                assert!(error <= 1 || error >= 359, "bearing {actual} vs {expected}");
            }
        }
    }

    #[test]
    fn radar_projection_clips_rotates_and_handles_widest_inputs() {
        let east = Navigation { distance_m: 500, bearing_deg: Some(90) };
        let (x, y) = project(east, 1_000, 80, 0).unwrap();
        assert!((39..=40).contains(&x) && y.abs() <= 1);
        let (x, y) = project(east, 1_000, 80, 90).unwrap();
        assert!(x.abs() <= 1 && (-40..=-39).contains(&y));
        assert_eq!(project(east, 499, 80, 0), None);
        assert_eq!(project(east, 0, 80, 0), None);
        // A 359-degree relative heading and the widest inputs used to overflow
        // an intermediate.
        let north = Navigation { distance_m: 1_000, bearing_deg: Some(359) };
        let (x, y) = project(north, 1_000, 80, 0).unwrap();
        assert!(x < 0 && y < -78);
        let far = Navigation { distance_m: u32::MAX, bearing_deg: Some(270) };
        let (x, _) = project(far, u32::MAX, u8::MAX, 0).unwrap();
        assert!(x <= -254);
    }
}
