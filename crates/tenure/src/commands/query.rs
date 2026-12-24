//! `tenure query`: what is at a point, where a point lies along a street, and the distance and
//! walking time between two places, answered from a city directory without the server or the
//! simulation. `docs/specs/queries.md` specifies the queries.

use std::fmt::Write as _;
use std::path::PathBuf;

use serde_json::{Value, json};
use tenure_core::geom::Point;
use tenure_core::layers::PhysicalLayers;
use tenure_core::layers::position::Side;
use tenure_core::query::{
    self, DEFAULT_WALKING_SPEED, Lookup, Place, Waypoint, Where, parse_point,
};

use crate::city::load;
use crate::error::Error;
use crate::output::Output;

#[derive(clap::Args)]
pub struct Args {
    #[command(subcommand)]
    query: Query,
}

#[derive(clap::Subcommand)]
enum Query {
    /// List the features at a point.
    At {
        /// The city directory.
        city: PathBuf,
        /// The point, as x,y in decimetres.
        #[arg(allow_hyphen_values = true, value_parser = parse_point)]
        point: Point,
    },
    /// Find where a point lies along the nearest street, or along a given one.
    Along {
        /// The city directory.
        city: PathBuf,
        /// The point, as x,y in decimetres.
        #[arg(allow_hyphen_values = true, value_parser = parse_point)]
        point: Point,
        /// The street segment to measure along, rather than the nearest.
        #[arg(long)]
        street: Option<String>,
    },
    /// Find the shortest walk between two places, its distance and its walking time.
    Distance {
        /// The city directory.
        city: PathBuf,
        /// Where the walk starts: x,y for a point, `<segment>@<offset>` for a position along a
        /// street, or the identifier of a structure, parcel or street node.
        #[arg(allow_hyphen_values = true)]
        from: Place,
        /// Where the walk ends, written as the start is.
        #[arg(allow_hyphen_values = true)]
        to: Place,
        /// The walking speed, in metres an hour.
        #[arg(long, default_value_t = DEFAULT_WALKING_SPEED,
              value_parser = clap::value_parser!(u32).range(1..))]
        speed: u32,
        /// A kind of street segment to walk; repeat for several. Every kind is walked if none is
        /// given.
        #[arg(long = "kind")]
        kinds: Vec<String>,
    },
}

pub fn run(args: &Args) -> Result<Output, Error> {
    match &args.query {
        Query::At { city, point } => at(&load(city)?, *point),
        Query::Along {
            city,
            point,
            street,
        } => along(&load(city)?, *point, street.as_deref()),
        Query::Distance {
            city,
            from,
            to,
            speed,
            kinds,
        } => distance(&load(city)?, from, to, *speed, kinds),
    }
}

fn point_text(p: Point) -> String {
    format!("{},{}", p.x, p.y)
}

fn at(layers: &PhysicalLayers, point: Point) -> Result<Output, Error> {
    let features = Lookup::new(layers).at(point)?;
    let text = if features.is_empty() {
        format!("No features at {}", point_text(point))
    } else {
        features
            .iter()
            .map(|f| {
                let location = match f.location {
                    Where::Inside => "inside",
                    Where::Edge => "edge",
                    Where::On => "on",
                };
                format!("{} ({}, {location})", f.id, f.layer)
            })
            .collect::<Vec<_>>()
            .join("\n")
    };
    Ok(Output::new(
        json!({ "point": point, "features": features }),
        text,
    ))
}

fn along(layers: &PhysicalLayers, point: Point, street: Option<&str>) -> Result<Output, Error> {
    let along = query::along(layers, point, street)?;
    let side = match along.side {
        Side::Left => "left side",
        Side::Right => "right side",
        Side::Centre => "centre",
    };
    let text = format!(
        "{} at {} of {} dm, {side}, {} dm from the centreline",
        along.along, along.offset, along.length, along.distance
    );
    let mut json = json!({ "point": point });
    if let (Value::Object(map), Value::Object(fields)) = (&mut json, json!(along)) {
        map.extend(fields);
    }
    Ok(Output::new(json, text))
}

/// A time in seconds, as hours, minutes and seconds, leaving out leading parts that are zero.
fn duration(seconds: u64) -> String {
    let (h, m, s) = (seconds / 3600, seconds / 60 % 60, seconds % 60);
    if h > 0 {
        format!("{h} h {m} min {s} s")
    } else if m > 0 {
        format!("{m} min {s} s")
    } else {
        format!("{s} s")
    }
}

fn distance(
    layers: &PhysicalLayers,
    from: &Place,
    to: &Place,
    speed: u32,
    kinds: &[String],
) -> Result<Output, Error> {
    let kinds = (!kinds.is_empty()).then_some(kinds);
    let route = query::route(layers, from, to, kinds)?;
    let time = query::walking_time(route.distance, speed);
    let mut text = format!(
        "{} dm, {} at {speed} m an hour",
        route.distance,
        duration(time)
    );
    for step in &route.steps {
        let place = match &step.waypoint {
            Waypoint::Point { point } => point_text(*point),
            Waypoint::Position { along, offset } => format!("{along}@{offset}"),
            Waypoint::Node { node, by: Some(by) } => format!("{node} by {by}"),
            Waypoint::Node { node, by: None } => node.to_string(),
        };
        write!(text, "\n{:>8} dm  {place}", step.distance).expect("writing to a string succeeds");
    }
    Ok(Output::new(
        json!({
            "from": from.to_string(),
            "to": to.to_string(),
            "distance": route.distance,
            "time": time,
            "speed": speed,
            "steps": route.steps,
        }),
        text,
    ))
}
