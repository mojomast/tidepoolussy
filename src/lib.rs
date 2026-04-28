//! Tidepool: intertidal ecology models for non-clinical grief, boundary,
//! and emotional exposure practice.
//!
//! This crate is intentionally local and rule-based. It is **not** therapy,
//! diagnosis, crisis response, trauma treatment, or medical advice. Use the
//! safety routing helpers to keep plans conservative and to surface immediate
//! support guidance when inputs mention self-harm or danger.

use std::cmp::Ordering;

/// A 0..=10 subjective check-in. Higher values mean "more of this quality".
pub type Rating = u8;

/// Clamp a subjective rating into the supported 0..=10 range.
pub fn clamp_rating(value: Rating) -> Rating {
    value.min(10)
}

/// Daily tide state derived from capacity, grief intensity, exposure appetite,
/// social load/capacity, and recovery need.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum TideState {
    /// Very low capacity or danger; use only low-demand refuge actions.
    StormSurge,
    /// Feelings flood attention; choose refuge or a tiny splash practice.
    Flooded,
    /// Emotions are increasing; keep exposure brief and well-anchored.
    Rising,
    /// Feelings are observable enough for bounded practice.
    WorkableLowTide,
    /// Overexposed or depleted; restore moisture/capacity before processing.
    DryExposed,
    /// Intentionally resting; no exposure pressure.
    RefugeDay,
}

impl TideState {
    pub fn label(self) -> &'static str {
        match self {
            TideState::StormSurge => "storm surge",
            TideState::Flooded => "flooded",
            TideState::Rising => "rising",
            TideState::WorkableLowTide => "workable low tide",
            TideState::DryExposed => "dry/exposed",
            TideState::RefugeDay => "refuge day",
        }
    }
}

/// A compact check-in for selecting exposure/refuge practices.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckIn {
    pub energy: Rating,
    pub grief_intensity: Rating,
    pub social_capacity: Rating,
    pub exposure_appetite: Rating,
    pub recovery_need: Rating,
    pub notes: String,
}

impl CheckIn {
    pub fn new(
        energy: Rating,
        grief_intensity: Rating,
        social_capacity: Rating,
        exposure_appetite: Rating,
        recovery_need: Rating,
        notes: impl Into<String>,
    ) -> Self {
        Self {
            energy: clamp_rating(energy),
            grief_intensity: clamp_rating(grief_intensity),
            social_capacity: clamp_rating(social_capacity),
            exposure_appetite: clamp_rating(exposure_appetite),
            recovery_need: clamp_rating(recovery_need),
            notes: notes.into(),
        }
    }
}

/// Assess the current tide from a check-in.
pub fn assess_tide_state(checkin: &CheckIn) -> TideState {
    let safety = route_safety(&checkin.notes, false, false, false);
    if matches!(safety, SafetyRoute::ImmediateSupport { .. }) {
        return TideState::StormSurge;
    }

    let capacity = (checkin.energy as i16 + checkin.social_capacity as i16) / 2;
    let load = (checkin.grief_intensity as i16 + checkin.recovery_need as i16) / 2;

    if checkin.recovery_need >= 9 || (checkin.energy <= 2 && checkin.grief_intensity >= 7) {
        TideState::StormSurge
    } else if checkin.energy <= 3 && checkin.exposure_appetite <= 3 && checkin.recovery_need >= 7 {
        TideState::RefugeDay
    } else if load >= 8 && capacity <= 5 {
        TideState::Flooded
    } else if checkin.recovery_need >= 8 && checkin.grief_intensity <= 5 {
        TideState::DryExposed
    } else if checkin.grief_intensity >= 6 && checkin.exposure_appetite <= 5 {
        TideState::Rising
    } else if capacity >= 5 && checkin.exposure_appetite >= 4 && checkin.recovery_need <= 7 {
        TideState::WorkableLowTide
    } else {
        TideState::Rising
    }
}

/// Intertidal exposure zones. Ordered from least to most emotionally exposed,
/// except `Refugium` is a rest/shelter zone.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum ExposureZone {
    Refugium,
    Spray,
    HighIntertidal,
    MidIntertidal,
    LowIntertidal,
    Subtidal,
}

