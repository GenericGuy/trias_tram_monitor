use std::fmt;

use anyhow::{Result, bail};
use quick_xml::events::Event;
use quick_xml::reader::Reader;

#[derive(Debug, Default, Clone)]
pub struct StopPoint {
    pub stop_point_ref: String,
    pub stop_point_name: String,
    pub location_name: String,
    pub probability: f32,
}

enum ParseState {
    StopPointRef,
    StopPointName,
    LocationName,
    Probability,
    None,
}

impl StopPoint {
    pub fn parse(xml: &str) -> Result<Vec<Self>> {
        let mut reader = Reader::from_str(xml);
        reader.config_mut().trim_text(true);

        let mut state = ParseState::None;
        let mut stop_point = StopPoint::default();
        let mut in_text = false;

        let mut stop_points = Vec::new();

        loop {
            match reader.read_event() {
                Ok(Event::Start(e)) => match e.name().as_ref() {
                    b"trias:StopPointRef" => state = ParseState::StopPointRef,
                    b"trias:StopPointName" => state = ParseState::StopPointName,
                    b"trias:LocationName" => state = ParseState::LocationName,
                    b"trias:Probability" => state = ParseState::Probability,
                    b"trias:Text" => in_text = true,
                    _ => (),
                },

                Ok(Event::End(e)) => match e.name().as_ref() {
                    b"trias:StopPointRef"
                    | b"trias:StopPointName"
                    | b"trias:LocationName"
                    | b"trias:Probability" => state = ParseState::None,
                    b"trias:Text" => in_text = false,
                    b"trias:LocationResult" => {
                        stop_points.push(stop_point);
                        stop_point = StopPoint::default();
                    }
                    _ => (),
                },

                Ok(Event::Text(e)) => {
                    let txt = e.decode()?.into_owned();

                    match (&state, in_text) {
                        (ParseState::StopPointRef, _) => stop_point.stop_point_ref = txt,
                        (ParseState::StopPointName, true) => stop_point.stop_point_name = txt,
                        (ParseState::LocationName, true) => stop_point.location_name = txt,
                        (ParseState::Probability, _) => {
                            stop_point.probability = txt.parse().unwrap_or_default()
                        }
                        (_, _) => {}
                    }
                }

                Err(e) => bail!("Parse error at position {}: {e}", reader.error_position()),

                Ok(Event::Eof) => break,

                _ => (),
            }
        }

        stop_points.sort_by(|a, b| b.probability.total_cmp(&a.probability));

        Ok(stop_points)
    }
}

impl fmt::Display for StopPoint {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}, {} => {}",
            self.location_name, self.stop_point_name, self.stop_point_ref
        )
    }
}
