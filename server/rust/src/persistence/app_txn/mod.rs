use std::cmp::{self};

use amadou_common_lib::{
  api::{
    markers::{UserId, UserMasterkeySealed, UserSecretDataSealed},
    matching_profile::MatchingProfile,
    matching_query::MatchingQuery,
    profile_sex_gender::ProfileSexGender,
    query_sex_gender::QuerySexGender,
  },
  newtypes::bytes_of::BytesOf,
};
use borsh::BorshDeserialize;
use color_eyre::eyre::{self, OptionExt};
use data_encoding::HEXUPPER;
use foundationdb::tuple::Subspace;
use tracing::error;

use super::{high_level_txn::HighLevelTxn, traits::TxnTrait};

mod idx_email;
mod idx_matching;
mod init;

#[must_use]
#[derive(Debug)]
pub enum CreateUserRet {
  Created,
  EMailAlreadyRegistered,
  UserIDAlreaderRegistered,
}

pub struct AppTxn<T> {
  inner: HighLevelTxn<T>,
}

impl<T: TxnTrait> From<HighLevelTxn<T>> for AppTxn<T> {
  fn from(value: HighLevelTxn<T>) -> Self {
    Self { inner: value }
  }
}

impl<T: TxnTrait> AppTxn<T> {
  pub fn new(inner: T, ss: Subspace) -> Self {
    Self {
      inner: HighLevelTxn::new(inner, ss),
    }
  }

  pub fn drop_database(&self) {
    self.inner.drop_database();
  }

  pub async fn commit(self) -> eyre::Result<()> {
    self.inner.commit().await
  }

  pub fn cancel(self) {
    self.inner.cancel();
  }

  pub async fn debug_starts_with(&self, line: &str) -> eyre::Result<Vec<(String, String)>> {
    let limit = Some(100);
    let split_line = line.split_ascii_whitespace().collect::<Vec<_>>();
    let res = match split_line.as_slice() {
      ["idx_email", email] => {
        self
          .inner
          .get_all_partitions_starts_with(&("idx_email", email), None::<&()>, limit, true)
          .await?
      }
      ["idx_email", email, field] => {
        self
          .inner
          .get_all_partitions_starts_with(&("idx_email", email, field), None::<&()>, limit, true)
          .await?
      }
      ["idx_matching", field] => {
        self
          .inner
          .get_all_partitions_starts_with(&("idx_matching", field), None::<&()>, limit, true)
          .await?
      }
      ["idx_matching", "geo", resolution] => {
        self
          .inner
          .get_all_partitions_starts_with(
            &("idx_matching", "geo", resolution.parse::<u16>()?),
            None::<&()>,
            limit,
            true,
          )
          .await?
      }
      ["idx_matching", "geo", resolution, geopermut] => {
        self
          .inner
          .get_all_partitions_starts_with(
            &(
              "idx_matching",
              "geo",
              resolution.parse::<u16>()?,
              geopermut.parse::<u64>()?,
            ),
            None::<&()>,
            limit,
            true,
          )
          .await?
      }
      ["idx_matching", "geo", resolution, geopermut, field] => {
        self
          .inner
          .get_all_partitions_starts_with(
            &(
              "idx_matching",
              "geo",
              resolution.parse::<u16>()?,
              geopermut.parse::<u64>()?,
              field,
            ),
            None::<&()>,
            limit,
            true,
          )
          .await?
      }
      ["idx_matching", "geo", resolution, geopermut, "dist", dist] => {
        self
          .inner
          .get_all_partitions_starts_with(
            &(
              "idx_matching",
              "geo",
              resolution.parse::<u16>()?,
              geopermut.parse::<u64>()?,
              "dist",
              dist.parse::<f64>()?,
            ),
            None::<&()>,
            limit,
            true,
          )
          .await?
      }
      ["user_id", user_id] => {
        self
          .inner
          .get_all_partitions_starts_with(
            &("user_id", HEXUPPER.decode(user_id[2..].as_bytes())?),
            None::<&()>,
            limit,
            true,
          )
          .await?
      }
      ["user_id", user_id, field] => {
        self
          .inner
          .get_starts_with(
            &("user_id", HEXUPPER.decode(user_id[2..].as_bytes())?),
            &(field),
            limit,
            true,
          )
          .await?
      }
      [prefix] => {
        self
          .inner
          .get_all_partitions_starts_with(prefix, None::<&()>, limit, true)
          .await?
      }
      [] => {
        self
          .inner
          .get_all_partitions_starts_with(&"", None::<&()>, limit, true)
          .await?
      }
      _ => {
        error!("invalid command");
        vec![]
      }
    };
    let res = res
      .into_iter()
      .map(|(k, v)| {
        Ok((
          self.inner.key_to_pretty_string(&k)?,
          format!(
            "{}B 0x{}{}",
            v.len(),
            HEXUPPER.encode(&v[..(cmp::min(v.len(), 20))]),
            if v.len() > 20 { ".." } else { "" }
          ),
        ))
      })
      .collect::<eyre::Result<Vec<_>>>()?;

    Ok(res)
  }

