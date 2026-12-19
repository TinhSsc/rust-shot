use super::PROFILE_COUNT;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProfileKind {
    Linear,
    Tween,
    Spring,
    Fade,
    Pulse,
    Loop,
    Step,
    Interactive,
    Reversible,
}

impl ProfileKind {
    pub const fn index(self) -> usize {
        match self {
            Self::Linear => 0,
            Self::Tween => 1,
            Self::Spring => 2,
            Self::Fade => 3,
            Self::Pulse => 4,
            Self::Loop => 5,
            Self::Step => 6,
            Self::Interactive => 7,
            Self::Reversible => 8,
        }
    }
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Linear => "Linear",
            Self::Tween => "Tween",
            Self::Spring => "Spring",
            Self::Fade => "Fade",
            Self::Pulse => "Pulse",
            Self::Loop => "Loop",
            Self::Step => "Step",
            Self::Interactive => "Interactive",
            Self::Reversible => "Reversible",
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Profile {
    pub kind: ProfileKind,
    pub monotone: bool,
    pub allow_reversal: bool,
    pub require_decay: bool,
    pub periodic: bool,
    pub allows_step: bool,
    pub requires_settle: bool,
    pub require_constant_speed: bool,
    pub clamp: Option<(f32, f32)>,
    pub max_overshoot: f32,
    pub max_undershoot: f32,
    pub max_velocity_factor: f32,
    pub median_ratio: f32,
    pub rel_eps: f32,
    pub edge_frames: usize,
    pub duration_tolerance: f32,
    pub curve_tolerance: f32,
    pub speed_tolerance: f32,
}

const fn base(kind: ProfileKind) -> Profile {
    Profile {
        kind,
        monotone: true,
        allow_reversal: false,
        require_decay: false,
        periodic: false,
        allows_step: false,
        requires_settle: true,
        require_constant_speed: false,
        clamp: None,
        max_overshoot: 0.0,
        max_undershoot: 0.0,
        max_velocity_factor: 4.0,
        median_ratio: 4.0,
        rel_eps: 0.005,
        edge_frames: 1,
        duration_tolerance: 0.05,
        curve_tolerance: 0.01,
        speed_tolerance: 0.02,
    }
}

pub const PROFILES: [Profile; PROFILE_COUNT] = [
    Profile {
        kind: ProfileKind::Linear,
        require_constant_speed: true,
        max_velocity_factor: 1.5,
        edge_frames: 1,
        ..base(ProfileKind::Linear)
    },
    Profile {
        kind: ProfileKind::Tween,
        max_overshoot: 0.005,
        max_undershoot: 0.005,
        max_velocity_factor: 4.0,
        edge_frames: 2,
        ..base(ProfileKind::Tween)
    },
    Profile {
        kind: ProfileKind::Spring,
        monotone: false,
        allow_reversal: true,
        require_decay: true,
        max_overshoot: 0.25,
        max_undershoot: 0.25,
        max_velocity_factor: 15.0,
        median_ratio: 8.0,
        edge_frames: 3,
        duration_tolerance: 0.1,
        curve_tolerance: 0.05,
        ..base(ProfileKind::Spring)
    },
    Profile {
        kind: ProfileKind::Fade,
        clamp: Some((0.0, 1.0)),
        max_overshoot: 0.0,
        max_undershoot: 0.0,
        max_velocity_factor: 4.0,
        edge_frames: 1,
        ..base(ProfileKind::Fade)
    },
    Profile {
        kind: ProfileKind::Pulse,
        monotone: false,
        allow_reversal: true,
        periodic: true,
        requires_settle: false,
        max_velocity_factor: 8.0,
        edge_frames: 1,
        curve_tolerance: 0.05,
        ..base(ProfileKind::Pulse)
    },
    Profile {
        kind: ProfileKind::Loop,
        monotone: false,
        allow_reversal: true,
        periodic: true,
        requires_settle: false,
        max_velocity_factor: 4.0,
        edge_frames: 1,
        curve_tolerance: 0.05,
        ..base(ProfileKind::Loop)
    },
    Profile {
        kind: ProfileKind::Step,
        allows_step: true,
        max_velocity_factor: f32::INFINITY,
        edge_frames: 1,
        curve_tolerance: 0.05,
        ..base(ProfileKind::Step)
    },
    Profile {
        kind: ProfileKind::Interactive,
        monotone: false,
        allow_reversal: true,
        max_overshoot: 0.01,
        max_undershoot: 0.01,
        max_velocity_factor: 6.0,
        edge_frames: 2,
        duration_tolerance: 0.1,
        curve_tolerance: 0.05,
        ..base(ProfileKind::Interactive)
    },
    Profile {
        kind: ProfileKind::Reversible,
        monotone: false,
        allow_reversal: true,
        max_overshoot: 0.01,
        max_undershoot: 0.01,
        max_velocity_factor: 6.0,
        edge_frames: 2,
        duration_tolerance: 0.1,
        curve_tolerance: 0.05,
        ..base(ProfileKind::Reversible)
    },
];

impl Profile {
    pub fn for_kind(kind: ProfileKind) -> Self {
        PROFILES[kind.index()]
    }
    pub fn all() -> &'static [Profile] {
        &PROFILES
    }
}

impl Default for Profile {
    fn default() -> Self {
        Profile::for_kind(ProfileKind::Tween)
    }
}
