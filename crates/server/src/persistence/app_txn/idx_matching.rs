use std::f64::consts::PI;

use amadou_common_lib::{
  api::{
    markers::UserId,
    matching_page::MatchingPage,
    matching_profile::MatchingProfile,
    matching_query::MatchingQuery,
    profile_sex_gender::{ProfileBirthSex, ProfileGender, ProfileSexGender},
    query_sex_gender::{QueryBirthSex, QueryGender, QuerySexGender},
    rpc::MatchingPageResult,
  },
  newtypes::bytes_of::BytesOf,
};
use borsh::{BorshDeserialize, BorshSerialize};
use color_eyre::eyre::{self, bail, OptionExt};
use foundationdb::tuple::{self, TuplePack, TupleUnpack};
use h3o::{CellIndex, LatLng, Resolution};
use num_derive::{FromPrimitive, ToPrimitive};
use num_traits::{FromPrimitive, ToPrimitive};
use rand::{rngs::Xoshiro256PlusPlus, RngExt, SeedableRng};

use crate::{
  crypto::perm64bits::{permute, KEY_SIZE as PERM64_KEY_SIZE},
  persistence::{app_txn::AppTxn, geospatial, traits::TxnTrait},
};

const GEOPERM_KEY: [u8; PERM64_KEY_SIZE] = [
  0xe5, 0x20, 0x71, 0xb5, 0x48, 0x20, 0xf5, 0xb8, 0x35, 0xd5, 0x39, 0x60, 0x8b, 0x4a, 0x08, 0x11,
];

const MAX_SEARCHED_CELL: f64 = 100.0;
/// at Resolution 4, the hexagonal cicumradius ~= 25km and area ~= 1600km2, good for distance search of a few hundred kms
const RESOLUTION_COARSEST: Resolution = Resolution::Four;
/// at Resoltion 8, the hexagonal cicumradius ~= 500m and area ~= 0.66km2, good for distance search of a few kms
const RESOLUTION_FINEST: Resolution = Resolution::Eight;

const MATCHING_GET_RANGE_LIMIT: usize = 10; // TODO(prod): change to a higher value

