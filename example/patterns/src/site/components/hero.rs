use surfacekit::settings;
use surfacekit::ui::Tone;

settings! {
    pub struct Hero {
        "Heading" heading: String = "Hello".into(),
        "Tone" tone: Tone = Tone::Plain,
    }
}

crate::component!("hero", Hero, |hero: Hero, _| format!("<h1 class=sk-{}>{}</h1>", hero.tone.as_str(), hero.heading));