impl ExposureZone {
    pub fn label(self) -> &'static str {
        match self {
            ExposureZone::Refugium => "refugium",
            ExposureZone::Spray => "spray zone",
            ExposureZone::HighIntertidal => "high intertidal",
            ExposureZone::MidIntertidal => "mid intertidal",
            ExposureZone::LowIntertidal => "low intertidal",
            ExposureZone::Subtidal => "subtidal/deep pool",
        }
    }
}

/// A recommended contact window in minutes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ContactWindow {
    pub min_minutes: u16,
    pub max_minutes: u16,
}

impl ContactWindow {
    pub const fn new(min_minutes: u16, max_minutes: u16) -> Self {
        Self {
            min_minutes,
            max_minutes,
        }
    }
}

/// Classify a conservative maximum practice zone and contact window.
pub fn classify_exposure_zone(checkin: &CheckIn) -> (ExposureZone, ContactWindow) {
    match assess_tide_state(checkin) {
        TideState::StormSurge | TideState::RefugeDay => {
            (ExposureZone::Refugium, ContactWindow::new(0, 5))
        }
        TideState::Flooded => (ExposureZone::Spray, ContactWindow::new(1, 5)),
        TideState::DryExposed => (ExposureZone::Refugium, ContactWindow::new(0, 10)),
        TideState::Rising => (ExposureZone::HighIntertidal, ContactWindow::new(3, 10)),
        TideState::WorkableLowTide => {
            if checkin.energy >= 8 && checkin.exposure_appetite >= 8 && checkin.grief_intensity <= 5
            {
                (ExposureZone::LowIntertidal, ContactWindow::new(10, 25))
            } else if checkin.energy >= 6 && checkin.exposure_appetite >= 6 {
                (ExposureZone::MidIntertidal, ContactWindow::new(8, 20))
            } else {
                (ExposureZone::HighIntertidal, ContactWindow::new(5, 12))
            }
        }
    }
}

/// Describes an anchor or refuge resource.
#[derive(Debug, Clone, PartialEq)]
pub struct Holdfast {
    pub name: String,
    pub kind: HoldfastKind,
    pub instructions: String,
    pub uses: u32,
    pub helpful_reviews: u32,
    pub average_distress_delta: f32,
    pub available_today: bool,
}

impl Holdfast {
    pub fn new(
        name: impl Into<String>,
        kind: HoldfastKind,
        instructions: impl Into<String>,
    ) -> Self {
        Self {
            name: name.into(),
            kind,
            instructions: instructions.into(),
            uses: 0,
            helpful_reviews: 0,
            average_distress_delta: 0.0,
            available_today: true,
        }
    }

    pub fn with_stats(
        mut self,
        uses: u32,
        helpful_reviews: u32,
        average_distress_delta: f32,
    ) -> Self {
        self.uses = uses;
        self.helpful_reviews = helpful_reviews.min(uses);
        self.average_distress_delta = average_distress_delta;
        self
    }

    pub fn unavailable(mut self) -> Self {
        self.available_today = false;
        self
    }

