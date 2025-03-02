use color_eyre::eyre;


pub struct Txn {
  inner: Option<foundationdb::Transaction>,
}

impl Drop for Txn {
  fn drop(&mut self) {
    if self.inner.is_some() {
      tracing::error!("Transaction neither committed nor canceled");
    }
  }
}

impl From<foundationdb::Transaction> for Txn {
  fn from(inner: foundationdb::Transaction) -> Self {
    Self { inner: Some(inner) }
  }
}

impl Txn {
  fn ref_inner(&self) -> eyre::Result<&foundationdb::Transaction> {
    self.inner.as_ref().ok_or_else(|| eyre::eyre!("Transaction has already been committed or canceled"))
  }

  fn take_inner(&mut self) -> eyre::Result<foundationdb::Transaction> {
    self.inner.take().ok_or_else(|| eyre::eyre!("Transaction has already been committed or canceled"))
  }

  pub async fn commit(mut self) -> eyre::Result<()> {
    self.take_inner()?.commit().await.map_err(|e| eyre::eyre!("Transaction failed: {}", e))?;
    Ok(())
  }

  pub fn cancel(mut self) -> eyre::Result<()> {
    self.take_inner()?.cancel();
    Ok(())
  }

  pub async fn insert(&self, key: &[u8], value: &[u8]) -> eyre::Result<()> {
    tracing::trace!("Inserting key: {:?}, value: {:?}", key, value);
    self.ref_inner()?.set(key, value);
    Ok(())
  }

  pub async fn get(&self, key: &[u8]) -> eyre::Result<Option<Vec<u8>>> {
    let value = self.ref_inner()?.get(key, false).await.map_err(|e| eyre::eyre!("Transaction failed: {}", e))?;
    let value = value.map(|v| v.to_vec());
    tracing::trace!("Retrieved key: {:?}, value: {:?}", key, value);
    Ok(value)
  }
}
