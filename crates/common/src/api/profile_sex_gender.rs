use std::str::FromStr;

use borsh::{BorshDeserialize, BorshSerialize};
use color_eyre::eyre::{self, bail};

#[derive(BorshSerialize, BorshDeserialize, Debug, Clone, PartialEq)]
pub struct ProfileSexGender {
  pub birth_sex: ProfileBirthSex,
  pub gender: ProfileGender,
}

#[derive(BorshSerialize, BorshDeserialize, Debug, Clone, PartialEq)]
#[borsh(use_discriminant = true)]
pub enum ProfileBirthSex {
  Female = 0,
  Male = 1,
  OtherOrUnspecified = 2,
}

#[derive(BorshSerialize, BorshDeserialize, Debug, Clone, PartialEq)]
#[borsh(use_discriminant = true)]
pub enum ProfileGender {
  Female = 0,
  Male = 1,
  OtherOrUnspecified = 2,
}

impl FromStr for ProfileSexGender {
  type Err = eyre::Report;

  fn from_str(s: &str) -> Result<Self, Self::Err> {
    Ok(match s {
      "FF" => Self {
        birth_sex: ProfileBirthSex::Female,
        gender: ProfileGender::Female,
      },
      "FM" => Self {
        birth_sex: ProfileBirthSex::Female,
        gender: ProfileGender::Male,
      },
      "FO" => Self {
        birth_sex: ProfileBirthSex::Female,
        gender: ProfileGender::OtherOrUnspecified,
      },
      "MF" => Self {
        birth_sex: ProfileBirthSex::Male,
        gender: ProfileGender::Female,
      },
      "MM" => Self {
        birth_sex: ProfileBirthSex::Male,
        gender: ProfileGender::Male,
      },
      "MO" => Self {
        birth_sex: ProfileBirthSex::Male,
        gender: ProfileGender::OtherOrUnspecified,
      },
      "OF" => Self {
        birth_sex: ProfileBirthSex::OtherOrUnspecified,
        gender: ProfileGender::Female,
      },
      "OM" => Self {
        birth_sex: ProfileBirthSex::OtherOrUnspecified,
        gender: ProfileGender::Male,
      },
      "OO" => Self {
        birth_sex: ProfileBirthSex::OtherOrUnspecified,
        gender: ProfileGender::OtherOrUnspecified,
      },
      _ => {
        bail!("invalid ProfileSexGender format");
      }
    })
  }
}