    /// Effectiveness is evidence-weighted: observed helpfulness and distress
    /// reduction matter more than static preference, while availability matters.
    pub fn effectiveness_score(&self) -> f32 {
        let evidence = (self.uses as f32 / 5.0).min(1.0);
        let helpful_rate = if self.uses == 0 {
            0.45
        } else {
            self.helpful_reviews as f32 / self.uses as f32
        };
        let delta_score = ((self.average_distress_delta + 5.0) / 10.0).clamp(0.0, 1.0);
        let availability = if self.available_today { 1.0 } else { 0.35 };
        availability * (0.20 + evidence * (0.55 * helpful_rate + 0.25 * delta_score))
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HoldfastKind {
    GroundingObject,
    SupportPerson,
    Breath,
    Place,
    Routine,
    SensoryCue,
    ExitPhrase,
    Aftercare,
}

/// Return holdfasts sorted best-first by observed effectiveness.
pub fn rank_holdfasts(holdfasts: &[Holdfast]) -> Vec<Holdfast> {
    let mut ranked = holdfasts.to_vec();
    ranked.sort_by(|a, b| {
        b.effectiveness_score()
            .partial_cmp(&a.effectiveness_score())
            .unwrap_or(Ordering::Equal)
            .then_with(|| a.name.cmp(&b.name))
    });
    ranked
}

/// A safety route for non-clinical planning.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SafetyRoute {
    /// Continue with ordinary conservative planning.
    Continue,
    /// Suggest additional human/professional support; do not deepen exposure.
    ProfessionalSupport {
        reason: String,
        recommendation: String,
    },
    /// Immediate danger/self-harm markers: route to emergency/local crisis support.
    ImmediateSupport {
        reason: String,
        recommendation: String,
    },
}

/// Conservative text/flag router. It does not diagnose; it only decides whether
/// Tidepool should avoid practice planning and recommend external support.
pub fn route_safety(
    notes: &str,
    immediate_danger: bool,
    unable_to_function: bool,
    unsafe_relationship: bool,
) -> SafetyRoute {
    let lowered = notes.to_lowercase();
    let immediate_markers = [
        "kill myself",
        "suicide",
        "self-harm",
        "self harm",
        "end my life",
        "can't stay safe",
        "cannot stay safe",
        "immediate danger",
        "hurt myself",
        "hurt someone",
    ];
    if immediate_danger
        || immediate_markers
            .iter()
            .any(|marker| lowered.contains(marker))
    {
        return SafetyRoute::ImmediateSupport {
            reason: "self-harm or immediate danger marker detected".to_string(),
            recommendation: "Pause Tidepool planning and contact emergency services or a local crisis line now; if possible, stay near a trusted person until support arrives.".to_string(),
        };
    }

    let support_markers = [
        "abuse",
        "dissociation",
        "panic",
        "trauma",
        "can't function",
        "cannot function",
        "not sleeping for days",
        "complicated grief",
    ];
    if unable_to_function
        || unsafe_relationship
        || support_markers
            .iter()
            .any(|marker| lowered.contains(marker))
    {
        return SafetyRoute::ProfessionalSupport {
            reason: "higher-support marker detected".to_string(),
            recommendation: "Keep exposure in refugium/spray only and consider contacting a licensed professional, doctor, trusted advocate, or local support service.".to_string(),
        };
    }

    SafetyRoute::Continue
}

/// Risk levels for overexposure/desiccation and storm surge.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum RiskLevel {
    Low,
    Moderate,
    High,
    Critical,
}

/// A completed practice review.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Review {
    pub zone: ExposureZone,
    pub tolerability: Rating,
    pub meaning: Rating,
    pub distress_after: Rating,
    pub numbness_after: Rating,
    pub had_aftercare: bool,
    pub support_needed: bool,
}

impl Review {
    pub fn new(
        zone: ExposureZone,
        tolerability: Rating,
        meaning: Rating,
        distress_after: Rating,
        numbness_after: Rating,
        had_aftercare: bool,
        support_needed: bool,
    ) -> Self {
        Self {
            zone,
            tolerability: clamp_rating(tolerability),
            meaning: clamp_rating(meaning),
            distress_after: clamp_rating(distress_after),
            numbness_after: clamp_rating(numbness_after),
            had_aftercare,
            support_needed,
        }
    }
}

/// Assess overexposure/desiccation risk from recent reviews.
pub fn desiccation_risk(reviews: &[Review]) -> RiskLevel {
    if reviews.is_empty() {
        return RiskLevel::Low;
    }
    let recent = reviews.iter().rev().take(5);
    let mut score = 0u8;
    for review in recent {
        if review.zone >= ExposureZone::LowIntertidal {
            score += 2;
        } else if review.zone >= ExposureZone::MidIntertidal {
            score += 1;
        }
        if review.distress_after >= 8 || review.numbness_after >= 8 {
            score += 2;
        }
        if !review.had_aftercare {
            score += 1;
        }
        if review.support_needed {
            score += 1;
        }
    }
    match score {
        0..=3 => RiskLevel::Low,
        4..=6 => RiskLevel::Moderate,
        7..=10 => RiskLevel::High,
        _ => RiskLevel::Critical,
    }
}

