pub const LANE: f32 = 3.2;
pub const COAST_START: f32 = 1000.;
pub const COAST_LENGTH: f32 = 2000.;
const ROUTE_LENGTH: f32 = COAST_START + COAST_LENGTH;

pub fn is_coast(meters: f32) -> bool {
    meters >= 0. && meters % ROUTE_LENGTH >= COAST_START
}

pub fn last_coast_start(meters: f32) -> f32 {
    ((meters - COAST_START) / ROUTE_LENGTH).floor() * ROUTE_LENGTH + COAST_START
}

pub struct Tunnel {
    pub start: f32,
    pub end: f32,
}

impl Tunnel {
    fn after(previous_exit: f32) -> Self {
        let gap = macroquad::rand::gen_range(380., 1150.);
        let length = macroquad::rand::gen_range(160., 320.);
        let coast = last_coast_start(previous_exit);
        let mut start = previous_exit + gap;
        if start + length + 40. > coast + COAST_LENGTH {
            start = coast + ROUTE_LENGTH + gap;
        }
        Self {
            start,
            end: start + length,
        }
    }
}
const GAP: f32 = 37.0;
// Above 170 km/h, add a little extra breathing room between obstacle rows.
// It ramps in gently up to the Apex top speed so 200+ km/h stays reaction-fair.
const FAST_GAP_FROM_KMH: f32 = 170.;
const FAST_GAP_EXTRA: f32 = 8.;
pub const TOP_SPEED: f32 = 40.0;
pub const APEX_TOP_SPEED: f32 = 60.;
pub fn car_top_speed(apex: bool) -> f32 {
    if apex { APEX_TOP_SPEED } else { TOP_SPEED }
}

fn row_gap(speed: f32) -> f32 {
    let threshold = FAST_GAP_FROM_KMH / 3.6;
    let fast = ((speed - threshold) / (APEX_TOP_SPEED - threshold)).clamp(0., 1.);
    GAP + FAST_GAP_EXTRA * fast
}
pub const START_SPEED: f32 = 12.;
const LAUNCH_ACCELERATION: f32 = 2.4; // m/s²
const HIGH_SPEED_ACCELERATION: f32 = 0.6;
pub const TRAIL: [f32; 5] = [-8., -4., 0., 4., 8.];
const TRAIL_INTERVAL_ROWS: usize = 4;
pub const CLOSE_PASS_GOAL: u32 = 3;
pub const CLOSE_PASS_BONUS: u32 = 500;
pub const RAMP_START: f32 = -11.;
pub const LIP: f32 = -5.;
const LAND: f32 = 17.;
const APEX: f32 = 3.5;

// Distance-based arc keeps the landing point consistent as the car speeds up.
pub fn jump_height(d: f32) -> f32 {
    if d < LIP {
        ((d - RAMP_START) * 0.28).max(0.)
    } else if d < APEX {
        // Match the ramp slope at takeoff and level out at the apex.
        let t = (d - LIP) / (APEX - LIP);
        1.68 + 1.19 * t * (2. - t)
    } else {
        // Keep downward velocity through contact; suspension absorbs the impact.
        let t = ((d - APEX) / (LAND - APEX)).clamp(0., 1.);
        2.87 * (1. - t * t)
    }
}

#[derive(Clone, Copy)]
pub enum Hazard {
    Barrier,
    Drums,
    Cargo,
    Parked,
    Traffic,
    Truck,
}

impl Hazard {
    // Moving cars travel at 20% of road speed for their entire visible lifetime.
    // Use the same relative velocity for rendering, collision and impact.
    pub fn ahead(self, row_ahead: f32) -> f32 {
        row_ahead * self.closing_speed(1.)
    }

    fn closing_speed(self, speed: f32) -> f32 {
        if matches!(self, Self::Traffic | Self::Truck) {
            speed * 0.8
        } else {
            speed
        }
    }
}

pub struct Row {
    pub distance: f32,
    pub hazards: [Option<Hazard>; 3],
    pub lane: i32,
    pub ramp: bool,
    pub has_trail: bool,
    pub picked: [bool; TRAIL.len()],
    close: bool,
}

struct Course {
    row_count: usize,
    last_distance: Option<f32>,
    last_lane: i32,
    next_ramp: usize,
    after_ramp: bool,
    change_pressure: f32,
    double_pressure: f32,
}

