use borsh::{BorshDeserialize, BorshSerialize};

use super::profile_sex_gender::ProfileSexGender;

#[derive(BorshSerialize, BorshDeserialize, Debug, Clone, PartialEq)]
pub struct MatchingProfile {
  pub birth_year: u16,
  pub sex_gender: ProfileSexGender,
  pub geolocalisation: Option<(f64, f64)>,
}