/// Recommended route given safety and desiccation risk.
pub fn safety_route_for_plan(checkin: &CheckIn, reviews: &[Review]) -> SafetyRoute {
    let direct = route_safety(&checkin.notes, false, false, false);
    if !matches!(direct, SafetyRoute::Continue) {
        return direct;
    }
    match desiccation_risk(reviews) {
        RiskLevel::Critical => SafetyRoute::ProfessionalSupport {
            reason: "critical desiccation/overexposure pattern".to_string(),
            recommendation: "Stop deep exposure, use refuge/aftercare, and consider professional or trusted human support before continuing.".to_string(),
        },
        RiskLevel::High => SafetyRoute::ProfessionalSupport {
            reason: "high desiccation/overexposure pattern".to_string(),
            recommendation: "Step down to refugium or spray-zone practices and add support/aftercare.".to_string(),
        },
        _ => SafetyRoute::Continue,
    }
}

/// A generated boundary practice card.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BoundaryPlan {
    pub zone: ExposureZone,
    pub window: ContactWindow,
    pub action: String,
    pub stop_signal: String,
    pub aftercare: String,
    pub holdfast_names: Vec<String>,
    pub safety_note: String,
}

/// Generate a bounded, non-clinical practice plan.
pub fn generate_boundary_plan(
    topic: &str,
    checkin: &CheckIn,
    holdfasts: &[Holdfast],
    reviews: &[Review],
) -> BoundaryPlan {
    let safety = safety_route_for_plan(checkin, reviews);
    if let SafetyRoute::ImmediateSupport { recommendation, .. } = safety {
        return BoundaryPlan {
            zone: ExposureZone::Refugium,
            window: ContactWindow::new(0, 0),
            action: "Do not begin an exposure practice; seek immediate support.".to_string(),
            stop_signal: "Any danger or inability to stay safe.".to_string(),
            aftercare: recommendation,
            holdfast_names: vec![],
            safety_note: "Tidepool is not crisis support.".to_string(),
        };
    }

    let (mut zone, mut window) = classify_exposure_zone(checkin);
    if matches!(safety, SafetyRoute::ProfessionalSupport { .. }) {
        zone = ExposureZone::Spray.min(zone);
        window = ContactWindow::new(1, 5);
    }
    if repeated_high_distress(reviews) {
        zone = step_down_zone(zone);
        window = shorter_window(window);
    }

    let ranked = rank_holdfasts(holdfasts);
    let holdfast_names: Vec<String> = ranked.iter().take(3).map(|h| h.name.clone()).collect();
    if zone >= ExposureZone::LowIntertidal && holdfast_names.is_empty() {
        zone = ExposureZone::MidIntertidal;
        window = ContactWindow::new(5, 12);
    }

    let action = match zone {
        ExposureZone::Refugium => format!("Let '{topic}' rest today; choose a low-demand refuge action."),
        ExposureZone::Spray => format!("Make tiny contact with '{topic}' (touch, name, or view one item) and stop while still steady."),
        ExposureZone::HighIntertidal => format!("Spend a brief bounded moment with '{topic}' and name one feeling or boundary."),
        ExposureZone::MidIntertidal => format!("Work with one small part of '{topic}' only; keep the container narrow."),
        ExposureZone::LowIntertidal => format!("Use a planned low-tide window for deeper contact with one part of '{topic}', not the whole ocean."),
        ExposureZone::Subtidal => format!("Avoid unsupervised deep subtidal work with '{topic}'; choose a shallower container."),
    };

    BoundaryPlan {
        zone,
        window,
        action,
        stop_signal: "Stop at shaking, numbness, urgency to push through, or distress above 7/10.".to_string(),
        aftercare: "Return to refuge: water/tea, warmth, ordinary task, movement, or contact with a trusted person.".to_string(),
        holdfast_names,
        safety_note: "Non-clinical pacing only; not therapy, diagnosis, crisis response, or medical advice.".to_string(),
    }
}

/// A small trend report for review history.
#[derive(Debug, Clone, PartialEq)]
pub struct TrendScore {
    pub resilience_score: f32,
    pub average_tolerability: f32,
    pub average_meaning: f32,
    pub risk: RiskLevel,
    pub recommended_next_zone: ExposureZone,
}

