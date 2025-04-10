use std::str::FromStr;

use borsh::{BorshDeserialize, BorshSerialize};
use color_eyre::eyre::{self, bail};
use nestify::nest;

use super::profile_sex_gender::{ProfileBirthSex, ProfileGender, ProfileSexGender};

nest! {
  #[derive(BorshSerialize, BorshDeserialize, Debug, Clone, PartialEq)]*
  pub struct QuerySexGender {
    pub birth_sex: pub struct QueryBirthSex {
      pub female: bool,
      pub male: bool,
      pub other_or_unspecified: bool,
    },
    pub gender: pub struct QueryGender {
      pub female: bool,
      pub male: bool,
      pub other_or_unspecified: bool,
    }
  }
}

impl QuerySexGender {
  pub fn matches(&self, profile: &ProfileSexGender) -> bool {
    (match profile.birth_sex {
      ProfileBirthSex::Female => self.birth_sex.female,
      ProfileBirthSex::Male => self.birth_sex.male,
      ProfileBirthSex::OtherOrUnspecified => self.birth_sex.other_or_unspecified,
    }) && (match profile.gender {
      ProfileGender::Female => self.gender.female,
      ProfileGender::Male => self.gender.male,
      ProfileGender::OtherOrUnspecified => self.gender.other_or_unspecified,
    })
  }
}

impl FromStr for QuerySexGender {
  type Err = eyre::Report;

  fn from_str(s: &str) -> Result<Self, Self::Err> {
    let mut parts = s.split(',');

    // Parse birth_sex preferences
    let birth_sex = parts.next().map(|str| QueryBirthSex {
      female: str.contains('F'),
      male: str.contains('M'),
      other_or_unspecified: str.contains('O'),
    });

    // Parse gender preferences
    let gender = parts.next().map(|str| QueryGender {
      female: str.contains('F'),
      male: str.contains('M'),
      other_or_unspecified: str.contains('O'),
    });

    // Make sure there are no extra parts
    if let (Some(birth_sex), Some(gender), None) = (birth_sex, gender, parts.next()) {
      Ok(Self { birth_sex, gender })
    } else {
      bail!("invalid QuerySexGender format");
    }
  }
}