impl<T: TxnTrait> AppTxn<T> {
  fn set_user_matching_pagination_state(
    &self,
    user_id: &BytesOf<UserId>,
    state: Option<UserMatchingPaginationState>,
    page: MatchingPage,
  ) {
    if let Some(state) = state {
      #[expect(
        clippy::expect_used,
        reason = "TODO: propagate borsh serialization error or return Result from set_user_matching_pagination_state"
      )]
      let packed = borsh::to_vec(&state).expect("serializable");
      self.inner.set(
        &("user_id", user_id.as_ref()),
        &(
          "matching",
          "pagination_state",
          if page == MatchingPage::Current {
            "current"
          } else {
            "next"
          },
        ),
        &packed,
      );
    } else {
      self.inner.delete(
        &("user_id", user_id.as_ref()),
        &(
          "matching",
          "pagination_state",
          if page == MatchingPage::Current {
            "current"
          } else {
            "next"
          },
        ),
      );
    }
  }

  async fn get_user_matching_pagination_state(
    &self,
    user_id: &BytesOf<UserId>,
    page: MatchingPage,
  ) -> eyre::Result<Option<UserMatchingPaginationState>> {
    self
      .inner
      .get_with_conv_res(
        &("user_id", user_id.as_ref()),
        &(
          "matching",
          "pagination_state",
          if page == MatchingPage::Current {
            "current"
          } else {
            "next"
          },
        ),
        |v: Vec<u8>| borsh::from_slice(&v),
      )
      .await
  }

  pub async fn update_idx_matching_before(
    &self,
    user_id: &BytesOf<UserId>,
  ) -> eyre::Result<UpdateIdxSearchState> {
    Ok(UpdateIdxSearchState {
      user_id: user_id.to_owned(),
      matching_profile: self.get_user_matching_profile(user_id).await?,
      matching_query: self.get_user_matching_query(user_id).await?,
    })
  }

  fn delete_idx_entry(
    &self,
    user_id: &BytesOf<UserId>,
    matching_profile: &MatchingProfile,
    matching_query: &MatchingQuery,
  ) -> eyre::Result<()> {
    if let Some((lat, lng)) = matching_profile.geolocalisation {
      let coords = LatLng::new(lat, lng)?;
      for resolution in Resolution::range(RESOLUTION_COARSEST, RESOLUTION_FINEST) {
        let cell: u64 = coords.to_cell(resolution).into();

        // Here we use a pseudorandom bijective function (aka a pseudo-random permutation (PRP))
        // to spread out the geocell's storage and load across the cluster but with a guarantee
        // that there will never be a conflicting outputs from different inputs.
        // This PRP is a 64bit block cipher.
        // A stream cipher can't work because small changes in the
        // input don't have a cascading effect in the output. also, the key could me easily be recovered
        // as we don't use a nonce.
        // We can't use a block cipher with a smaller or bigger width because there's not easy way to use it
        // to construct a PRP of a different width.
        let cell_permuted = permute(cell, &GEOPERM_KEY);

        self.inner.delete(
          &(
            "idx_matching",
            "geo",
            u8::from(resolution) as u16,
            cell_permuted,
            "dist",
          ),
          &(matching_query.search_distance, user_id.as_ref()),
        );

        // TODO
        // - only update counter when needed
        // - only update counter for a pseudorandom fraction of users
        self.inner.atomic_add_i64_and_clear_if_zero(
          &(
            "idx_matching",
            "geo",
            u8::from(resolution) as u16,
            cell_permuted,
            "counter",
          ),
          &(),
          -1,
        );
      }
    }
    Ok(())
  }

  fn insert_idx_entry(
    &self,
    user_id: &BytesOf<UserId>,
    matching_profile: MatchingProfile,
    matching_query: MatchingQuery,
  ) -> eyre::Result<()> {
    if let Some((lat, lng)) = matching_profile.geolocalisation {
      let coords = LatLng::new(lat, lng)?;
      let search_distance = matching_query.search_distance;
      let idx_matching_value = borsh::to_vec(&IdxMatchingValue {
        profile: matching_profile,
        query: matching_query,
      })?;

      for resolution in Resolution::range(RESOLUTION_COARSEST, RESOLUTION_FINEST) {
        let cell: u64 = coords.to_cell(resolution).into();
        let cell_permuted = permute(cell, &GEOPERM_KEY);

        self.inner.set(
          &(
            "idx_matching",
            "geo",
            u8::from(resolution) as u16,
            cell_permuted,
            "dist",
          ),
          &(search_distance, user_id.as_ref()),
          &idx_matching_value,
        );

        self.inner.atomic_add_i64_and_clear_if_zero(
          &(
            "idx_matching",
            "geo",
            u8::from(resolution) as u16,
            cell_permuted,
            "counter",
          ),
          &(),
          1,
        );
      }
    }
    Ok(())
  }

  pub async fn update_idx_matching_after(&self, before: UpdateIdxSearchState) -> eyre::Result<()> {
    let UpdateIdxSearchState {
      user_id,
      matching_profile: matching_profile_before,
      matching_query: matching_query_before,
    } = before;

    let matching_profile_after = self.get_user_matching_profile(&user_id).await?;
    let matching_query_after = self.get_user_matching_query(&user_id).await?;

    // if there's no change, we can do nothing and return
    if matching_profile_before == matching_profile_after
      && matching_query_before == matching_query_after
    {
      return Ok(());
    }

    // our profile or query has changed, we need to reset the matching pagination state
    self.set_user_matching_pagination_state(&user_id, None, MatchingPage::Current);
    self.set_user_matching_pagination_state(&user_id, None, MatchingPage::Next);

    // if the user had a profile and a query, it has an entry in the index, which needs to first be removed
    if let (Some(matching_profile), Some(matching_query)) =
      (&matching_profile_before, &matching_query_before)
    {
      self.delete_idx_entry(&user_id, matching_profile, matching_query)?;
    }

    // if the user has a profile and a query, we need to insert an entry into the matching index
    if let (Some(matching_profile), Some(matching_query)) =
      (matching_profile_after, matching_query_after)
    {
      self.insert_idx_entry(&user_id, matching_profile, matching_query)?;
    }

    Ok(())
  }

  fn get_idx_matching_cells(
    &self,
    matching_profile: &MatchingProfile,
    matching_query: &MatchingQuery,
  ) -> eyre::Result<(Vec<(CellIndex, f64)>, Resolution)> {
    // find the finest resolution that doesn't blow our budget of maximum cell to search
    let search_distance = matching_query.search_distance;
    let search_area = PI * search_distance * search_distance;
    let resolution = Resolution::range(Resolution::Four, Resolution::Eight)
      .rev()
      .find(|&r| search_area < MAX_SEARCHED_CELL * r.area_m2()) // good enough approximation
      .ok_or_eyre("search distance too big")?;

    // compute the list of cells within the search distance
    // along with their min distance to the search center
    let (lat, lng) = matching_profile
      .geolocalisation
      .ok_or_eyre("can't search a match without geolocalisation")?;
    let coords = LatLng::new(lat, lng)?;
    let cells_and_min_distances =
      geospatial::cap_to_cells_and_min_distances(coords, search_distance, resolution)
        .collect::<Vec<_>>();

    if cells_and_min_distances.is_empty() {
      bail!("unexpected empty range list");
    }

    Ok((cells_and_min_distances, resolution))
  }

  async fn get_idx_matching_raw_matches(
    &self,
    cell: CellIndex,
    resolution: Resolution,
    min_distance: f64,
    start_user_id: &BytesOf<UserId>,
  ) -> eyre::Result<Vec<(Vec<u8>, Vec<u8>)>> {
    use crate::crypto::perm64bits::*;

    // see comment in the index updating code for the logic behind this
    let cell_permuted = permute(cell.into(), &GEOPERM_KEY);

    let kvs = self
      .inner
      .get_clustering_key_range(
        &(
          "idx_matching",
          "geo",
          u8::from(resolution) as u16,
          cell_permuted,
          "dist",
        ),
        &(min_distance, start_user_id.as_ref()),
        &(f64::INFINITY,),
        Some(MATCHING_GET_RANGE_LIMIT),
        true,
      )
      .await?;
    Ok(kvs)
  }

  pub async fn get_idx_matching_page(
    &self,
    user_id: &BytesOf<UserId>,
    matching_profile: MatchingProfile,
    matching_query: MatchingQuery,
    page: MatchingPage,
  ) -> eyre::Result<MatchingPageResult> {
    let (mut cells_and_min_distances, resolution) =
      self.get_idx_matching_cells(&matching_profile, &matching_query)?;

    // deterministically shuffle (=pseudorandom permutation) the cells
    #[expect(
      clippy::unwrap_used,
      reason = "TODO: enforce fixed-size UserId ([u8; 16]) in type instead of slicing and unwrapping"
    )]
    let seed = u64::from_be_bytes(user_id[..8].try_into().unwrap());
    let mut rng = Xoshiro256PlusPlus::seed_from_u64(seed); // no need for cryptographic Rng
    for i in (1..cells_and_min_distances.len()).rev() {
      let j = rng.random_range(0..=i);
      cells_and_min_distances.swap(i, j);
    }

    // based on the pagination state, determine the starting cell, distance and user id
    let (cell_index, cell, min_distance, start_user_id) = match self
      .get_user_matching_pagination_state(user_id, page)
      .await?
    {
      None => {
        let (cell, min_distance) = cells_and_min_distances[0];
        (0, cell, min_distance, vec![].into())
      }
      Some(UserMatchingPaginationState {
        cell_index,
        opt_last_entry: None,
      }) => {
        let (cell, min_distance) = cells_and_min_distances[cell_index as usize];
        // if we are fetching a new page, update the current pagination state to it
        if page == MatchingPage::Next {
          self.set_user_matching_pagination_state(
            user_id,
            Some(UserMatchingPaginationState {
              cell_index,
              opt_last_entry: None,
            }),
            MatchingPage::Current,
          );
        }
        (cell_index, cell, min_distance, vec![].into())
      }
      Some(UserMatchingPaginationState {
        cell_index,
        opt_last_entry: Some((last_min_distance, last_user_id)),
      }) => {
        let (cell, _) = cells_and_min_distances[cell_index as usize];
        // we start our range search from the next user id after the last one
        #[expect(
          clippy::unwrap_used,
          reason = "TODO: enforce fixed-size UserId ([u8; 16]) in type instead of unwrapping try_into"
        )]
        let start_user_id: BytesOf<UserId> =
          ((u128::from_be_bytes(last_user_id.as_ref().try_into().unwrap())) + 1)
            .to_be_bytes()
            .to_vec()
            .into();
        // if we are fetching a new page, update the current pagination state to it
        if page == MatchingPage::Next {
          self.set_user_matching_pagination_state(
            user_id,
            Some(UserMatchingPaginationState {
              cell_index,
              opt_last_entry: Some((last_min_distance, start_user_id.clone())),
            }),
            MatchingPage::Current,
          );
        }
        (cell_index, cell, last_min_distance, start_user_id)
      }
    };

    let kvs = self
      .get_idx_matching_raw_matches(cell, resolution, min_distance, &start_user_id)
      .await?;

    // if we were at the end of this cell
    if kvs.is_empty() {
      // if there's more cells, set the state to the next one and return
      if ((cell_index + 1) as usize) < cells_and_min_distances.len() {
        // we can update both the current and next pagination states because
        // there's not point in redoing this request
        self.set_user_matching_pagination_state(
          user_id,
          Some(UserMatchingPaginationState {
            cell_index: cell_index + 1,
            opt_last_entry: None,
          }),
          MatchingPage::Current,
        );
        self.set_user_matching_pagination_state(
          user_id,
          Some(UserMatchingPaginationState {
            cell_index: cell_index + 1,
            opt_last_entry: None,
          }),
          MatchingPage::Next,
        );
        return Ok(MatchingPageResult::Ok { user_ids: vec![] });
      } else {
        // there's no more cells / pages
        self.set_user_matching_pagination_state(user_id, None, MatchingPage::Next);
        return Ok(MatchingPageResult::EndOfPages);
      }
    }

    // extract the last entry details needed to save in the pagination state
    #[expect(
      clippy::expect_used,
      reason = "kvs.is_empty() returned early immediately above"
    )]
    let last_kv = kvs.last().expect("not empty");
    let (_, _, _, _, _, last_min_distance, last_user_id): (
      String,
      String,
      u16,
      u64,
      String,
      f64,
      Vec<u8>,
    ) = tuple::unpack(&last_kv.0)?;
    let last_user_id = last_user_id.into();

    // save the last entry details in the pagination state
    self.set_user_matching_pagination_state(
      user_id,
      Some(UserMatchingPaginationState {
        cell_index,
        opt_last_entry: Some((last_min_distance, last_user_id)),
      }),
      MatchingPage::Next,
    );

    let mut matched_user_ids = Vec::new();
    for (key, value) in kvs {
      // the index will overmatch by design, we need to filter out the surplus
      // we stored the matching profile and query of the indexed user in the value of the entry,
      // so use that to check for a reciprocal match
      let matched = IdxMatchingValue::try_from_slice(&value)?;

      // check if the 2 users are a complete reciprocal match
      if MatchingQuery::reciprocal_match(
        &matching_query,
        &matching_profile,
        &matched.query,
        &matched.profile,
      )? {
        // extract the user_id from the key
        let (_, _, _, _, _, _, user_id): (String, String, u16, u64, String, f64, Vec<u8>) =
          tuple::unpack(&key)?;
        // add the user_id to the list of matches
        matched_user_ids.push(user_id.into());
      }
    }

    Ok(MatchingPageResult::Ok {
      user_ids: matched_user_ids,
    })
  }
}

