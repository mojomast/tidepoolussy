use clap::{Parser, Subcommand};
use tidepool::{assess_tide_state, classify_exposure_zone, CheckIn};

#[derive(Parser)]
#[command(name = "tidepool")]
#[command(about = "Non-clinical intertidal ecology models for grief boundary practice")]
struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Subcommand)]
enum Commands {
    /// Assess tide state and recommended exposure zone from a check-in.
    Assess {
        #[arg(long, default_value_t = 5)]
        energy: u8,
        #[arg(long, default_value_t = 5)]
        grief: u8,
        #[arg(long, default_value_t = 5)]
        social: u8,
        #[arg(long, default_value_t = 5)]
        appetite: u8,
        #[arg(long, default_value_t = 5)]
        recovery: u8,
        #[arg(long, default_value = "")]
        notes: String,
    },
}

fn main() {
    let cli = Cli::parse();
    match cli.command {
        Some(Commands::Assess {
            energy,
            grief,
            social,
            appetite,
            recovery,
            notes,
        }) => {
            let checkin = CheckIn::new(energy, grief, social, appetite, recovery, notes);
            let tide = assess_tide_state(&checkin);
            let (zone, window) = classify_exposure_zone(&checkin);
            println!("tide: {}", tide.label());
            println!("zone: {}", zone.label());
            println!(
                "window: {}-{} minutes",
                window.min_minutes, window.max_minutes
            );
        }
        None => {
            println!("Tidepool library: non-clinical exposure/refuge pacing. Run `tidepool assess --help` for a check-in.");
        }
    }
}