impl Course {
    fn new() -> Self {
        Self {
            row_count: 0,
            last_distance: None,
            last_lane: 0,
            next_ramp: macroquad::rand::gen_range(7, 12),
            after_ramp: false,
            change_pressure: 0.,
            double_pressure: 0.,
        }
    }

    // Spread maneuvers across the course instead of allowing random long
    // stretches where staying in one lane clears every obstacle.
    fn due(pressure: &mut f32, rate: f32) -> bool {
        *pressure += rate;
        if *pressure < 1. {
            return false;
        }
        *pressure -= 1.;
        true
    }

    fn generate(&mut self, speed: f32) -> Row {
        // The coins mark a route that never requires a two-lane jump.
        let number = self.row_count;
        let difficulty = ((speed - START_SPEED) / (TOP_SPEED - START_SPEED)).clamp(0., 1.);
        let distance = match self.last_distance {
            Some(previous) => previous + row_gap(speed),
            None => 15.,
        };
        self.last_distance = Some(distance);
        self.row_count += 1;
        let recovery = speed >= 50. && number % 4 == 3 && number != self.next_ramp;
        let previous = self.last_lane;
        let change = number > 0
            && !self.after_ramp
            && !recovery
            && Self::due(&mut self.change_pressure, 0.32 + 0.68 * difficulty);
        let lane = if !change {
            previous
        } else if previous == 0 {
            if macroquad::rand::gen_range(0, 2) == 0 {
                -1
            } else {
                1
            }
        } else {
            0
        };
        self.last_lane = lane;
        let mut hazards = [None; 3];
        let first = if number == 0 {
            0
        } else if change {
            (previous + 1) as usize
        } else {
            ((lane + 1) as usize + macroquad::rand::gen_range(1, 3)) % 3
        };
        let kinds = [
            Hazard::Barrier,
            Hazard::Parked,
            Hazard::Traffic,
            Hazard::Drums,
            Hazard::Cargo,
            Hazard::Truck,
        ];
        hazards[first] = Some(kinds[number % kinds.len()]);
        let ramp = number == self.next_ramp;
        self.after_ramp = ramp;
        if ramp {
            self.next_ramp += macroquad::rand::gen_range(10, 15);
            hazards[(lane + 1) as usize] = Some(Hazard::Barrier);
        } else if !recovery
            && number >= 3
            && Self::due(&mut self.double_pressure, 0.15 + 0.85 * difficulty)
        {
            let other = 3 - first - (lane + 1) as usize;
            hazards[other] = Some(if number.is_multiple_of(6) {
                Hazard::Drums
            } else {
                Hazard::Parked
            });
        }
        Row {
            distance,
            hazards,
            lane,
            ramp,
            has_trail: number.is_multiple_of(TRAIL_INTERVAL_ROWS),
            picked: [false; TRAIL.len()],
            close: false,
        }
    }
}

pub struct Crash {
    pub row: usize,
    pub lane: i32,
    pub age: f32,
    pub impact: f32,
    pub slide: f32,
    yaw: f32,
    spin: f32,
}

pub struct Game {
    pub tunnel: Tunnel,
    pub top_speed: f32,
    pub x: f32,
    lane: i32,
    speed: f32,
    lateral_speed: f32,
    pub braking: bool,
    pub meters: f32,
    pub coins: u32,
    pub pickups: [bool; TRAIL.len()],
    pub trail_complete: bool,
    pub streak: u32,
    pub perfect_timer: f32,
    bonus_points: u32,
    jump: Option<f32>,
    pub landed: bool,
    pub roll: f32,
    pub suspension: f32,
    spring_speed: f32,
    course: Course,
    pub rows: [Row; 5],
    pub crash: Option<Crash>,
    pub near_misses: u32,
    pub bonus_timer: f32,
}

impl Game {
    pub fn new() -> Self {
        let mut course = Course::new();
        let rows = std::array::from_fn(|_| course.generate(START_SPEED));
        Self {
            x: 0.,
            lane: 0,
            speed: START_SPEED,
            top_speed: TOP_SPEED,
            lateral_speed: 0.,
            braking: false,
            meters: 0.,
            tunnel: Tunnel::after(COAST_START),
            coins: 0,
            pickups: [false; TRAIL.len()],
            trail_complete: false,
            streak: 0,
            perfect_timer: 0.,
            bonus_points: 0,
            jump: None,
            landed: false,
            roll: 0.,
            suspension: 0.,
            spring_speed: 0.,
            course,
            rows,
            crash: None,
            near_misses: 0,
            bonus_timer: 0.,
        }
    }

