use color_eyre::eyre;
use h3o::{CellIndex, LatLng, Resolution};

pub fn coords_to_h3prefix(lat: f64, lng: f64) -> eyre::Result<Vec<u8>> {
  let coords = LatLng::new(lat, lng)?;
  let cell = coords.to_cell(Resolution::Eight);
  Ok(cell.into_prefix_notation())
}

trait CellIndexIntoPrefixNotation {
  fn into_prefix_notation(self) -> Vec<u8>;
  const BASE_CELL_MASK: u64 = u64::MAX >> (u64::BITS - 7);
  const DIGIT_MASK: u64 = u64::MAX >> (u64::BITS - 3);
}

impl CellIndexIntoPrefixNotation for CellIndex {
  fn into_prefix_notation(self) -> Vec<u8> {
    let cell: u64 = self.into();
    let resolution: u8 = self.resolution().into();
    let base_cell = (cell >> (3 * 15)) & Self::BASE_CELL_MASK;

    let mut digits = Vec::with_capacity(resolution as usize + 1);
    digits.push(base_cell as u8);

    for i in 1..=resolution {
      let digit = ((cell >> (3 * (15 - i))) & Self::DIGIT_MASK) as u8;
      digits.push(digit);
    }

    digits
  }
}

const COS_ONE_SIXTH_OF_PI: f64 = 0.8660254; // float::cos() is not const..

trait HexGridInradius {
  /// computes the inradius (radius of the inscribed circle) of the k^th hexagonal ring
  fn inradius_m(self, k: u8) -> f64;
}

impl HexGridInradius for Resolution {
  fn inradius_m(self, k: u8) -> f64 {
    if k % 2 == 0 {
      // even
      self.edge_length_m() * (COS_ONE_SIXTH_OF_PI + (k * 3 / 2) as f64) // not exact, but good enough approximation. exact at k=0, overestimates slightly as k gets bigger; for the opposite behavior, replace COS_ONE_SIXTH_OF_PI by 0.5
    } else {
      // odd
      self.edge_length_m() * (k.div_ceil(2) * 3 - 1) as f64 // exact
    }
  }
}

/// finds the smallest hexagonal k-ring which fully encompasses the search radius from anywhere on the center hexagon
fn radius_to_k(
  search_radius_m: f64, // in meters // TODO use radians
  resolution: Resolution,
) -> u8 {
  #[expect(
    clippy::expect_used,
    reason = "TODO: replace unbounded (0..).find() with checked calculation so huge radius cannot panic on u8 overflow"
  )]
  (0..)
    .find(|k| resolution.inradius_m(*k) > search_radius_m + resolution.edge_length_m() /* to take into account that the center of the search radius could be anywhere on the central hexagon */)
    .expect("the list of k has no higher bound so a match is certain")
}

pub fn cap_to_cells_and_min_distances(
  center: LatLng,
  search_radius_m: f64, // in meters // TODO use radians
  resolution: Resolution,
) -> impl Iterator<Item = (CellIndex, f64)> {
  let k = radius_to_k(search_radius_m, resolution);
  let center_cell = center.to_cell(resolution);
  let cells = center_cell.grid_disk::<Vec<_>>(k as u32);

  cells.into_iter().filter_map(move |cell| {
    let cell_center = LatLng::from(cell);
    let min_distance = center.distance_m(cell_center) - resolution.edge_length_m();
    (min_distance < search_radius_m).then_some((cell, min_distance))
  })
}

pub fn distance_search_to_geo_prefixes_and_min_distances(
  lat: f64,
  lng: f64,
  distance: f64,
) -> eyre::Result<impl Iterator<Item = (Vec<u8>, f64)>> {
  let coord = LatLng::new(lat, lng)?;
  Ok(
    cap_to_cells_and_min_distances(coord, distance, Resolution::Eight)
      .map(|(c, d)| (CellIndexIntoPrefixNotation::into_prefix_notation(c), d)),
  )
}
