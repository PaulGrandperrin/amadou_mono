use std::str::FromStr;

use borsh::{BorshDeserialize, BorshSerialize};
use color_eyre::eyre::{self, bail};

#[derive(BorshSerialize, BorshDeserialize, Debug, Clone, Copy, PartialEq)]
pub enum MatchingPage {
  /// returns the same page as the previous request
  Current,
  /// returns the next page of results
  Next,
}

impl FromStr for MatchingPage {
  type Err = eyre::Report;

  fn from_str(s: &str) -> Result<Self, Self::Err> {
    match s.chars().next() {
      Some('c' | 'C') => Ok(Self::Current),
      Some('n' | 'N') => Ok(Self::Next),
      _ => {
        bail!("Invalid MatchingPage value: {}", s);
      }
    }
  }
}