  pub async fn create_opaque_setup(&self, key: &[u8]) -> eyre::Result<bool> {
    self.inner.create(&"opaque_setup", &(), key).await
  }

  pub async fn get_opaque_setup(&self) -> eyre::Result<Option<Vec<u8>>> {
    self.inner.get(&"opaque_setup", &()).await
  }

  pub async fn create_server_secret_key(&self, key: &[u8]) -> eyre::Result<bool> {
    self.inner.create(&"server_secret", &(), key).await
  }

  pub async fn get_server_secret_key(&self) -> eyre::Result<Option<Vec<u8>>> {
    self.inner.get(&"server_secret", &()).await
  }

  pub async fn get_counter(&self, name: &str) -> eyre::Result<Option<u64>> {
    self
      .inner
      .get_with_conv(&("counter", &name), &(), u64::from_le_bytes)
      .await
  }

  pub fn set_counter(&self, name: &str, value: u64) {
    self
      .inner
      .set(&("counter", &name), &(), &value.to_le_bytes());
  }

  pub async fn create_user(
    &self,
    user_id: &BytesOf<UserId>,
    email: &str,
    secret_data: &BytesOf<UserSecretDataSealed>,
    matching_profile: &MatchingProfile,
  ) -> eyre::Result<CreateUserRet> {
    if self
      .inner
      .get(&("idx_email", email), &("user_id")) // TODO move to idx_email
      .await?
      .is_some()
    {
      return Ok(CreateUserRet::EMailAlreadyRegistered);
    }

    if self
      .inner
      .get(&("user_id", user_id.as_ref()), &("email"))
      .await?
      .is_some()
    {
      return Ok(CreateUserRet::UserIDAlreaderRegistered);
    }

    let before_email = self.update_idx_email_before(user_id).await?;
    // let before_search = self.inner.update_idx_search_before(user_id).await?; // useless because at this point geoloc is None so no entry is created

    self
      .inner
      .set(&("user_id", user_id.as_ref()), &("email"), email.as_bytes());
    self.set_user_secret_data(user_id, secret_data);
    self
      .set_user_matching_profile(user_id, matching_profile)
      .await?;

    // self.update_idx_search_after(before_search).await?;
    self.update_idx_email_after(before_email).await?;

    Ok(CreateUserRet::Created)
  }

  pub async fn update_user_email(
    &self,
    user_id: &BytesOf<UserId>,
    email: &str,
  ) -> eyre::Result<()> {
    // check that the new email is not already in use
    if let Some(old_user_id) = self
      .inner
      .get(&("idx_email", email), &("user_id"))
      .await?
      .map(BytesOf::<UserId>::from)
    {
      if old_user_id != user_id {
        return Err(eyre::eyre!("Email already in use"));
      }
    }

    let before = self.update_idx_email_before(user_id).await?;

    // create the new email association
    self
      .inner
      .set(&("user_id", user_id.as_ref()), &("email"), email.as_bytes());

    self.update_idx_email_after(before).await?;
    Ok(())
  }

