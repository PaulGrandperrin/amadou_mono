use borsh::{BorshDeserialize, BorshSerialize};
use color_eyre::eyre;

use super::{matching_profile::MatchingProfile, query_sex_gender::QuerySexGender};

#[derive(BorshSerialize, BorshDeserialize, Debug, Clone, PartialEq)]
pub struct MatchingQuery {
  /// in meters
  pub search_distance: f64,
  /// inclusive
  pub birth_year_min: u16,
  /// inclusive
  pub birth_year_max: u16,

  pub sex_gender: QuerySexGender,
}

impl MatchingQuery {
  fn matches_ignoring_distance(&self, profile: &MatchingProfile) -> bool {
    self.sex_gender.matches(&profile.sex_gender)
      && profile.birth_year >= self.birth_year_min
      && profile.birth_year <= self.birth_year_max
  }

  pub fn reciprocal_match(
    this_query: &Self,
    this_profile: &MatchingProfile,
    other_query: &Self,
    other_profile: &MatchingProfile,
  ) -> eyre::Result<bool> {
    Ok(
      this_query.matches_ignoring_distance(other_profile)
        && other_query.matches_ignoring_distance(this_profile)
        && if let (Some(this_geo), Some(other_geo)) =
          (this_profile.geolocalisation, other_profile.geolocalisation)
        {
          let distance = h3o::LatLng::new(this_geo.0, this_geo.1)?
            .distance_m(h3o::LatLng::new(other_geo.0, other_geo.1)?);
          distance <= this_query.search_distance && distance <= other_query.search_distance
        } else {
          tracing::error!("recripocal matching without both geolocalisations");
          false
        },
    )
  }
}
