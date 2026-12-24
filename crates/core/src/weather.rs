//! The weather in the chosen city, from Open-Meteo.com. This is the only thing Riwaq ever asks the internet for,
//! and only while the weather widget is on. The system's own curl does the asking, so nothing extra stays in memory.
use crate::{paths, state, state::City};
use anyhow::{ensure, Context, Result};
use serde::{Deserialize, Serialize};
use std::process::{Command, Stdio};

/// Seconds until the weather is asked for again.
pub const EVERY: i64 = 3600;
/// Seconds after which it is too old to show.
const OLD: i64 = 3 * 3600;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Weather {
    /// When it was fetched, in seconds since 1970, and for which place.
    pub at: i64,
    pub lat: f64,
    pub lon: f64,
    /// Always Celsius here.
    pub temp: f64,
    pub high: f64,
    pub low: f64,
    pub code: u8,
}

/// About ten kilometres, close enough for the weather and no more exact than it has to be.
fn near(v: f64) -> f64 {
    (v * 10.0).round() / 10.0
}

impl Weather {
    pub fn load() -> Option<Weather> {
        state::read_json(&paths::weather_file()).ok()
    }
    fn is_for(&self, c: &City) -> bool {
        self.lat == near(c.lat) && self.lon == near(c.lon)
    }
    /// Whether it can be shown for this city now. A clock that was set back counts as too old.
    pub fn shows(&self, c: &City, now: i64) -> bool {
        self.is_for(c) && (0..OLD).contains(&(now - self.at))
    }
    pub fn fresh(&self, c: &City, now: i64) -> bool {
        self.is_for(c) && (0..EVERY).contains(&(now - self.at))
    }
    /// Seconds until it is time to ask again.
    pub fn next(&self, c: &City, now: i64) -> Option<i64> {
        self.fresh(c, now).then(|| self.at + EVERY - now)
    }
    pub fn words(&self) -> &'static str {
        words(self.code)
    }
}

/// `28°`, in the unit the person chose.
pub fn degrees(celsius: f64, fahrenheit: bool) -> String {
    let v = if fahrenheit { celsius * 1.8 + 32.0 } else { celsius }.round() as i32;
    format!("{}{}°", if v < 0 { "−" } else { "" }, v.abs())
}

/// The weather codes of the World Meteorological Organization that Open-Meteo uses.
pub fn words(code: u8) -> &'static str {
    match code {
        0 => "Clear sky",
        1 => "Mostly clear",
        2 => "Partly cloudy",
        3 => "Cloudy",
        45 | 48 => "Fog",
        51 | 53 | 55 => "Drizzle",
        56 | 57 | 66 | 67 => "Freezing rain",
        61 => "Light rain",
        63 => "Rain",
        65 => "Heavy rain",
        71 => "Light snow",
        73 | 77 => "Snow",
        75 => "Heavy snow",
        80 | 81 => "Rain showers",
        82 => "Heavy showers",
        85 | 86 => "Snow showers",
        95 | 96 | 99 => "Thunderstorm",
        _ => "Weather",
    }
}

fn url(c: &City) -> String {
    format!(
        "https://api.open-meteo.com/v1/forecast?latitude={:.1}&longitude={:.1}&current=temperature_2m,weather_code&daily=temperature_2m_max,temperature_2m_min&timezone=auto&forecast_days=1",
        near(c.lat.clamp(-90.0, 90.0)),
        near(c.lon.clamp(-180.0, 180.0))
    )
}

#[derive(Deserialize)]
struct Answer {
    current: Current,
    daily: Daily,
}
#[derive(Deserialize)]
struct Current {
    temperature_2m: f64,
    weather_code: u8,
}
#[derive(Deserialize)]
struct Daily {
    temperature_2m_max: Vec<f64>,
    temperature_2m_min: Vec<f64>,
}

