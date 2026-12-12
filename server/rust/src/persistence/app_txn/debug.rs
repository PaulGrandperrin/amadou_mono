use color_eyre::eyre;
use data_encoding::HEXUPPER;
use std::cmp::{self};

use crate::persistence::traits::TxnTrait;

use super::AppTxn;

impl<T: TxnTrait> AppTxn<T> {
  pub async fn debug_starts_with(&self, line: &str) -> eyre::Result<Vec<(String, String)>> {
    let limit = Some(100);
    let split_line = line.split_ascii_whitespace().collect::<Vec<_>>();
    let res = match split_line.as_slice() {
      ["idx_email", email] => {
        self
          .inner
          .get_partition_key_starts_with(&("idx_email", email), limit, true)
          .await?
      }
      ["idx_email", email, field] => {
        self
          .inner
          .get_partition_key_starts_with(&("idx_email", email, field), limit, true)
          .await?
      }
      ["idx_matching", field] => {
        self
          .inner
          .get_partition_key_starts_with(&("idx_matching", field), limit, true)
          .await?
      }
      ["idx_matching", "geo", resolution] => {
        self
          .inner
          .get_partition_key_starts_with(
            &("idx_matching", "geo", resolution.parse::<u16>()?),
            limit,
            true,
          )
          .await?
      }
      ["idx_matching", "geo", resolution, geopermut] => {
        self
          .inner
          .get_partition_key_starts_with(
            &(
              "idx_matching",
              "geo",
              resolution.parse::<u16>()?,
              geopermut.parse::<u64>()?,
            ),
            limit,
            true,
          )
          .await?
      }
      ["idx_matching", "geo", resolution, geopermut, field] => {
        self
          .inner
          .get_partition_key_starts_with(
            &(
              "idx_matching",
              "geo",
              resolution.parse::<u16>()?,
              geopermut.parse::<u64>()?,
              field,
            ),
            limit,
            true,
          )
          .await?
      }
      ["idx_matching", "geo", resolution, geopermut, "dist", dist] => {
        self
          .inner
          .get_partition_key_starts_with(
            &(
              "idx_matching",
              "geo",
              resolution.parse::<u16>()?,
              geopermut.parse::<u64>()?,
              "dist",
              dist.parse::<f64>()?,
            ),
            limit,
            true,
          )
          .await?
      }
      ["user_id", user_id] => {
        self
          .inner
          .get_partition_key_starts_with(
            &("user_id", HEXUPPER.decode(&user_id.as_bytes()[2..])?),
            limit,
            true,
          )
          .await?
      }
      ["user_id", user_id, field] => {
        self
          .inner
          .get_clustering_key_starts_with(
            &("user_id", HEXUPPER.decode(&user_id.as_bytes()[2..])?),
            &(field),
            limit,
            true,
          )
          .await?
      }
      [prefix] => {
        self
          .inner
          .get_partition_key_starts_with(prefix, limit, true)
          .await?
      }
      [] => {
        self
          .inner
          .get_partition_key_starts_with(&"", limit, true)
          .await?
      }
      _ => {
        tracing::error!("invalid command");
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
}