  pub async fn get_user_id(&self, email: &str) -> eyre::Result<Option<BytesOf<UserId>>> {
    Ok(
      self
        .inner
        .get(&("idx_email", email), &("user_id"))
        .await?
        .map(Into::into),
    )
  }

  pub async fn get_user_email(&self, user_id: &BytesOf<UserId>) -> eyre::Result<String> {
    self
      .inner
      .get_with_conv_res(
        &("user_id", user_id.as_ref()),
        &("email"),
        String::from_utf8,
      )
      .await?
      .ok_or_eyre("user_id not found")
  }

  pub async fn get_user_opaque_registration(
    &self,
    user_id: &BytesOf<UserId>,
  ) -> eyre::Result<Option<Vec<u8>>> {
    self
      .inner
      .get(&("user_id", user_id.as_ref()), &("opaque_registration"))
      .await
  }

  pub fn set_user_opaque_registration(
    &self,
    user_id: &BytesOf<UserId>,
    opaque_registration: &[u8],
  ) {
    self.inner.set(
      &("user_id", user_id.as_ref()),
      &("opaque_registration"),
      opaque_registration,
    );
  }

  pub async fn get_user_masterkey(
    &self,
    user_id: &BytesOf<UserId>,
  ) -> eyre::Result<Option<BytesOf<UserMasterkeySealed>>> {
    self
      .inner
      .get_with_conv(
        &("user_id", user_id.as_ref()),
        &("masterkey"),
        Vec::<u8>::into,
      )
      .await
  }

  pub fn set_user_masterkey(
    &self,
    user_id: &BytesOf<UserId>,
    masterkey: &BytesOf<UserMasterkeySealed>,
  ) {
    self
      .inner
      .set(&("user_id", user_id.as_ref()), &("masterkey"), masterkey);
  }

  pub async fn get_user_secret_data(
    &self,
    user_id: &BytesOf<UserId>,
  ) -> eyre::Result<Option<BytesOf<UserSecretDataSealed>>> {
    self
      .inner
      .get_with_conv(
        &("user_id", user_id.as_ref()),
        &("secret_data"),
        Vec::<u8>::into,
      )
      .await
  }

  pub fn set_user_secret_data(
    &self,
    user_id: &BytesOf<UserId>,
    secret_data: &BytesOf<UserSecretDataSealed>,
  ) {
    self.inner.set(
      &("user_id", user_id.as_ref()),
      &("secret_data"),
      secret_data,
    );
  }

  pub async fn set_user_matching_profile(
    &self,
    user_id: &BytesOf<UserId>,
    profile: &MatchingProfile,
  ) -> eyre::Result<()> {
    let MatchingProfile {
      birth_year,
      sex_gender,
      geolocalisation,
    } = profile;

    let before = self.update_idx_matching_before(user_id).await?;

    self.inner.set(
      &("user_id", user_id.as_ref()),
      &("matching_profile_birth_year"),
      &birth_year.to_be_bytes(),
    );
    self.inner.set(
      &("user_id", user_id.as_ref()),
      &("matching_profile_sex_gender"),
      &borsh::to_vec(sex_gender)?,
    );

    if let Some(geolocalisation) = geolocalisation {
      self.inner.set(
        &("user_id", user_id.as_ref()),
        &("geoloc_lat"),
        &geolocalisation.0.to_be_bytes(),
      );
      self.inner.set(
        &("user_id", user_id.as_ref()),
        &("geoloc_lng"),
        &geolocalisation.1.to_be_bytes(),
      );
    } else {
      self
        .inner
        .delete(&("user_id", user_id.as_ref()), &("geoloc_lat"));
      self
        .inner
        .delete(&("user_id", user_id.as_ref()), &("geoloc_lng"));
    }

    self.update_idx_matching_after(before).await?;

    Ok(())
  }

