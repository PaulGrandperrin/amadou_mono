use amadou_common_lib::{api::markers::UserId, newtypes::bytes_of::BytesOf};
use color_eyre::eyre;

use crate::persistence::traits::TxnTrait;

use super::AppTxn;

impl<T: TxnTrait> AppTxn<T> {
  pub async fn update_idx_email_before(
    &self,
    user_id: &BytesOf<UserId>,
  ) -> eyre::Result<UpdateIdxEmailState> {
    let email = self
      .inner
      .get(&("user_id", user_id.as_ref()), &("email"))
      .await
      .map(|o| o.map(|v| String::from_utf8(v)).transpose())??;

    Ok(UpdateIdxEmailState {
      user_id: user_id.to_owned(),
      email,
    })
  }

  pub async fn update_idx_email_after(&self, before: UpdateIdxEmailState) -> eyre::Result<()> {
    let UpdateIdxEmailState { user_id, email } = before;
    if let Some(email) = email {
      self.inner.delete(&("idx_email", email), &("user_id"));
    }
    let email = self.get_user_email(&user_id).await?;
    self
      .inner
      .set(&("idx_email", email), &("user_id"), &user_id);
    Ok(())
  }

  pub async fn get_idx_email_user_id(&self, email: &str) -> eyre::Result<BytesOf<UserId>> {
    self
      .inner
      .get(&("idx_email", email), &("user_id"))
      .await?
      .map(Into::into)
      .ok_or_else(|| eyre::eyre!("User not found for email"))
  }
}

#[derive(Debug)]
pub struct UpdateIdxEmailState {
  user_id: BytesOf<UserId>,
  email: Option<String>,
}