pub fn review_trend(reviews: &[Review]) -> TrendScore {
    if reviews.is_empty() {
        return TrendScore {
            resilience_score: 0.0,
            average_tolerability: 0.0,
            average_meaning: 0.0,
            risk: RiskLevel::Low,
            recommended_next_zone: ExposureZone::Spray,
        };
    }
    let n = reviews.len() as f32;
    let avg_tol = reviews.iter().map(|r| r.tolerability as f32).sum::<f32>() / n;
    let avg_meaning = reviews.iter().map(|r| r.meaning as f32).sum::<f32>() / n;
    let avg_distress = reviews.iter().map(|r| r.distress_after as f32).sum::<f32>() / n;
    let risk = desiccation_risk(reviews);
    let resilience_score =
        ((avg_tol * 0.55 + avg_meaning * 0.30 + (10.0 - avg_distress) * 0.15) * 10.0).round()
            / 10.0;
    let last_zone = reviews
        .last()
        .map(|r| r.zone)
        .unwrap_or(ExposureZone::Spray);
    let recommended_next_zone = if repeated_high_distress(reviews) || risk >= RiskLevel::High {
        step_down_zone(last_zone)
    } else if avg_tol >= 7.5 && avg_distress <= 4.0 && last_zone < ExposureZone::MidIntertidal {
        step_up_zone(last_zone)
    } else {
        last_zone
    };
    TrendScore {
        resilience_score,
        average_tolerability: (avg_tol * 10.0).round() / 10.0,
        average_meaning: (avg_meaning * 10.0).round() / 10.0,
        risk,
        recommended_next_zone,
    }
}

pub fn repeated_high_distress(reviews: &[Review]) -> bool {
    reviews
        .iter()
        .rev()
        .take(2)
        .filter(|r| r.distress_after >= 8 || r.tolerability <= 3 || r.numbness_after >= 8)
        .count()
        >= 2
}

pub fn step_down_zone(zone: ExposureZone) -> ExposureZone {
    match zone {
        ExposureZone::Subtidal => ExposureZone::LowIntertidal,
        ExposureZone::LowIntertidal => ExposureZone::MidIntertidal,
        ExposureZone::MidIntertidal => ExposureZone::HighIntertidal,
        ExposureZone::HighIntertidal => ExposureZone::Spray,
        ExposureZone::Spray | ExposureZone::Refugium => ExposureZone::Refugium,
    }
}

pub fn step_up_zone(zone: ExposureZone) -> ExposureZone {
    match zone {
        ExposureZone::Refugium => ExposureZone::Spray,
        ExposureZone::Spray => ExposureZone::HighIntertidal,
        ExposureZone::HighIntertidal => ExposureZone::MidIntertidal,
        ExposureZone::MidIntertidal => ExposureZone::LowIntertidal,
        ExposureZone::LowIntertidal | ExposureZone::Subtidal => ExposureZone::LowIntertidal,
    }
}

fn shorter_window(window: ContactWindow) -> ContactWindow {
    ContactWindow::new(window.min_minutes.min(3), (window.max_minutes / 2).max(3))
}

