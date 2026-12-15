#![expect(
  clippy::expect_used,
  reason = "TODO: propagate CLI arg parsing errors via `?` in example binary"
)]

use amadou_server::persistence::geospatial;
use color_eyre::eyre;
use h3o::{LatLng, Resolution};

fn main() -> eyre::Result<()> {
  let args: Vec<String> = std::env::args().collect();
  if args.len() != 5 {
    eprintln!(
      "Usage: {} <latitude> <longitude> <resolution> <search_radius>",
      args[0]
    );
    std::process::exit(1);
  }
  let latitude: f64 = args[1].parse().expect("latitude must be a float");
  let longitude: f64 = args[2].parse().expect("longitude must be a float");
  let resolution: u8 = args[3].parse().expect("resolution must be an integer");
  let search_radius: f64 = args[4].parse().expect("search_radius must be a float");

  let coord = LatLng::new(latitude, longitude).expect("valid coord");

  let cells = geospatial::cap_to_cells_and_min_distances(
    coord,
    search_radius,
    Resolution::try_from(resolution)?,
  );
  // let cells = CellIndex::compact(cells)?;

  let cells_concat = cells
    .map(|(c, _)| c.to_string())
    .collect::<Vec<_>>()
    .join(",");
  println!("{}", cells_concat);

  Ok(())
}