    pub fn speed(&self) -> f32 {
        self.speed
    }

    pub fn difficulty(&self) -> f32 {
        ((self.speed - START_SPEED) / (TOP_SPEED - START_SPEED)).clamp(0., 1.)
    }

    pub fn height(&self) -> f32 {
        self.jump
            .map_or(0., |center| jump_height(self.meters - center))
    }

    pub fn pitch(&self) -> f32 {
        self.jump.map_or(0., |center| {
            let d = self.meters - center;
            let slope = (jump_height(d + 0.5) - jump_height(d - 0.5)).atan();
            let tilt = if slope < 0. { slope * 0.28 } else { slope };
            tilt * ((d - RAMP_START) / 2.).min(1.) * ((LAND - d) / 4.).min(1.)
        })
    }

    pub fn yaw(&self) -> f32 {
        if let Some(hit) = &self.crash {
            return hit.yaw;
        }
        -(self.lateral_speed / self.speed.max(10.)).atan() * 0.35
    }

    pub fn score(&self) -> u32 {
        self.meters as u32
            + 100 * self.coins
            + 150 * self.near_misses
            + (self.near_misses / CLOSE_PASS_GOAL) * CLOSE_PASS_BONUS
            + self.bonus_points
    }

    pub fn advance(&mut self, dt: f32, direction: i32) {
        self.pickups.fill(false);
        self.trail_complete = false;
        self.landed = false;
        if self.crash.is_none() {
            self.lane = (self.lane + direction).clamp(-1, 1);
        }
        // Limit each physics step so fast cars cannot skip a collision.
        let steps = (dt * 120.).ceil() as usize;
        for _ in 0..steps {
            let h = dt / steps as f32;
            // Damped vertical spring: the body settles while the tires stay planted.
            self.spring_speed -= (285. * self.suspension + 24. * self.spring_speed) * h;
            self.suspension += self.spring_speed * h;
            if let Some(hit) = &mut self.crash {
                self.roll *= (-10. * h).exp();
                if hit.age >= 2. {
                    break;
                }
                hit.age += h;
                // Sliding friction opposes the combined velocity, independent of steering.
                let speed = self.speed.hypot(self.lateral_speed);
                let decay = (1. - 10. * h / speed.max(0.001)).max(0.);
                hit.slide += self.speed * h * (1. + decay) * 0.5;
                self.x += self.lateral_speed * h * (1. + decay) * 0.5;
                self.speed *= decay;
                self.lateral_speed *= decay;
                hit.yaw += hit.spin * h;
                hit.spin *= (-3.4 * h).exp();
                let edge = 5.2 - hit.yaw.cos().abs() * 1.07 - hit.yaw.sin().abs() * 2.;
                if self.x.abs() > edge {
                    self.x = self.x.clamp(-edge, edge);
                    self.lateral_speed = -self.x.signum() * self.lateral_speed.abs() * 0.32;
                    hit.spin *= -0.45;
                }
            } else {
                self.step(h);
            }
        }
    }