/// Human-readable warning text for risk levels.
pub fn risk_warning(risk: RiskLevel) -> &'static str {
    match risk {
        RiskLevel::Low => "low desiccation risk: continue bounded practice with aftercare",
        RiskLevel::Moderate => "moderate desiccation risk: shorten exposure and strengthen refuge",
        RiskLevel::High => "high desiccation risk: step down to spray/refugium and add support",
        RiskLevel::Critical => {
            "critical desiccation risk: pause exposure and seek trusted/professional support"
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn calm_checkin() -> CheckIn {
        CheckIn::new(8, 4, 7, 8, 3, "sad but steady")
    }

    #[test]
    fn workable_low_tide_from_capacity_and_appetite() {
        assert_eq!(
            assess_tide_state(&calm_checkin()),
            TideState::WorkableLowTide
        );
    }

    #[test]
    fn storm_surge_from_low_energy_high_need() {
        let c = CheckIn::new(1, 9, 2, 1, 10, "overwhelmed");
        assert_eq!(assess_tide_state(&c), TideState::StormSurge);
    }

    #[test]
    fn flooded_limits_to_spray() {
        let c = CheckIn::new(4, 9, 4, 2, 8, "flooded");
        let (zone, window) = classify_exposure_zone(&c);
        assert_eq!(zone, ExposureZone::Spray);
        assert_eq!(window.max_minutes, 5);
    }

    #[test]
    fn low_tide_can_recommend_low_intertidal_not_subtidal() {
        let (zone, window) = classify_exposure_zone(&calm_checkin());
        assert_eq!(zone, ExposureZone::LowIntertidal);
        assert_eq!(window.max_minutes, 25);
    }

    #[test]
    fn immediate_safety_detects_self_harm_language() {
        let route = route_safety("I might kill myself", false, false, false);
        assert!(matches!(route, SafetyRoute::ImmediateSupport { .. }));
    }

    #[test]
    fn professional_support_detects_trauma_or_abuse() {
        let route = route_safety("panic and trauma escalation", false, false, false);
        assert!(matches!(route, SafetyRoute::ProfessionalSupport { .. }));
    }

    #[test]
    fn holdfast_ranking_uses_observed_effectiveness() {
        let weak =
            Holdfast::new("stone", HoldfastKind::GroundingObject, "hold it").with_stats(5, 1, -1.0);
        let strong = Holdfast::new("tea", HoldfastKind::Routine, "make tea").with_stats(6, 6, 3.0);
        let ranked = rank_holdfasts(&[weak, strong]);
        assert_eq!(ranked[0].name, "tea");
    }

    #[test]
    fn unavailable_holdfast_is_penalized() {
        let available =
            Holdfast::new("walk", HoldfastKind::Routine, "outside").with_stats(2, 1, 0.0);
        let unavailable = Holdfast::new("friend", HoldfastKind::SupportPerson, "call")
            .with_stats(8, 8, 5.0)
            .unavailable();
        let ranked = rank_holdfasts(&[unavailable, available]);
        assert_eq!(ranked[0].name, "walk");
    }

    #[test]
    fn deep_distress_without_aftercare_raises_risk() {
        let reviews = vec![
            Review::new(ExposureZone::LowIntertidal, 2, 5, 9, 8, false, true),
            Review::new(ExposureZone::LowIntertidal, 3, 4, 8, 9, false, true),
        ];
        assert!(desiccation_risk(&reviews) >= RiskLevel::High);
    }

    #[test]
    fn repeated_high_distress_steps_down_trend() {
        let reviews = vec![
            Review::new(ExposureZone::MidIntertidal, 2, 5, 9, 2, true, false),
            Review::new(ExposureZone::MidIntertidal, 3, 5, 8, 2, true, false),
        ];
        assert_eq!(
            review_trend(&reviews).recommended_next_zone,
            ExposureZone::HighIntertidal
        );
    }

    #[test]
    fn successful_splash_reviews_can_step_up_only_one_zone() {
        let reviews = vec![
            Review::new(ExposureZone::Spray, 8, 7, 2, 1, true, false),
            Review::new(ExposureZone::Spray, 9, 8, 2, 1, true, false),
        ];
        assert_eq!(
            review_trend(&reviews).recommended_next_zone,
            ExposureZone::HighIntertidal
        );
    }

    #[test]
    fn boundary_plan_includes_holdfasts_and_aftercare() {
        let holdfast = Holdfast::new("blue mug", HoldfastKind::GroundingObject, "hold it")
            .with_stats(3, 3, 2.0);
        let plan = generate_boundary_plan("Dad's toolbox", &calm_checkin(), &[holdfast], &[]);
        assert!(plan.action.contains("Dad's toolbox"));
        assert_eq!(plan.holdfast_names, vec!["blue mug"]);
        assert!(plan.safety_note.contains("not therapy"));
    }

    #[test]
    fn immediate_route_blocks_plan() {
        let c = CheckIn::new(5, 5, 5, 5, 5, "I cannot stay safe and might self harm");
        let plan = generate_boundary_plan("letters", &c, &[], &[]);
        assert_eq!(plan.window.max_minutes, 0);
        assert_eq!(plan.zone, ExposureZone::Refugium);
    }
}
