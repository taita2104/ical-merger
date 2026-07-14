use eyre::Context;
use ical_merger::lib::{
    calendar::{filter_future_days, sources_to_merged_calendar},
    config::Config,
};

#[tokio::main]
async fn main() -> eyre::Result<()> {
    dotenvy::dotenv().ok();
    let config = envy::from_env::<Config>().wrap_err("cannot get config from env")?;

    let mut calendar = sources_to_merged_calendar(config.sources()?, &config.tz_offsets).await?;

    if let Some(days_limit) = config.future_days_limit {
        calendar = filter_future_days(calendar, days_limit);
    }

    println!("{calendar}");

    Ok(())
}