    fn step(&mut self, dt: f32) {
        let old_speed = self.speed;
        let previous = self.meters;
        let rev = (self.speed - START_SPEED) / (self.top_speed - START_SPEED);
        let acceleration =
            LAUNCH_ACCELERATION + (HIGH_SPEED_ACCELERATION - LAUNCH_ACCELERATION) * rev;
        self.speed = (self.speed + acceleration * dt).min(self.top_speed);
        self.meters += (old_speed + self.speed) * 0.5 * dt;
        if self.meters > self.tunnel.end + 40. {
            self.tunnel = Tunnel::after(self.tunnel.end);
        }

        // Preserve momentum in flight; steering authority returns on touchdown.
        let airborne = self.jump.is_some_and(|center| self.meters >= center + LIP);
        let grip = if airborne { 14. } else { 48. };
        let error = self.lane as f32 * LANE - self.x;
        // Above GT speed, preserve lane-change distance as reaction time shrinks.
        let handling = (self.speed / TOP_SPEED).max(1.);
        let lateral_accel = (144. * error - 23. * self.lateral_speed / handling).clamp(-grip, grip)
            * handling
            * handling;
        let target_roll = if airborne {
            0.
        } else {
            lateral_accel * 0.00125
        };
        self.roll += (target_roll - self.roll) * (1. - (-11. * dt).exp());
        let limit = (self.speed * 0.65).min(9. * handling);
        self.lateral_speed = (self.lateral_speed + lateral_accel * dt).clamp(-limit, limit);
        self.x += self.lateral_speed * dt;
        if self.x.abs() > LANE {
            self.x = self.x.clamp(-LANE, LANE);
            self.lateral_speed = 0.;
        }
        self.bonus_timer = (self.bonus_timer - dt).max(0.);
        self.perfect_timer = (self.perfect_timer - dt).max(0.);
        let yaw = self.yaw();
        if self.jump.is_some_and(|center| self.meters >= center + LAND) {
            self.jump = None;
            self.landed = true;
            self.spring_speed = -2.5 - 0.04 * self.speed;
        }
        for (index, row) in self.rows.iter_mut().enumerate() {
            let ahead = row.distance - self.meters;
            let aligned = (self.x - row.lane as f32 * LANE).abs() < 1.35;
            let start = row.distance + RAMP_START;
            if row.ramp && aligned && previous < start && self.meters >= start {
                self.jump = Some(row.distance);
            }
            let height = self
                .jump
                .map_or(0., |center| jump_height(self.meters - center));
            let mut cleared = true;
            for (slot, hazard) in row.hazards.iter().enumerate() {
                let Some(hazard) = hazard else { continue };
                let ahead = hazard.ahead(ahead);
                let (depth, clearance, width) = match hazard {
                    Hazard::Barrier => (2.05, 1.55, 2.25),
                    Hazard::Drums => (2.35, 1.15, 2.25),
                    Hazard::Cargo => (2.45, 2.2, 2.25),
                    Hazard::Parked | Hazard::Traffic => (4.05, 1.6, 2.03),
                    Hazard::Truck => (5.3, 3.15, 2.24),
                };
                cleared &= ahead <= -depth;
                if ahead.abs() >= depth || height >= clearance {
                    continue;
                }
                let lane = slot as i32 - 1;
                let offset = self.x - ahead.clamp(-2., 2.) * yaw.tan() - lane as f32 * LANE;
                let closing = hazard.closing_speed(self.speed);
                if offset.abs() < width {
                    let impact = closing.hypot(self.lateral_speed);
                    let eccentricity = offset / width;
                    self.crash = Some(Crash {
                        row: index,
                        lane,
                        age: 0.,
                        impact,
                        slide: 0.,
                        yaw,
                        spin: -eccentricity * impact * 0.34 - self.lateral_speed * 0.32,
                    });
                    self.speed *= 0.22 + 0.16 * eccentricity.abs();
                    self.lateral_speed = self.lateral_speed * 0.3 + eccentricity * impact * 0.21;
                    self.braking = true;
                    self.bonus_timer = 0.;
                    return;
                }
                if offset.abs() < width + 0.7 && closing >= 12. {
                    row.close = true;
                }
            }
            if cleared && row.close {
                self.near_misses += 1;
                self.bonus_timer = 1.;
                row.close = false;
            }
            let pickup_range = TRAIL[0].abs() + 1.1;
            if row.has_trail && aligned && ahead.abs() < pickup_range {
                for (i, offset) in TRAIL.into_iter().enumerate() {
                    if row.picked[i] || (ahead + offset).abs() > 1.1 {
                        continue;
                    }
                    let elevation = if row.ramp { jump_height(offset) } else { 0. };
                    if (height - elevation).abs() < 0.85 {
                        row.picked[i] = true;
                        if row.picked.iter().all(|picked| *picked) {
                            self.trail_complete = true;
                            self.streak += 1;
                            self.bonus_points += 100 * self.streak.min(5);
                            self.perfect_timer = 0.85;
                        }
                        self.pickups[i] = true;
                        self.coins += 1;
                    }
                }
            }
            if row.has_trail
                && previous <= row.distance + pickup_range
                && self.meters > row.distance + pickup_range
                && row.picked.contains(&false)
            {
                self.streak = 0;
            }
            if ahead < -LAND - 5. {
                *row = self.course.generate(self.speed);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn long_streaks_still_require_driving_through_coins() {
        let mut game = Game::new();
        game.speed = TOP_SPEED;
        for (i, row) in game.rows.iter_mut().enumerate() {
            row.hazards = [None; 3];
            row.has_trail = true;
            row.lane = if i < 3 { 0 } else { 1 };
        }
        game.advance(2.5, 0);
        assert_eq!((game.streak, game.coins), (3, 15));
        game.advance(1.6, 0);
        assert_eq!((game.streak, game.coins), (0, 15));
        assert_eq!(game.bonus_points, 600);
    }

    #[test]
    fn incomplete_trail_resets_streak_but_keeps_points() {
        let mut game = Game::new();
        game.speed = TOP_SPEED;
        game.rows[1].hazards = [None; 3];
        game.rows[1].has_trail = true;
        game.rows[1].lane = 1;
        game.advance(0.7, 0);
        assert_eq!(game.streak, 1);
        game.advance(0.9, 0);
        assert_eq!(game.streak, 0);
        assert_eq!(game.bonus_points, 100);
    }
    #[test]
    fn traffic_moves_forward_and_reduces_impact() {
        for ahead in (0..120).step_by(10) {
            let distance = ahead as f32;
            let closing = Hazard::Traffic.ahead(distance + 10.) - Hazard::Traffic.ahead(distance);
            assert!((closing - 8.).abs() < 0.01);
        }
        assert_eq!(Hazard::Parked.ahead(20.), 20.);
        let collision = |kind| {
            let mut game = Game::new();
            game.speed = TOP_SPEED;
            game.rows[0].hazards = [None, Some(kind), None];
            game.advance(0.5, 0);
            game.crash.unwrap().impact
        };
        assert_eq!(collision(Hazard::Parked), TOP_SPEED);
        assert!((collision(Hazard::Traffic) - 32.).abs() < 0.01);
    }
    #[test]
    fn ramps_are_spaced_out_and_have_a_clear_landing() {
        let mut course = Course::new();
        let mut last = None;
        for i in 0..300 {
            let row = course.generate(START_SPEED);
            if let Some((index, lane)) = last {
                if i == index + 1 {
                    assert_eq!(row.lane, lane);
                }
                if row.ramp {
                    assert!((10..=14).contains(&(i - index)));
                }
            }
            if row.ramp {
                last = Some((i, row.lane));
            }
        }
        assert!(last.is_some());
    }

    #[test]
    fn longer_jump_levels_out_before_touchdown() {
        let mut g = Game::new();
        g.jump = Some(0.);
        for i in 0..=170 {
            g.meters = i as f32 / 10.;
            assert!(g.pitch() > -0.12);
        }
        assert_eq!(g.height(), 0.);
        assert_eq!(g.pitch(), 0.);
        assert!(jump_height(11.) > 1.);
    }
    #[test]
    fn speed_increases_blocked_lanes_and_required_dodges() {
        let mut game = Game::new();
        assert_eq!(game.difficulty(), 0.);
        game.speed = TOP_SPEED;
        assert_eq!(game.difficulty(), 1.);
        let placement = |difficulty| {
            let mut course = Course::new();
            course.next_ramp = usize::MAX / 2;
            let mut hazards = 0;
            let mut dodges = 0;
            for _ in 0..300 {
                let previous = course.last_lane;
                let row = course.generate(START_SPEED + difficulty * (TOP_SPEED - START_SPEED));
                hazards += row.hazards.iter().flatten().count();
                if row.lane != previous {
                    assert!(row.hazards[(previous + 1) as usize].is_some());
                    dodges += 1;
                }
            }
            (hazards, dodges)
        };
        let (easy, medium, hard) = (placement(0.), placement(0.4), placement(1.));
        assert!(easy.0 < medium.0 && medium.0 < hard.0);
        assert!(easy.1 < medium.1 && medium.1 < hard.1);
        assert_eq!(hard.1, 299);
    }

    #[test]
    fn tunnels_leave_open_coast_between_passages() {
        let mut game = Game::new();
        let mut previous_exit = COAST_START;
        for _ in 0..5 {
            let tunnel = &game.tunnel;
            let on_same_coast = last_coast_start(previous_exit) == last_coast_start(tunnel.start);
            let gap_from = if on_same_coast {
                previous_exit
            } else {
                last_coast_start(tunnel.start)
            };
            assert!((379.99..=1150.01).contains(&(tunnel.start - gap_from)));
            assert!(is_coast(tunnel.start) && is_coast(tunnel.end));
            assert!((160.0..=320.).contains(&(tunnel.end - tunnel.start)));
            previous_exit = tunnel.end;
            game.meters = previous_exit + 41.;
            game.advance(1. / 60., 0);
        }
    }

    #[test]
    fn obstacle_rows_widen_only_above_170_kph() {
        let mut course = Course::new();
        let mut previous = course.generate(START_SPEED);
        for speed in [START_SPEED, TOP_SPEED, 170. / 3.6] {
            let next = course.generate(speed);
            assert!((next.distance - previous.distance - 37.).abs() < 0.001);
            previous = next;
        }
        let gap_180 = row_gap(180. / 3.6);
        let gap_200 = row_gap(200. / 3.6);
        let gap_top = row_gap(APEX_TOP_SPEED);
        assert!(gap_180 > 37. && gap_180 < gap_200 && gap_200 < gap_top);
        assert!((gap_200 - 42.2).abs() < 0.1);
        assert!((gap_top - 45.).abs() < 0.001);
        let next = course.generate(APEX_TOP_SPEED);
        assert!((next.distance - previous.distance - 45.).abs() < 0.001);
    }

    #[test]
    fn coin_route_is_drivable_at_top_speed() {
        check_top_speed_route(TOP_SPEED, 3600);
        check_top_speed_route(APEX_TOP_SPEED, 2400);
    }

    fn check_top_speed_route(speed: f32, frames: usize) {
        let mut game = Game::new();
        game.top_speed = speed;
        game.speed = speed;
        for _ in 0..frames {
            let next = game
                .rows
                .iter()
                .filter(|row| row.distance - game.meters > -7.1)
                .min_by(|a, b| a.distance.total_cmp(&b.distance))
                .unwrap();
            let lane = next.lane;
            assert!(next.ramp || next.hazards[(lane + 1) as usize].is_none());
            assert!(next.hazards.iter().any(Option::is_none));
            assert!((lane - game.lane).abs() <= 1);
            // For the Apex, wait until the next row is 32 m
            // away before steering, rather than changing lanes immediately.
            let delay_dodge = speed == APEX_TOP_SPEED
                && next.distance > 15. + GAP * 4.
                && next.distance - game.meters > 32.;
            game.advance(1. / 60., if delay_dodge { 0 } else { lane - game.lane });
            assert!(game.crash.is_none(), "crash at {} meters", game.meters);
        }
        // Both cars cover 2400 m, with a trail every fourth row. The standard
        // car keeps the 37 m gap (65 rows); the Apex opens up to 45 m (55 rows).
        let trails = if speed == APEX_TOP_SPEED { 14 } else { 17 };
        assert_eq!(game.coins, trails * TRAIL.len() as u32);
        assert_eq!(game.streak, trails);
        assert_eq!(game.speed(), speed);
    }

    #[test]
    fn landing_triggers_once_and_suspension_settles() {
        let mut game = Game::new();
        game.rows[0].ramp = true;
        let mut contacts = 0;
        let mut lowest = 0_f32;
        for _ in 0..210 {
            game.advance(1. / 60., 0);
            contacts += u32::from(game.landed);
            lowest = lowest.min(game.suspension);
        }
        assert_eq!(contacts, 1);
        assert!(lowest < -0.06 && lowest > -0.14);
        assert!(game.suspension.abs() < 0.001);
    }

    #[test]
    fn steering_is_weaker_while_airborne() {
        let mut ground = Game::new();
        let mut air = Game::new();
        air.jump = Some(0.);
        ground.advance(0.1, 1);
        air.advance(0.1, 1);
        assert!(ground.x > air.x && air.x > 0.);
        assert!(ground.roll > 0.);
    }

    #[test]
    fn ramp_clears_barrier_then_lands_or_can_be_bypassed() {
        for steer in [0, 1] {
            let mut game = Game::new();
            game.rows[0].ramp = true;
            game.rows[0].hazards[1] = Some(Hazard::Barrier);
            game.advance(1.45, steer);
            if steer == 0 {
                assert!(game.height() > 2.5);
            } else {
                assert_eq!(game.height(), 0.);
            }
            // Stop just beyond touchdown, before the next row's coins.
            while game.meters < game.rows[0].distance + LAND + 0.5 && game.crash.is_none() {
                game.advance(1. / 120., 0);
            }
            assert!(game.crash.is_none());
            assert_eq!(game.height(), 0.);
            assert_eq!(game.coins, if steer == 0 { 5 } else { 0 });
        }
    }

    #[test]
    fn secondary_hazards_trigger_the_correct_impact() {
        for kind in [Hazard::Cargo, Hazard::Drums] {
            let mut game = Game::new();
            game.rows[0].hazards = [Some(Hazard::Barrier), None, Some(kind)];
            game.advance(1.5, 1);
            assert_eq!(game.crash.unwrap().lane, 1);
        }
    }
    #[test]
    fn collect_once() {
        let mut game = Game::new();
        let mut notes = 0;
        let mut completions = 0;
        for _ in 0..135 {
            game.advance(1. / 60., 0);
            notes += game.pickups.iter().filter(|&&picked| picked).count();
            completions += u32::from(game.trail_complete);
        }
        assert_eq!(game.coins, 5);
        assert_eq!(notes, 5);
        assert_eq!(completions, 1);
        assert!(game.crash.is_none());
    }
    #[test]
    fn crash_stops_scoring() {
        let mut game = Game::new();
        for _ in 0..90 {
            game.advance(1. / 60., -1);
        }
        assert!(game.crash.is_some());
        assert!((game.x + LANE).abs() < 0.01);
        let score = game.score();
        game.advance(2., 1);
        assert_eq!(game.speed(), 0.);
        assert_eq!(score, game.score());
    }
    #[test]
    fn glancing_hit_spins_and_slides_farther_at_speed() {
        let hit = |speed| {
            let mut g = Game::new();
            g.x = -1.7;
            g.speed = speed;
            g.rows[0].distance = 2.;
            g.advance(2.1, 0);
            assert!(g.yaw().abs() > 0.2 && g.x.abs() < 4.2);
            assert_eq!(g.speed(), 0.);
            g.crash.unwrap().slide
        };
        assert!(hit(40.) > hit(15.));
    }
    #[test]
    fn bonus_only_once_after_clearance() {
        let mut g = Game::new();
        g.x = -0.6;
        g.speed = 24.;
        g.rows[0].distance = 0.1;
        g.advance(0.05, 0);
        assert_eq!(g.near_misses, 0);
        g.advance(0.3, 0);
        assert_eq!(g.near_misses, 1);
        assert_eq!(g.score(), g.meters as u32 + 100 * g.coins + 150);
    }
    #[test]
    fn launch_reaches_highway_speed_then_tapers_to_the_cap() {
        let mut game = Game::new();
        for row in &mut game.rows {
            row.hazards = [None; 3];
            row.distance += 3000.;
        }
        assert_eq!(game.speed(), START_SPEED);
        game.advance(9., 0);
        let highway_speed = game.speed();
        assert!((100.0..105.0).contains(&(highway_speed * 3.6)));
        game.advance(9., 1);
        assert!(game.speed() - highway_speed < highway_speed - START_SPEED);
        assert!(game.speed() < TOP_SPEED);
        game.advance(5., 0);
        assert!((game.speed() - TOP_SPEED).abs() < 0.01);
        game.advance(5., -1);
        assert_eq!(game.speed(), TOP_SPEED);
    }

    #[test]
    fn steering_has_inertia_and_is_frame_rate_independent() {
        let mut a = Game::new();
        let mut b = Game::new();
        a.advance(0.2, 1);
        assert!(a.x > 0. && a.x < LANE / 2.);
        let before = a.x;
        a.advance(0.05, -1);
        assert!(a.x > before);
        for i in 0..30 {
            b.advance(
                1. / 120.,
                match i {
                    0 => 1,
                    24 => -1,
                    _ => 0,
                },
            );
        }
        assert!((a.x - b.x).abs() < 0.001);
        assert!((a.meters - b.meters).abs() < 0.001);
    }
}