// TODO wrap in version enum
#[derive(Debug, BorshSerialize, BorshDeserialize)]
struct IdxMatchingValue {
  profile: MatchingProfile,
  query: MatchingQuery,
}

#[derive(Debug)]
pub struct UpdateIdxSearchState {
  user_id: BytesOf<UserId>,
  matching_profile: Option<MatchingProfile>,
  matching_query: Option<MatchingQuery>,
}

#[derive(FromPrimitive, ToPrimitive, Debug, Clone)]
enum IdxSexGender {
  CisFemaleHetCis = 0, // cisgender female exclusively interested in cisgender males
  CisMaleHetCis = 1,   // cisgender male exclusively interested in cisgender females
  Other = 2,
}

impl TryFrom<(ProfileSexGender, QuerySexGender)> for IdxSexGender {
  type Error = ();

  fn try_from(value: (ProfileSexGender, QuerySexGender)) -> Result<Self, Self::Error> {
    Ok(match value {
      (
        ProfileSexGender {
          birth_sex: ProfileBirthSex::Female,
          gender: ProfileGender::Female,
        },
        QuerySexGender {
          birth_sex:
            QueryBirthSex {
              female: false,
              male: true,
              other_or_unspecified: false,
            },
          gender:
            QueryGender {
              female: false,
              male: true,
              other_or_unspecified: false,
            },
        },
      ) => Self::CisFemaleHetCis,
      (
        ProfileSexGender {
          birth_sex: ProfileBirthSex::Male,
          gender: ProfileGender::Male,
        },
        QuerySexGender {
          birth_sex:
            QueryBirthSex {
              female: true,
              male: false,
              other_or_unspecified: false,
            },
          gender:
            QueryGender {
              female: true,
              male: false,
              other_or_unspecified: false,
            },
        },
      ) => Self::CisMaleHetCis,
      _ => Self::Other,
    })
  }
}

