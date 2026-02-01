use anyhow::{Result, bail};
use chrono::prelude::*;
use quick_xml::events::Event;
use quick_xml::reader::Reader;

#[derive(Debug, Default, Clone)]
pub struct Departure {
    pub line: String,
    pub destination: String,
    pub vehicle_type: String,
    pub timetable: DateTime<Utc>,
    pub estimated: Option<DateTime<Utc>>,
}

#[derive(Debug, Default)]
pub struct DepartureData {
    pub reference_time: DateTime<Utc>,
    pub stop_point_name: String,
    pub departures: Vec<Departure>,
}

enum ParseState {
    ResponseTimestamp,
    StopPointName,
    PtMode,
    PublishedLineName,
    DestinationText,
    TimetabledTime,
    EstimatedTime,
    None,
}

impl DepartureData {
    pub fn parse(xml: &str) -> Result<Self> {
        let mut reader = Reader::from_str(xml);
        reader.config_mut().trim_text(true);

        let mut state = ParseState::None;
        let mut departure = Departure::default();
        let mut in_text = false;

        let mut departures = DepartureData::default();

        loop {
            match reader.read_event() {
                Ok(Event::Start(e)) => match e.name().as_ref() {
                    b"siri:ResponseTimestamp" => state = ParseState::ResponseTimestamp,
                    b"trias:StopPointName" => state = ParseState::StopPointName,
                    b"trias:PtMode" => state = ParseState::PtMode,
                    b"trias:PublishedLineName" => state = ParseState::PublishedLineName,
                    b"trias:DestinationText" => state = ParseState::DestinationText,
                    b"trias:TimetabledTime" => state = ParseState::TimetabledTime,
                    b"trias:EstimatedTime" => state = ParseState::EstimatedTime,
                    b"trias:Text" => in_text = true,
                    _ => (),
                },

                Ok(Event::End(e)) => match e.name().as_ref() {
                    b"siri:ResponseTimestamp"
                    | b"trias:StopPointName"
                    | b"trias:PtMode"
                    | b"trias:PublishedLineName"
                    | b"trias:DestinationText"
                    | b"trias:TimetabledTime"
                    | b"trias:EstimatedTime" => state = ParseState::None,
                    b"trias:Text" => in_text = false,
                    b"trias:StopEvent" => {
                        departures.departures.push(departure);
                        departure = Departure::default();
                    }
                    _ => (),
                },

                Ok(Event::Text(e)) => {
                    let txt = e.decode()?.into_owned();

                    match (&state, in_text) {
                        (ParseState::ResponseTimestamp, _) => {
                            departures.reference_time = txt.parse::<DateTime<Utc>>()?
                        }
                        (ParseState::StopPointName, true)
                            if departures.stop_point_name.is_empty() =>
                        {
                            departures.stop_point_name = txt
                        }
                        (ParseState::PtMode, _) => departure.vehicle_type = txt,
                        (ParseState::PublishedLineName, true) => departure.line = txt,
                        (ParseState::DestinationText, true) => departure.destination = txt,
                        (ParseState::TimetabledTime, _) => {
                            departure.timetable = txt.parse::<DateTime<Utc>>()?
                        }
                        (ParseState::EstimatedTime, _) => {
                            departure.estimated = Some(txt.parse::<DateTime<Utc>>()?)
                        }
                        (_, _) => {}
                    }
                }

                Err(e) => bail!("Parse error at position {}: {e}", reader.error_position()),

                Ok(Event::Eof) => break,

                _ => (),
            }
        }

        Ok(departures)
    }
}

impl Departure {
    pub fn effective_time(&self) -> DateTime<Utc> {
        self.estimated.unwrap_or(self.timetable)
    }
}
