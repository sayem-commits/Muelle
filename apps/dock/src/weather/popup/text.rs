use muelle_config::Language;

pub struct Text {
    pub hours: &'static str,
    pub hourly: &'static str,
    pub days: &'static str,
    pub today: &'static str,
    pub now: &'static str,
    pub feels: &'static str,
    pub wind: &'static str,
    pub offline: &'static str,
    pub rain: &'static str,
}
pub fn text(_language: Language) -> Text {
    let [hourly, days, today, now, feels, wind, rain, offline] = [
        "Next hours",
        "Next days",
        "Today",
        "Now",
        "Feels like",
        "Wind",
        "Rain",
        "Offline",
    ];
    Text {
        hours: "Hourly",
        hourly,
        days,
        today,
        now,
        feels,
        wind,
        rain,
        offline,
    }
}