impl IdxSexGender {
  fn iter_from_sex_gender_prefs(
    profile: &ProfileSexGender,
    query: &QuerySexGender,
  ) -> impl Iterator<Item = Self> {
    vec![
      (
        IdxSexGender::CisFemaleHetCis,
        matches!(
          (profile, query),
          (
            ProfileSexGender {
              birth_sex: ProfileBirthSex::Male,
              gender: ProfileGender::Male,
            },
            QuerySexGender {
              birth_sex: QueryBirthSex { female: true, .. },
              gender: QueryGender { female: true, .. },
            }
          )
        ),
      ),
      (
        IdxSexGender::CisMaleHetCis,
        matches!(
          (profile, query),
          (
            ProfileSexGender {
              birth_sex: ProfileBirthSex::Female,
              gender: ProfileGender::Female,
            },
            QuerySexGender {
              birth_sex: QueryBirthSex { male: true, .. },
              gender: QueryGender { male: true, .. },
            }
          )
        ),
      ),
      (
        IdxSexGender::Other,
        matches!(
          (profile, query),
          (
            // is transfemale
            ProfileSexGender {
              birth_sex: ProfileBirthSex::Male,
              gender: ProfileGender::Female,
            } | // or transmale
            ProfileSexGender {
              birth_sex: ProfileBirthSex::Female,
              gender: ProfileGender::Male,
            } | // or other birth sex
            ProfileSexGender {
              birth_sex: ProfileBirthSex::OtherOrUnspecified,
              gender: _,
            } | // or other genre
            ProfileSexGender {
              birth_sex: _,
              gender: ProfileGender::OtherOrUnspecified,
            },
            _
          ) | // or is cis female but is interested at least one category of non-cis men
          (
            ProfileSexGender {
              birth_sex: ProfileBirthSex::Female,
              gender: ProfileGender::Female,
            },
            QuerySexGender {
              birth_sex:
                QueryBirthSex { female: true, .. }
              | QueryBirthSex { other_or_unspecified: true, .. },
              ..
            } |
            QuerySexGender {
              gender:
                QueryGender { female: true, .. }
              | QueryGender { other_or_unspecified: true, .. },
              ..
            }
          ) | // or is cis male but is interested at least one category of non-cis women
          (
            ProfileSexGender {
              birth_sex: ProfileBirthSex::Male,
              gender: ProfileGender::Male,
            },
            QuerySexGender {
              birth_sex:
                QueryBirthSex { male: true, .. }
              | QueryBirthSex { other_or_unspecified: true, .. },
              ..
            } |
            QuerySexGender {
              gender:
                QueryGender { male: true, .. }
              | QueryGender { other_or_unspecified: true, .. },
              ..
            }
          )
        ),
      ),
    ]
    .into_iter()
    .filter_map(|(c, b)| b.then_some(c))
  }
}