  pub async fn get_user_matching_profile(
    &self,
    user_id: &BytesOf<UserId>,
  ) -> eyre::Result<Option<MatchingProfile>> {
    let birth_year = self
      .inner
      .get_with_conv(
        &("user_id", user_id.as_ref()),
        &("matching_profile_birth_year"),
        u16::from_be_bytes,
      )
      .await?;

    let sex_gender = self
      .inner
      .get_with_conv_res(
        &("user_id", user_id.as_ref()),
        &("matching_profile_sex_gender"),
        |v: Vec<_>| ProfileSexGender::try_from_slice(&v),
      )
      .await?;

    let lat = self
      .inner
      .get_with_conv(
        &("user_id", user_id.as_ref()),
        &("geoloc_lat"),
        f64::from_be_bytes,
      )
      .await?;
    let lng = self
      .inner
      .get_with_conv(
        &("user_id", user_id.as_ref()),
        &("geoloc_lng"),
        f64::from_be_bytes,
      )
      .await?;

    let geolocalisation = lat.zip(lng);

    Ok(birth_year.and_then(|birth_year| {
      sex_gender.map(|sex_gender| MatchingProfile {
        birth_year,
        sex_gender,
        geolocalisation,
      })
    }))
  }

  pub async fn set_user_matching_query(
    &self,
    user_id: &BytesOf<UserId>,
    query: &MatchingQuery,
  ) -> eyre::Result<()> {
    let MatchingQuery {
      search_distance,
      birth_year_min,
      birth_year_max,
      sex_gender,
    } = query;

    let before = self.update_idx_matching_before(user_id).await?;

    self.inner.set(
      &("user_id", user_id.as_ref()),
      &("matching_query_distance"),
      &search_distance.to_be_bytes(),
    );
    self.inner.set(
      &("user_id", user_id.as_ref()),
      &("matching_query_birth_year_min"),
      &birth_year_min.to_be_bytes(),
    );
    self.inner.set(
      &("user_id", user_id.as_ref()),
      &("matching_query_birth_year_max"),
      &birth_year_max.to_be_bytes(),
    );
    self.inner.set(
      &("user_id", user_id.as_ref()),
      &("matching_query_sex_gender"),
      &borsh::to_vec(&sex_gender)?,
    );

    self.update_idx_matching_after(before).await?;

    Ok(())
  }

  pub async fn get_user_matching_query(
    &self,
    user_id: &BytesOf<UserId>,
  ) -> eyre::Result<Option<MatchingQuery>> {
    let distance = self
      .inner
      .get_with_conv(
        &("user_id", user_id.as_ref()),
        &("matching_query_distance"),
        f64::from_be_bytes,
      )
      .await?;

    let birth_year_min = self
      .inner
      .get_with_conv(
        &("user_id", user_id.as_ref()),
        &("matching_query_birth_year_min"),
        u16::from_be_bytes,
      )
      .await?;

    let birth_year_max = self
      .inner
      .get_with_conv(
        &("user_id", user_id.as_ref()),
        &("matching_query_birth_year_max"),
        u16::from_be_bytes,
      )
      .await?;

    let sex_gender = self
      .inner
      .get_with_conv_res(
        &("user_id", user_id.as_ref()),
        &("matching_query_sex_gender"),
        |v: Vec<u8>| QuerySexGender::try_from_slice(&v),
      )
      .await?;

    Ok(distance.and_then(|search_distance| {
      birth_year_min.and_then(|birth_year_min| {
        birth_year_max.and_then(|birth_year_max| {
          sex_gender.map(|sex_gender| MatchingQuery {
            search_distance,
            birth_year_min,
            birth_year_max,
            sex_gender,
          })
        })
      })
    }))
  }
}