fn read(json: &[u8], c: &City, now: i64) -> Result<Weather> {
    let a: Answer = serde_json::from_slice(json).context("the weather could not be read")?;
    let first = |v: &[f64]| v.first().copied().context("the weather has no day");
    Ok(Weather {
        at: now,
        lat: near(c.lat),
        lon: near(c.lon),
        temp: a.current.temperature_2m,
        high: first(&a.daily.temperature_2m_max)?,
        low: first(&a.daily.temperature_2m_min)?,
        code: a.current.weather_code,
    })
}

/// Asks once and keeps the answer in Riwaq's folder. Takes up to 20 seconds when the connection is bad.
pub fn fetch(c: &City) -> Result<Weather> {
    #[cfg(windows)]
    let mut cmd = {
        use std::os::windows::process::CommandExt;
        // the one that comes with Windows, and without a black window
        let root = std::env::var_os("SystemRoot").unwrap_or_else(|| "C:\\Windows".into());
        let mut cmd = Command::new(std::path::Path::new(&root).join("System32").join("curl.exe"));
        cmd.creation_flags(0x0800_0000);
        cmd
    };
    #[cfg(target_os = "macos")]
    let mut cmd = Command::new("/usr/bin/curl");
    #[cfg(not(any(windows, target_os = "macos")))]
    let mut cmd = Command::new("curl");
    // an AppImage points this at its own libraries, which are not meant for the system's programs
    #[cfg(target_os = "linux")]
    cmd.env_remove("LD_LIBRARY_PATH");
    let out = cmd
        .args(["-q", "--silent", "--fail", "--proto", "=https", "--max-time", "20", "--max-filesize", "100000", "--user-agent", concat!("Riwaq/", env!("CARGO_PKG_VERSION"))])
        .arg(url(c))
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .context("curl could not be started")?;
    ensure!(out.status.success(), "Open-Meteo.com did not answer");
    let w = read(&out.stdout, c, chrono::Utc::now().timestamp())?;
    state::write_json(&paths::weather_file(), &w)?;
    Ok(w)
}

#[cfg(test)]
mod tests {
    use super::*;
    const ANSWER: &str = r#"{"latitude":23.8,"longitude":90.4,"timezone":"Asia/Dhaka","current":{"time":"2026-12-25T05:45","interval":900,"temperature_2m":14.6,"weather_code":45},"daily":{"time":["2026-12-25"],"temperature_2m_max":[25.4],"temperature_2m_min":[13.5]}}"#;
    #[test]
    fn an_answer_is_read_and_grows_old() {
        let c = City::default();
        let w = read(ANSWER.as_bytes(), &c, 1000).unwrap();
        assert_eq!((w.words(), degrees(w.temp, false).as_str(), degrees(w.high, true).as_str()), ("Fog", "15°", "78°"));
        assert_eq!((w.next(&c, 1600), w.next(&c, 4600)), (Some(3000), None));
        assert!(w.shows(&c, 4600) && !w.shows(&c, 1000 + OLD) && !w.shows(&c, 900));
        assert!(!w.shows(&City { name: "London".into(), lat: 51.51, lon: -0.13 }, 1600));
        assert!(read(b"{\"error\":true}", &c, 0).is_err());
    }
    #[test]
    fn only_a_rounded_place_is_sent() {
        assert!(url(&City::default()).contains("latitude=23.8&longitude=90.4&"));
        assert_eq!((degrees(-0.4, false).as_str(), degrees(-3.0, false).as_str()), ("0°", "−3°"));
    }
    /// Needs the internet: `cargo test -p riwaq-core -- --ignored`
    #[test]
    #[ignore]
    fn the_source_still_answers() {
        std::env::set_var("RIWAQ_HOME", std::env::temp_dir().join("riwaq-weather-test"));
        let w = fetch(&City::default()).unwrap();
        println!("Dhaka now: {} {}, high {}, low {}", degrees(w.temp, false), w.words(), degrees(w.high, false), degrees(w.low, false));
        assert!((-10.0..55.0).contains(&w.temp) && w.words() != "Weather" && Weather::load() == Some(w));
    }
}
