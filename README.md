# Tidepool

Tidepool is a small Rust library for **non-clinical grief, boundary, and emotional exposure practice** using intertidal ecology as a pacing metaphor. It models tides, exposure zones, holdfasts, refugia, desiccation risk, and boundary practice plans without cloud services, AI journaling, diagnosis, or treatment claims.

This crate is intentionally conservative: retreat is treated as part of the tide cycle, not as failure.

## Safety boundaries

Tidepool is **not** therapy, diagnosis, crisis intervention, trauma treatment, exposure-treatment protocol, or medical advice. It does not claim to treat grief, depression, anxiety, PTSD, or any medical condition.

If inputs mention self-harm, suicide, inability to stay safe, immediate danger, or intent to harm someone, Tidepool routes to `SafetyRoute::ImmediateSupport` and recommends contacting emergency services or local crisis support immediately. If inputs suggest abuse, dissociation, panic escalation, trauma escalation, complicated grief, or inability to function, Tidepool recommends keeping practices shallow and considering licensed/professional or trusted human support.

## Core concepts

- **Tide state**: a current rhythm/capacity assessment from energy, grief intensity, social capacity, exposure appetite, and recovery need.
- **Exposure zones**: `Refugium`, `Spray`, `HighIntertidal`, `MidIntertidal`, `LowIntertidal`, and `Subtidal` analogs with safe contact windows.
- **Holdfasts**: anchors such as objects, people, breath practices, routines, sensory cues, places, or exit phrases; ranked by observed usefulness.
- **Desiccation risk**: overexposure risk from repeated deep sessions, high distress/numbness, missing aftercare, and support-needed reviews.
- **Boundary plans**: bounded practice cards with a zone, timebox, action, stop signal, aftercare, holdfasts, and safety note.

## Install / build

```bash
cargo install --path .
# or
cargo build --release
```

The package includes a thin optional CLI for quick check-ins, while core logic lives in `src/lib.rs`.

## CLI usage

```bash
tidepool assess --energy 8 --grief 4 --social 7 --appetite 8 --recovery 3 --notes "sad but steady"
```

Example output:

```text
tide: workable low tide
zone: low intertidal
window: 10-25 minutes
```

## Library usage

```rust
use tidepool::{
    CheckIn, Holdfast, HoldfastKind, Review, ExposureZone,
    assess_tide_state, classify_exposure_zone, generate_boundary_plan,
    rank_holdfasts, review_trend,
};

let checkin = CheckIn::new(
    8, // energy
    4, // grief intensity
    7, // social capacity
    8, // exposure appetite
    3, // recovery need
    "sad but steady",
);

let tide = assess_tide_state(&checkin);
let (zone, window) = classify_exposure_zone(&checkin);

let holdfasts = vec![
    Holdfast::new("blue mug", HoldfastKind::GroundingObject, "hold it and feel warmth")
        .with_stats(5, 4, 2.0),
    Holdfast::new("threshold walk", HoldfastKind::Routine, "walk to the door and back")
        .with_stats(3, 3, 1.5),
];

let ranked = rank_holdfasts(&holdfasts);

let reviews = vec![
    Review::new(ExposureZone::Spray, 8, 7, 2, 1, true, false),
];
let trend = review_trend(&reviews);

let plan = generate_boundary_plan("Dad's toolbox", &checkin, &ranked, &reviews);

println!("{:?} {:?} {:?} {:?}", tide, zone, window, trend.recommended_next_zone);
println!("{}", plan.action);
```

## Rule examples

- Storm-surge or flooded states restrict practice to refugium/spray-zone actions.
- Repeated high-distress reviews step the next exposure down one zone.
- Repeated tolerable shallow sessions may step up one zone, never automatically to deep/subtidal.
- Deep exposure without holdfasts or aftercare is discouraged or stepped down.
- High desiccation risk produces safety routing and recommends refuge/support.
- Self-harm or immediate danger language blocks planning and routes to immediate support.

## Testing

```bash
cargo fmt
cargo test
cargo build --release
```

The crate includes unit tests for the rule engine and integration tests for the CLI.

## Dependency profile

Runtime dependencies are minimal. `clap` is used only for the thin CLI already present in the scaffold; the library itself uses Rust standard library types and rule logic.