impl TuplePack for IdxSexGender {
  fn pack<W: std::io::Write>(
    &self,
    w: &mut W,
    tuple_depth: foundationdb::tuple::TupleDepth,
  ) -> std::io::Result<foundationdb::tuple::VersionstampOffset> {
    TuplePack::pack(&self.to_u16(), w, tuple_depth)
  }
}

impl<'de> TupleUnpack<'de> for IdxSexGender {
  fn unpack(
    input: &'de [u8],
    tuple_depth: foundationdb::tuple::TupleDepth,
  ) -> foundationdb::tuple::PackResult<(&'de [u8], Self)> {
    #[expect(
      clippy::expect_used,
      reason = "TODO: return PackError::BadCode instead of panicking on unknown IdxSexGender discriminant"
    )]
    TupleUnpack::unpack(input, tuple_depth)
      .map(|(s, u)| (s, Self::from_u16(u).expect("no overflow")))
  }
}

#[derive(Debug, BorshSerialize, BorshDeserialize)]
struct UserMatchingPaginationState {
  cell_index: u16,
  opt_last_entry: Option<(f64, BytesOf<UserId>)>,
}

#[cfg(test)]
mod tests {
  use super::*;
  use crate::persistence::{
    opti_mem_db::{db::OptiMemDb, txn::OptiMemTxn},
    traits::DbTrait,
  };

