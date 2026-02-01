use chrono::{DateTime, Local};
use serde::Serialize;
use std::collections::BTreeMap;

use crate::trias::departure::{Departure, DepartureData};

#[derive(Serialize, Clone)]
pub struct ApiResponse {
    pub station: String,
    pub updated: String,
    pub rows: Vec<ApiRow>,
    pub num_departures: usize,
}

#[derive(Serialize, Clone)]
pub struct ApiRow {
    pub line: String,
    pub destination: String,
    pub vehicle_type: String,
    pub departures: Vec<ApiDeparture>,
}

#[derive(Serialize, Clone)]
pub struct ApiDeparture {
    pub time_display: String,
    pub delay_mins: i64,
    pub is_absolute_time: bool,
}

impl ApiResponse {
    pub fn new(deps: &DepartureData, num_departures: usize, included_lines: &[String]) -> Self {
        Self {
            station: deps.stop_point_name.clone(),
            updated: DateTime::<Local>::from(deps.reference_time)
                .format("%H:%M:%S")
                .to_string(),
            rows: ApiResponse::process_departures(deps, num_departures, included_lines),
            num_departures: num_departures,
        }
    }

    fn process_departures(
        deps: &DepartureData,
        num_departures: usize,
        included_lines: &[String],
    ) -> Vec<ApiRow> {
        // Order entries by (line, destination, vehicle_type)
        let mut map: BTreeMap<(&str, &str, &str), Vec<&Departure>> = BTreeMap::new();

        for dep in &deps.departures {
            if !included_lines.is_empty() && !included_lines.contains(&dep.line) {
                continue;
            }

            let key = (
                dep.line.as_str(),
                dep.destination.as_str(),
                dep.vehicle_type.as_str(),
            );
            map.entry(key).or_default().push(dep);
        }

        let mut rows: Vec<ApiRow> = vec![];

        for ((line, destination, vehicle_type), mut departures) in map {
            // Ensure departures are sorted by time
            departures.sort_by(|a, b| a.effective_time().cmp(&b.effective_time()));

            // Get and format departures
            let mut formatted_departures: Vec<ApiDeparture> = Vec::with_capacity(num_departures);

            for &dep in departures.iter().take(num_departures) {
                let remaining = (dep.effective_time() - deps.reference_time).num_minutes();
                let delay = dep
                    .estimated
                    .map_or(0, |est| (est - dep.timetable).num_minutes());

                let (time_display, is_absolute) = if remaining > 60 {
                    (
                        DateTime::<Local>::from(dep.effective_time())
                            .format("%H:%M")
                            .to_string(),
                        true,
                    )
                } else {
                    (remaining.to_string(), false)
                };

                formatted_departures.push(ApiDeparture {
                    time_display: time_display,
                    delay_mins: delay,
                    is_absolute_time: is_absolute,
                });
            }

            rows.push(ApiRow {
                line: line.to_string(),
                destination: destination.to_string(),
                vehicle_type: vehicle_type.to_string(),
                departures: formatted_departures,
            });
        }

        rows
    }
}