  async fn setup() -> eyre::Result<(OptiMemDb, AppTxn<OptiMemTxn>)> {
    let db = OptiMemDb::new().await?;
    let txn = db.create_app_txn().await?;
    Ok((db, txn))
  }

  fn mock_profile(geolocalisation: Option<(f64, f64)>) -> MatchingProfile {
    MatchingProfile {
      birth_year: Default::default(),
      sex_gender: ProfileSexGender {
        birth_sex: ProfileBirthSex::OtherOrUnspecified,
        gender: ProfileGender::OtherOrUnspecified,
      },
      geolocalisation,
    }
  }

  fn mock_query(search_distance: f64) -> MatchingQuery {
    MatchingQuery {
      search_distance,
      birth_year_min: u16::MIN,
      birth_year_max: u16::MAX,
      sex_gender: QuerySexGender {
        birth_sex: QueryBirthSex {
          female: true,
          male: true,
          other_or_unspecified: true,
        },
        gender: QueryGender {
          female: true,
          male: true,
          other_or_unspecified: true,
        },
      },
    }
  }

  #[tokio::test]
  async fn search() -> eyre::Result<()> {
    let (db, txn) = setup().await?;

    let paris = (48.8566, 2.3522);
    let dist_m = 10_000.0;
    let dist_rad = dist_m / (h3o::EARTH_RADIUS_KM * 1000.0);

    let mut data = Vec::new();

    // gen 1000 profiles spread in a square around Paris
    // square length is 2 * dist_m
    for i in 0..1000 {
      let lat = rand::rng().random_range((paris.0 - dist_rad)..(paris.0 + dist_rad));
      let lng = rand::rng().random_range((paris.1 - dist_rad)..(paris.1 + dist_rad));
      let user_id: BytesOf<UserId> = format!("{i}").into();
      data.push((user_id.clone(), lat, lng));
      txn.insert_idx_entry(
        &user_id,
        mock_profile(Some((lat, lng))),
        mock_query(10_000.0),
      )?;
    }

    txn.commit().await?;

    let txn = db.create_app_txn().await?;
    let (cells, resolution) =
      txn.get_idx_matching_cells(&mock_profile(Some(paris)), &mock_query(10_000.0))?;

    for (cell, min_distance) in cells {
      let _raw_matches = txn
        .get_idx_matching_raw_matches(cell, resolution, min_distance, &vec![].into())
        .await?;
    }

    Ok(())
  }

  #[test]
  fn xoshiro_cell_shuffle_is_deterministic() {
    let mut items: Vec<usize> = (0..16).collect();
    let mut rng = Xoshiro256PlusPlus::seed_from_u64(0x0102_0304_0506_0708);
    for i in (1..items.len()).rev() {
      let j = rng.random_range(0..=i);
      items.swap(i, j);
    }
    assert_eq!(
      items,
      vec![10, 2, 9, 11, 13, 7, 1, 14, 3, 12, 6, 0, 4, 8, 5, 15]
    );
  }
}
