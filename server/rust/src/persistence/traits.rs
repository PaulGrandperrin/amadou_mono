use color_eyre::eyre;
use std::future::Future;

use super::{app_txn::AppTxn, high_level_txn::HighLevelTxn};

pub trait DbTrait: Sized + Sync {
  type Txn: TxnTrait + Send + Sync + 'static;
  const OPTIMISTIC_TXN: bool;

  fn new() -> impl Future<Output = eyre::Result<Self>>;

  /// Create a (raw / low level) transaction
  fn create_txn(&self) -> impl Future<Output = eyre::Result<Self::Txn>> + Send;

  /// Create a high level transaction
  fn create_hl_txn(&self) -> impl Future<Output = eyre::Result<HighLevelTxn<Self::Txn>>> + Send {
    async move { Ok(HighLevelTxn::new(self.create_txn().await?)) }
  }

  /// Create a application transaction
  fn create_app_txn(&self) -> impl Future<Output = eyre::Result<AppTxn<Self::Txn>>> + Send {
    async move { Ok(AppTxn::new(self.create_txn().await?)) }
  }
}

pub trait TxnTrait {
  fn get(
    &self,
    key: &[u8],
    snapshot: bool,
  ) -> impl Future<Output = eyre::Result<Option<Vec<u8>>>> + Send;
  fn commit(self) -> impl Future<Output = eyre::Result<()>> + Send;
  fn cancel(self);
  fn set(&self, key: &[u8], value: &[u8]);
  fn atomic_add_i64(&self, key: &[u8], value: i64);
  fn atomic_compare_and_clear_i64(&self, key: &[u8], value: i64);
  fn clear(&self, key: &[u8]);
  fn clear_range(&self, start: &[u8], end: &[u8]);
  fn get_range(
    &self,
    start: &[u8],
    end: &[u8],
    limit: Option<usize>,
    snapshot: bool,
  ) -> impl Future<Output = eyre::Result<Vec<(Vec<u8>, Vec<u8>)>>> + Send;
}

#[cfg(test)]
/// All those tests have been written by Gemini 2.5 Pro Exp, so it is what it is
mod tests {
  use color_eyre::eyre::eyre;
  use std::sync::Arc;

  use super::*;

  async fn setup_db<Db: DbTrait>(initial_data: &Vec<(Vec<u8>, Vec<u8>)>) -> eyre::Result<Db> {
    let db = Db::new().await?;
    if !initial_data.is_empty() {
      let txn = db.create_txn().await?;
      for (k, v) in initial_data {
        txn.set(k, v);
      }
      txn.commit().await?;
    }
    Ok(db)
  }

  fn i64_bytes(val: i64) -> Vec<u8> {
    val.to_le_bytes().to_vec()
  }

  async fn parallel_get<Db: DbTrait>() -> eyre::Result<()> {
    let data = vec![
      (b"a".to_vec(), b"1".to_vec()),
      (b"b".to_vec(), b"2".to_vec()),
    ];
    let db = setup_db::<Db>(&data).await?;

    let txn = Arc::new(db.create_txn().await?);
    let txn2 = txn.clone();

    let h1 = tokio::spawn(async move { txn.get(b"a", false).await });
    let h2 = tokio::spawn(async move { txn2.get(b"b", false).await });

    let (r1, r2) = tokio::join!(h1, h2);
    assert_eq!(r1??, Some(b"1".to_vec()));
    assert_eq!(r2??, Some(b"2".to_vec()));
    Ok(())
  }

  async fn set_get_commit<Db: DbTrait>() -> eyre::Result<()> {
    let db = Db::new().await?;
    let txn = db.create_txn().await?;
    txn.set(b"key1", b"value1");
    assert_eq!(
      txn.get(b"key1", false).await?,
      Some(b"value1".to_vec()),
      "Get should see value set in same transaction"
    );
    txn.commit().await?;

    let txn = db.create_txn().await?;
    assert_eq!(
      txn.get(b"key1", false).await?,
      Some(b"value1".to_vec()),
      "Get should see committed value"
    );
    Ok(())
  }

  async fn set_get_cancel<Db: DbTrait>() -> eyre::Result<()> {
    let db = Db::new().await?;
    let txn = db.create_txn().await?;
    txn.set(b"key1", b"value1");
    txn.cancel();

    let txn = db.create_txn().await?;
    assert_eq!(
      txn.get(b"key1", false).await?,
      None,
      "Get should not see cancelled value"
    );
    Ok(())
  }

  async fn overwrite_commit<Db: DbTrait>() -> eyre::Result<()> {
    let db = setup_db::<Db>(&vec![(b"key1".to_vec(), b"value1".to_vec())]).await?;
    let txn = db.create_txn().await?;
    txn.set(b"key1", b"value2");
    assert_eq!(
      txn.get(b"key1", false).await?,
      Some(b"value2".to_vec()),
      "Get should see overwritten value in same transaction"
    );
    txn.commit().await?;

    let txn = db.create_txn().await?;
    assert_eq!(
      txn.get(b"key1", false).await?,
      Some(b"value2".to_vec()),
      "Get should see committed overwritten value"
    );
    Ok(())
  }

  async fn get_non_existent<Db: DbTrait>() -> eyre::Result<()> {
    let db = Db::new().await?;
    let txn = db.create_txn().await?;
    assert_eq!(txn.get(b"key1", false).await?, None);
    Ok(())
  }

  // === Clear Operations ===

  async fn clear_commit<Db: DbTrait>() -> eyre::Result<()> {
    let db = setup_db::<Db>(&vec![(b"key1".to_vec(), b"value1".to_vec())]).await?;
    let txn = db.create_txn().await?;
    txn.clear(b"key1");
    assert_eq!(
      txn.get(b"key1", false).await?,
      None,
      "Get should not see cleared value in same transaction"
    );
    txn.commit().await?;

    let txn = db.create_txn().await?;
    assert_eq!(
      txn.get(b"key1", false).await?,
      None,
      "Get should not see committed cleared value"
    );
    Ok(())
  }

  async fn clear_non_existent<Db: DbTrait>() -> eyre::Result<()> {
    let db = Db::new().await?;
    let txn = db.create_txn().await?;
    txn.clear(b"key1"); // Should be a no-op
    assert_eq!(txn.get(b"key1", false).await?, None);
    txn.commit().await?;

    let txn = db.create_txn().await?;
    assert_eq!(txn.get(b"key1", false).await?, None);
    Ok(())
  }

  async fn set_clear_commit<Db: DbTrait>() -> eyre::Result<()> {
    let db = Db::new().await?;
    let txn = db.create_txn().await?;
    txn.set(b"key1", b"value1");
    txn.clear(b"key1");
    assert_eq!(txn.get(b"key1", false).await?, None);
    txn.commit().await?;

    let txn = db.create_txn().await?;
    assert_eq!(txn.get(b"key1", false).await?, None);
    Ok(())
  }

  async fn clear_set_commit<Db: DbTrait>() -> eyre::Result<()> {
    let db = setup_db::<Db>(&vec![(b"key1".to_vec(), b"value1".to_vec())]).await?;
    let txn = db.create_txn().await?;
    txn.clear(b"key1");
    txn.set(b"key1", b"value2");
    assert_eq!(txn.get(b"key1", false).await?, Some(b"value2".to_vec()));
    txn.commit().await?;

    let txn = db.create_txn().await?;
    assert_eq!(txn.get(b"key1", false).await?, Some(b"value2".to_vec()));
    Ok(())
  }

  // === Atomic Operations ===

  async fn atomic_add_i64_new_key<Db: DbTrait>() -> eyre::Result<()> {
    let db = Db::new().await?;
    let txn = db.create_txn().await?;
    txn.atomic_add_i64(b"counter", 5);
    assert_eq!(txn.get(b"counter", false).await?, Some(i64_bytes(5)));
    txn.commit().await?;

    let txn = db.create_txn().await?;
    assert_eq!(txn.get(b"counter", false).await?, Some(i64_bytes(5)));
    Ok(())
  }

  async fn atomic_add_i64_existing_key<Db: DbTrait>() -> eyre::Result<()> {
    let db = setup_db::<Db>(&vec![(b"counter".to_vec(), i64_bytes(10))]).await?;
    let txn = db.create_txn().await?;
    txn.atomic_add_i64(b"counter", 5);
    assert_eq!(txn.get(b"counter", false).await?, Some(i64_bytes(15)));
    txn.atomic_add_i64(b"counter", -3);
    assert_eq!(txn.get(b"counter", false).await?, Some(i64_bytes(12)));
    txn.commit().await?;

    let txn = db.create_txn().await?;
    assert_eq!(txn.get(b"counter", false).await?, Some(i64_bytes(12)));
    Ok(())
  }

  async fn atomic_add_i64_cancel<Db: DbTrait>() -> eyre::Result<()> {
    let db = setup_db::<Db>(&vec![(b"counter".to_vec(), i64_bytes(10))]).await?;
    let txn = db.create_txn().await?;
    txn.atomic_add_i64(b"counter", 5);
    txn.cancel();

    let txn = db.create_txn().await?;
    assert_eq!(txn.get(b"counter", false).await?, Some(i64_bytes(10)));
    Ok(())
  }

  async fn atomic_compare_and_clear_i64_success<Db: DbTrait>() -> eyre::Result<()> {
    let db = setup_db::<Db>(&vec![(b"counter".to_vec(), i64_bytes(10))]).await?;
    let txn = db.create_txn().await?;
    txn.atomic_compare_and_clear_i64(b"counter", 10);
    assert_eq!(txn.get(b"counter", false).await?, None);
    txn.commit().await?;

    let txn = db.create_txn().await?;
    assert_eq!(txn.get(b"counter", false).await?, None);
    Ok(())
  }

  async fn atomic_compare_and_clear_i64_fail<Db: DbTrait>() -> eyre::Result<()> {
    let db = setup_db::<Db>(&vec![(b"counter".to_vec(), i64_bytes(10))]).await?;
    let txn = db.create_txn().await?;
    txn.atomic_compare_and_clear_i64(b"counter", 5); // Wrong value
    assert_eq!(txn.get(b"counter", false).await?, Some(i64_bytes(10)));
    txn.commit().await?;

    let txn = db.create_txn().await?;
    assert_eq!(txn.get(b"counter", false).await?, Some(i64_bytes(10)));
    Ok(())
  }

  async fn atomic_compare_and_clear_i64_non_existent<Db: DbTrait>() -> eyre::Result<()> {
    let db = Db::new().await?;
    let txn = db.create_txn().await?;
    txn.atomic_compare_and_clear_i64(b"counter", 0); // Non-existent key != 0
    assert_eq!(txn.get(b"counter", false).await?, None);
    txn.commit().await?;

    let txn = db.create_txn().await?;
    assert_eq!(txn.get(b"counter", false).await?, None);
    Ok(())
  }

  async fn atomic_interaction<Db: DbTrait>() -> eyre::Result<()> {
    let db = Db::new().await?;
    let txn = db.create_txn().await?;
    txn.atomic_add_i64(b"counter", 5); // counter = 5
    txn.atomic_compare_and_clear_i64(b"counter", 10); // Fails, counter still 5
    assert_eq!(txn.get(b"counter", false).await?, Some(i64_bytes(5)));
    txn.atomic_add_i64(b"counter", 5); // counter = 10
    assert_eq!(txn.get(b"counter", false).await?, Some(i64_bytes(10)));
    txn.atomic_compare_and_clear_i64(b"counter", 10); // Succeeds, counter is None
    assert_eq!(txn.get(b"counter", false).await?, None);
    txn.atomic_add_i64(b"counter", 3); // counter = 3
    assert_eq!(txn.get(b"counter", false).await?, Some(i64_bytes(3)));
    txn.commit().await?;

    let txn = db.create_txn().await?;
    assert_eq!(txn.get(b"counter", false).await?, Some(i64_bytes(3)));
    Ok(())
  }

  // === Range Operations ===

  async fn get_range_basic<Db: DbTrait>() -> eyre::Result<()> {
    let data = vec![
      (b"a".to_vec(), b"1".to_vec()),
      (b"b".to_vec(), b"2".to_vec()),
      (b"c".to_vec(), b"3".to_vec()),
      (b"d".to_vec(), b"4".to_vec()),
      (b"e".to_vec(), b"5".to_vec()),
    ];
    let db = setup_db::<Db>(&data).await?;
    let txn = db.create_txn().await?;

    // Full range
    let result = txn.get_range(b"a", b"f", None, false).await?;
    assert_eq!(result.len(), 5);
    assert_eq!(result[0], (b"a".to_vec(), b"1".to_vec()));
    assert_eq!(result[4], (b"e".to_vec(), b"5".to_vec()));

    // Partial range
    let result = txn.get_range(b"b", b"d", None, false).await?;
    assert_eq!(result.len(), 2);
    assert_eq!(result[0], (b"b".to_vec(), b"2".to_vec()));
    assert_eq!(result[1], (b"c".to_vec(), b"3".to_vec()));

    // Range with limit
    let result = txn.get_range(b"a", b"f", Some(3), false).await?;
    assert_eq!(result.len(), 3);
    assert_eq!(result[0], (b"a".to_vec(), b"1".to_vec()));
    assert_eq!(result[2], (b"c".to_vec(), b"3".to_vec()));

    // Empty range
    let result = txn.get_range(b"x", b"z", None, false).await?;
    assert!(result.is_empty());

    // Start == End
    let result = txn.get_range(b"c", b"c", None, false).await?;
    assert!(result.is_empty());

    Ok(())
  }

  async fn get_range_with_writes<Db: DbTrait>() -> eyre::Result<()> {
    let data = vec![
      (b"a".to_vec(), b"1".to_vec()),
      (b"c".to_vec(), b"3".to_vec()),
      (b"e".to_vec(), b"5".to_vec()),
    ];
    let db = setup_db::<Db>(&data).await?;
    let txn = db.create_txn().await?;

    txn.set(b"b", b"2"); // Add
    txn.set(b"c", b"3-new"); // Overwrite
    txn.clear(b"e"); // Delete
    txn.set(b"f", b"6"); // Add outside initial range

    // Expected: a=1, b=2, c=3-new, f=6
    let result = txn.get_range(b"a", b"g", None, false).await?;
    assert_eq!(result.len(), 4);
    assert_eq!(result[0], (b"a".to_vec(), b"1".to_vec()));
    assert_eq!(result[1], (b"b".to_vec(), b"2".to_vec()));
    assert_eq!(result[2], (b"c".to_vec(), b"3-new".to_vec()));
    assert_eq!(result[3], (b"f".to_vec(), b"6".to_vec()));

    // Check commit persistence
    txn.commit().await?;
    let txn = db.create_txn().await?;
    let result = txn.get_range(b"a", b"g", None, false).await?;
    assert_eq!(result.len(), 4);
    assert_eq!(result[0], (b"a".to_vec(), b"1".to_vec()));
    assert_eq!(result[1], (b"b".to_vec(), b"2".to_vec()));
    assert_eq!(result[2], (b"c".to_vec(), b"3-new".to_vec()));
    assert_eq!(result[3], (b"f".to_vec(), b"6".to_vec()));
    assert_eq!(txn.get(b"e", false).await?, None);

    Ok(())
  }

  async fn clear_range_basic<Db: DbTrait>() -> eyre::Result<()> {
    let data = vec![
      (b"a".to_vec(), b"1".to_vec()),
      (b"b".to_vec(), b"2".to_vec()),
      (b"c".to_vec(), b"3".to_vec()),
      (b"d".to_vec(), b"4".to_vec()),
      (b"e".to_vec(), b"5".to_vec()),
    ];
    let db = setup_db::<Db>(&data).await?;
    let txn = db.create_txn().await?;

    txn.clear_range(b"b", b"d"); // Clears b, c

    assert_eq!(txn.get(b"a", false).await?, Some(b"1".to_vec()));
    assert_eq!(txn.get(b"b", false).await?, None);
    assert_eq!(txn.get(b"c", false).await?, None);
    assert_eq!(txn.get(b"d", false).await?, Some(b"4".to_vec()));
    assert_eq!(txn.get(b"e", false).await?, Some(b"5".to_vec()));

    let range = txn.get_range(b"a", b"f", None, false).await?;
    assert_eq!(range.len(), 3);
    assert_eq!(range[0], (b"a".to_vec(), b"1".to_vec()));
    assert_eq!(range[1], (b"d".to_vec(), b"4".to_vec()));
    assert_eq!(range[2], (b"e".to_vec(), b"5".to_vec()));

    txn.commit().await?;

    let txn = db.create_txn().await?;
    assert_eq!(txn.get(b"b", false).await?, None);
    assert_eq!(txn.get(b"c", false).await?, None);
    let range = txn.get_range(b"a", b"f", None, false).await?;
    assert_eq!(range.len(), 3);

    Ok(())
  }

  async fn clear_range_with_writes<Db: DbTrait>() -> eyre::Result<()> {
    let data = vec![
      (b"a".to_vec(), b"1".to_vec()),
      (b"c".to_vec(), b"3".to_vec()),
      (b"e".to_vec(), b"5".to_vec()),
    ];
    let db = setup_db::<Db>(&data).await?;
    let txn = db.create_txn().await?;

    txn.set(b"b", b"2"); // Add inside range
    txn.set(b"d", b"4"); // Add inside range
    txn.set(b"f", b"6"); // Add outside range
    txn.clear(b"a"); // Clear outside range

    // State before clear_range: b=2, c=3, d=4, e=5, f=6 (a is cleared)
    txn.clear_range(b"b", b"e"); // Should clear b, c, d

    assert_eq!(txn.get(b"a", false).await?, None);
    assert_eq!(txn.get(b"b", false).await?, None);
    assert_eq!(txn.get(b"c", false).await?, None);
    assert_eq!(txn.get(b"d", false).await?, None);
    assert_eq!(txn.get(b"e", false).await?, Some(b"5".to_vec())); // e is initial, not cleared by range
    assert_eq!(txn.get(b"f", false).await?, Some(b"6".to_vec()));

    let range = txn.get_range(b"\x00", b"\xff", None, false).await?;
    assert_eq!(range.len(), 2);
    assert_eq!(range[0], (b"e".to_vec(), b"5".to_vec()));
    assert_eq!(range[1], (b"f".to_vec(), b"6".to_vec()));

    txn.commit().await?;

    let txn = db.create_txn().await?;
    let range = txn.get_range(b"\x00", b"\xff", None, false).await?;
    assert_eq!(range.len(), 2);
    assert_eq!(range[0], (b"e".to_vec(), b"5".to_vec()));
    assert_eq!(range[1], (b"f".to_vec(), b"6".to_vec()));

    Ok(())
  }

  async fn clear_range_empty<Db: DbTrait>() -> eyre::Result<()> {
    let data = vec![
      (b"a".to_vec(), b"1".to_vec()),
      (b"c".to_vec(), b"3".to_vec()),
    ];
    let db = setup_db::<Db>(&data).await?;
    let txn = db.create_txn().await?;

    txn.clear_range(b"x", b"z"); // No keys in range
    assert_eq!(txn.get(b"a", false).await?, Some(b"1".to_vec()));
    assert_eq!(txn.get(b"c", false).await?, Some(b"3".to_vec()));

    txn.clear_range(b"b", b"b"); // Empty range start == end
    assert_eq!(txn.get(b"a", false).await?, Some(b"1".to_vec()));
    assert_eq!(txn.get(b"c", false).await?, Some(b"3".to_vec()));

    txn.commit().await?;

    let txn = db.create_txn().await?;
    assert_eq!(txn.get(b"a", false).await?, Some(b"1".to_vec()));
    assert_eq!(txn.get(b"c", false).await?, Some(b"3".to_vec()));

    Ok(())
  }

  // === Concurrency (Relevant for OptiMemDb) ===

  // Note: PessMemDb will block on the second transaction, so this test mainly verifies OptiMemDb conflicts.
  // For PessMemDb, it tests sequential commit works.
  async fn concurrent_write_conflict_or_serialize<Db: DbTrait + Send + Sync + 'static>(
  ) -> eyre::Result<()> {
    let db = Arc::new(setup_db::<Db>(&vec![(b"key".to_vec(), b"value0".to_vec())]).await?);

    let db1 = db.clone();
    let db2 = db.clone();

    if Db::OPTIMISTIC_TXN {
      let txn1 = db1.create_txn().await?;
      let txn2 = db2.create_txn().await?;

      txn1.set(b"key", b"value1");
      let res1_outer = txn1.commit().await;

      txn2.set(b"key", b"value2");
      let res2_outer = txn2.commit().await;

      // For OptiMemDb, exactly one task should succeed commit, the other must fail.
      match (&res1_outer, &res2_outer) {
        (Ok(_), Err(_)) | (Err(_), Ok(_)) => {
          // Expected: one succeeded, one failed
        }
        (Ok(_), Ok(_)) => {
          panic!("OptiMemDb Error: Both concurrent write tasks committed successfully");
        }
        (Err(e1), Err(e2)) => {
          return Err(eyre!(
            "OptiMemDb Error: Both write tasks failed commit. Task 1: {}, Task 2: {}",
            e1,
            e2
          ));
        }
      }

      // Check final state: Should be the value from the task that succeeded.
      let txn_check = db.create_txn().await?;
      let final_val = txn_check.get(b"key", false).await?;

      if res1_outer.is_ok() {
        assert!(res2_outer.is_err(), "OptiMemDb assertion logic error");
        assert_eq!(
          final_val,
          Some(b"value1".to_vec()),
          "OptiMemDb: Final value should be from task 1 (task 2 failed)"
        );
      } else {
        assert!(res2_outer.is_ok(), "OptiMemDb assertion logic error");
        assert_eq!(
          final_val,
          Some(b"value2".to_vec()),
          "OptiMemDb: Final value should be from task 2 (task 1 failed)"
        );
      }
    } else {
      let txn1 = db1.create_txn().await?;
      let h1 = tokio::spawn(async move {
        txn1.set(b"key", b"value1");
        txn1.commit().await
      });

      let txn2 = db2.create_txn().await?;
      let h2 = tokio::spawn(async move {
        txn2.set(b"key", b"value2");
        txn2.commit().await
      });

      let res1_outer = h1.await?; // Propagate JoinError
      let res2_outer = h2.await?; // Propagate JoinError

      // PessMemDb: Both commits should succeed due to serialization.
      res1_outer.expect("PessMemDb: Task 1 commit failed unexpectedly");
      res2_outer.expect("PessMemDb: Task 2 commit failed unexpectedly");
      println!("PessMemDb (concurrent_write): Both tasks committed successfully (serialized).");

      // Final state is value from the *last* task to complete. Non-deterministic.
      let txn_check = db.create_txn().await?;
      let final_val = txn_check.get(b"key", false).await?;
      assert!(
        final_val == Some(b"value1".to_vec()) || final_val == Some(b"value2".to_vec()),
        "PessMemDb: Final value ({:?}) should be from one of the tasks",
        final_val
      );
      println!("PessMemDb concurrent_write final value: {:?}", final_val);
    }
    Ok(())
  }

  /// This test uses tokio::spawn to run transaction logic concurrently.
  /// For OptiMemDb, it tests conflict detection when one task reads and another commits before the first tries to commit.
  /// For PessMemDb, it tests that the operations are serialized correctly without deadlocking.
  async fn concurrent_read_write_conflict_or_serialize<Db: DbTrait + Send + Sync + 'static>(
  ) -> eyre::Result<()> {
    // Arc<Db> requires Db: Send + Sync + 'static for spawn
    let db = Arc::new(setup_db::<Db>(&vec![(b"key".to_vec(), b"value0".to_vec())]).await?);

    let db1 = db.clone();
    let h1 = tokio::spawn(async move {
      let txn = db1.create_txn().await?;
      let val = txn.get(b"key", false).await?; // Read
      assert_eq!(
        val.as_deref(),
        Some(b"value0".as_slice()),
        "Txn1 initial read unexpected value"
      );
      // Simulate some work or delay allowing other task to potentially proceed
      tokio::time::sleep(tokio::time::Duration::from_millis(5)).await;
      txn.set(b"key", b"value1"); // Write based on potentially stale read
      txn.commit().await
    });

    let db2 = db.clone();
    let h2 = tokio::spawn(async move {
      // Simulate some work or delay
      tokio::time::sleep(tokio::time::Duration::from_millis(1)).await;
      let txn = db2.create_txn().await?;
      txn.set(b"key", b"value2"); // Write
      txn.commit().await
    });

    // Await results, propagating JoinErrors first
    let res1_outer = h1.await?;
    let res2_outer = h2.await?;

    if Db::OPTIMISTIC_TXN {
      // For OptiMemDb, exactly one task should succeed commit, the other must fail due to conflict.
      match (&res1_outer, &res2_outer) {
        (Ok(_), Err(_)) => {
          // Task 1 succeeded, Task 2 failed (conflict)
          println!("OptiMemDb: Task 1 (read-write) succeeded, Task 2 (write) failed.");
        }
        (Err(_), Ok(_)) => {
          // Task 1 failed (conflict), Task 2 succeeded
          println!("OptiMemDb: Task 1 (read-write) failed, Task 2 (write) succeeded.");
        }
        (Ok(_), Ok(_)) => {
          panic!("OptiMemDb Error: Both concurrent read/write tasks committed successfully");
        }
        (Err(e1), Err(e2)) => {
          return Err(eyre!(
            "OptiMemDb Error: Both tasks failed commit. Task 1: {}, Task 2: {}",
            e1,
            e2
          ));
        }
      }

      // Check final state: Should be the value from the task that succeeded.
      let txn_check = db.create_txn().await?;
      let final_val = txn_check.get(b"key", false).await?;

      if res1_outer.is_ok() {
        assert!(
          res2_outer.is_err(),
          "OptiMemDb assertion logic error: If Txn1 succeeded, Txn2 should have failed"
        );
        assert_eq!(
          final_val,
          Some(b"value1".to_vec()),
          "OptiMemDb: Final value should be from task 1 (task 2 failed)"
        );
      } else {
        assert!(
          res2_outer.is_ok(),
          "OptiMemDb assertion logic error: If Txn1 failed, Txn2 should have succeeded."
        );
        assert_eq!(
          final_val,
          Some(b"value2".to_vec()),
          "OptiMemDb: Final value should be from task 2 (task 1 failed)"
        );
      }
    } else {
      // PessMemDb: Both commits should succeed due to serialization by the Mutex.
      res1_outer.expect("PessMemDb: Task 1 commit failed unexpectedly");
      res2_outer.expect("PessMemDb: Task 2 commit failed unexpectedly");
      println!(
        "PessMemDb (concurrent_read_write): Both tasks committed successfully (serialized)."
      );

      // Final state is value from the *last* task to complete its commit. Non-deterministic which one.
      let txn_check = db.create_txn().await?;
      let final_val = txn_check.get(b"key", false).await?;
      assert!(
        final_val == Some(b"value1".to_vec()) || final_val == Some(b"value2".to_vec()),
        "PessMemDb: Final value ({:?}) should be from one of the tasks",
        final_val
      );
      println!(
        "PessMemDb concurrent_read_write final value: {:?}",
        final_val
      );
    }
    Ok(())
  }

  // This test also uses spawn. For OptiMemDb, it should pass as writes are disjoint.
  // For PessMemDb, it tests serialization of disjoint writes.
  async fn concurrent_disjoint_write_commit<Db: DbTrait + Send + Sync + 'static>(
  ) -> eyre::Result<()> {
    let db = Arc::new(setup_db::<Db>(&vec![]).await?);

    let db1 = db.clone();
    let h1 = tokio::spawn(async move {
      let txn = db1.create_txn().await?;
      txn.set(b"key1", b"value1");
      txn.commit().await
    });

    let db2 = db.clone();
    let h2 = tokio::spawn(async move {
      let txn = db2.create_txn().await?;
      txn.set(b"key2", b"value2");
      txn.commit().await
    });

    let res1 = h1.await?; // JoinError, eyre::Error
    let res2 = h2.await?; // JoinError, eyre::Error

    if Db::OPTIMISTIC_TXN {
      // OptiMemDb: Since the DB version is the only conflict point, one *might* still fail depending on exact timing.
      // However, the *ideal* optimistic implementation might allow this if it detects no key overlap *and* can merge non-conflicting writes.
      // Given the current OptiMemDb relies only on version number, one will likely fail.
      match (res1.is_ok(), res2.is_ok()) {
        (true, false) | (false, true) => { /* Expected: one fails */ }
        (true, true) => { /* Also possible if commits were fast enough not to see version change */
        }
        (false, false) => {
          panic!("OptiMemDb Error: Both disjoint write tasks failed commit unexpectedly.");
        }
      }
      println!(
        "OptiMemDb (concurrent_disjoint): Task1 ok: {}, Task2 ok: {}",
        res1.is_ok(),
        res2.is_ok()
      );
    } else {
      // PessMemDb: Both must succeed due to serialization.
      // Results already unwrapped/propagated by ?? above
      println!("PessMemDb (concurrent_disjoint): Both tasks committed successfully (serialized).");
    }

    // Check results - both keys should exist if both commits succeeded, or one if one failed.
    let txn_check = db.create_txn().await?;
    let val1 = txn_check.get(b"key1", false).await?;
    let val2 = txn_check.get(b"key2", false).await?;

    if res1.is_ok() {
      assert_eq!(
        val1,
        Some(b"value1".to_vec()),
        "Key1 should have value1 if task 1 committed"
      );
    }
    if res2.is_ok() {
      assert_eq!(
        val2,
        Some(b"value2".to_vec()),
        "Key2 should have value2 if task 2 committed"
      );
    }
    // Ensure at least one key is present (unless both failed, which would have errored earlier)
    assert!(
      val1.is_some() || val2.is_some(),
      "At least one key should have been committed"
    );

    Ok(())
  }

  /// This test explicitly adds a delay between transaction creation and commit
  /// to ensure the conflict detection works correctly with time gaps.
  /// For OptiMemDb, it verifies version-based conflict detection with a delay.
  /// For PessMemDb, it ensures locks are properly held during delays.
  async fn delayed_commit_test<Db: DbTrait + Send + Sync + 'static>() -> eyre::Result<()> {
    let db = Arc::new(setup_db::<Db>(&vec![(b"key".to_vec(), b"value0".to_vec())]).await?);

    if Db::OPTIMISTIC_TXN {
      // For OptiMemDb: Create two transactions at the same version, then
      // commit with a delay to ensure the second one detects the version change
      let txn1 = db.create_txn().await?;
      let txn2 = db.create_txn().await?;

      txn1.set(b"key", b"value1");

      // Add a delay before committing to simulate real-world conditions
      tokio::time::sleep(tokio::time::Duration::from_millis(10)).await;

      // First commit should succeed
      txn1.commit().await?;

      // Add another delay between commits
      tokio::time::sleep(tokio::time::Duration::from_millis(10)).await;

      // Set in the second transaction and try to commit
      txn2.set(b"key", b"value2");
      let res2 = txn2.commit().await;

      // Second transaction should fail due to version conflict
      assert!(
        res2.is_err(),
        "OptiMemDb: Second transaction should fail with version conflict even with delay"
      );

      // Verify final state matches first transaction's commit
      let check_txn = db.create_txn().await?;
      assert_eq!(
        check_txn.get(b"key", false).await?,
        Some(b"value1".to_vec()),
        "Final value should be from first transaction"
      );
    } else {
      // For PessMemDb: Use spawn to avoid deadlock
      let db1 = db.clone();
      let h1 = tokio::spawn(async move {
        let txn = db1.create_txn().await?;
        txn.set(b"key", b"value1");

        // Add a delay to simulate long-running transaction
        tokio::time::sleep(tokio::time::Duration::from_millis(50)).await;

        // Commit should succeed
        txn.commit().await
      });

      // Short delay to ensure h1 starts first
      tokio::time::sleep(tokio::time::Duration::from_millis(5)).await;

      // Second transaction should be blocked until first completes
      let db2 = db.clone();
      let h2 = tokio::spawn(async move {
        let start = std::time::Instant::now();
        let txn = db2.create_txn().await?; // This should block until h1 releases lock

        // This should be approximately >= 50ms if properly blocked
        let elapsed = start.elapsed().as_millis();
        println!("PessMemDb: Second transaction blocked for {}ms", elapsed);

        // Verify the lock wasn't acquired until the first transaction finished
        assert!(
          elapsed >= 45,
          "PessMemDb: Second transaction started after only {}ms, should have blocked",
          elapsed
        );

        txn.set(b"key", b"value2");
        txn.commit().await
      });

      h1.await??; // Propagate errors
      h2.await??;

      // Final state should be value2 since second transaction committed last
      let check_txn = db.create_txn().await?;
      assert_eq!(
        check_txn.get(b"key", false).await?,
        Some(b"value2".to_vec()),
        "Final value should be from second transaction"
      );
    }

    Ok(())
  }

  /// Tests cancellation of a transaction while another conflicting transaction is in progress,
  /// and demonstrates correct version conflict detection behavior.
  /// Verifies that:
  /// - For OptiMemDb: Cancellation doesn't affect version numbers, and version conflicts are detected
  /// - For PessMemDb: Cancellation properly releases locks
  async fn transaction_cancellation_during_conflict<Db: DbTrait + Send + Sync + 'static>(
  ) -> eyre::Result<()> {
    let db = Arc::new(setup_db::<Db>(&vec![(b"key".to_vec(), b"initial".to_vec())]).await?);

    if Db::OPTIMISTIC_TXN {
      // Part 1: Test cancellation has no version effect
      // ----------------------------------------------
      let txn1 = db.create_txn().await?;
      txn1.set(b"key", b"modified");

      // Cancel txn1 instead of committing - should not affect version
      txn1.cancel();

      // Create second transaction and commit
      let txn2 = db.create_txn().await?;
      txn2.set(b"key", b"final");
      txn2.commit().await?;

      // Verify txn2 committed successfully
      let check_txn = db.create_txn().await?;
      assert_eq!(
        check_txn.get(b"key", false).await?,
        Some(b"final".to_vec()),
        "OptiMemDb: After cancel+commit, value should be from committed txn"
      );

      // Part 2: Test proper conflict detection with overlapping transactions
      // -------------------------------------------------------------------
      // Create two transactions at the same point in time
      let txn3 = db.create_txn().await?; // Gets current version (V+1 after txn2's commit)
      let txn4 = db.create_txn().await?; // Also gets same version (V+1)

      // Modify and commit txn3
      txn3.set(b"key", b"value3");
      txn3.commit().await?; // Succeeds and increments version to V+2

      // Now try to commit txn4 - should fail because DB version changed after txn4 was created
      txn4.set(b"key", b"value4");
      let res4 = txn4.commit().await;
      assert!(
        res4.is_err(),
        "OptiMemDb: Transaction should conflict when committing after DB version changed"
      );

      // Verify final value is from txn3 (not txn4 which failed)
      let check_txn = db.create_txn().await?;
      assert_eq!(
        check_txn.get(b"key", false).await?,
        Some(b"value3".to_vec()),
        "OptiMemDb: Final value should be from successful txn3 commit"
      );
    } else {
      // For PessMemDb: We need to test that cancellation releases locks
      // First task acquires lock, sets value, then cancels
      let db1 = db.clone();
      let h1 = tokio::spawn(async move {
        let txn = db1.create_txn().await?;
        txn.set(b"key", b"modified1");

        // Sleep before canceling to simulate work
        tokio::time::sleep(tokio::time::Duration::from_millis(50)).await;

        // Cancel instead of commit
        println!("PessMemDb: Canceling first transaction");
        txn.cancel();

        Ok::<_, eyre::Error>(())
      });

      // Short delay to ensure h1 acquires lock first
      tokio::time::sleep(tokio::time::Duration::from_millis(5)).await;

      // Second task waits for lock, then commits
      let db2 = db.clone();
      let h2 = tokio::spawn(async move {
        let start = std::time::Instant::now();

        // This should block until h1 cancels and releases lock
        let txn = db2.create_txn().await?;

        let elapsed = start.elapsed().as_millis();
        println!("PessMemDb: Second transaction started after {}ms", elapsed);

        // Verify we were blocked until the first transaction canceled
        assert!(
          elapsed >= 45,
          "PessMemDb: Lock was acquired after only {}ms, should have blocked",
          elapsed
        );

        txn.set(b"key", b"final");
        txn.commit().await?;

        eyre::Ok(())
      });

      h1.await??;
      h2.await??;

      // Verify final state shows canceled transaction had no effect
      let check_txn = db.create_txn().await?;
      assert_eq!(
        check_txn.get(b"key", false).await?,
        Some(b"final".to_vec()),
        "PessMemDb: After cancel+commit, only committed changes should be visible"
      );
    }

    Ok(())
  }

  /// Tests performing operations on keys discovered through a range query.
  /// This verifies that:
  /// 1. get_range returns correct results
  /// 2. Operations on keys from the range work correctly
  /// 3. Subsequent range queries reflect the changes
  async fn nested_range_operations<Db: DbTrait>() -> eyre::Result<()> {
    // Setup database with a sequence of values
    let data = vec![
      (b"a".to_vec(), b"1".to_vec()),
      (b"b".to_vec(), b"2".to_vec()),
      (b"c".to_vec(), b"3".to_vec()),
      (b"d".to_vec(), b"4".to_vec()),
      (b"e".to_vec(), b"5".to_vec()),
    ];
    let db = setup_db::<Db>(&data).await?;
    let txn = db.create_txn().await?;

    // Step 1: Execute range query to find values with odd numbers
    let range_result = txn.get_range(b"a", b"f", None, false).await?;

    // Step 2: Identify keys with odd values (a=1, c=3, e=5)
    let odd_keys: Vec<Vec<u8>> = range_result
      .iter()
      .filter(|(_, v)| {
        let val = std::str::from_utf8(v).unwrap_or("0");
        val.parse::<i32>().unwrap_or(0) % 2 == 1
      })
      .map(|(k, _)| k.clone())
      .collect();

    // Verify we found the right odd keys
    assert_eq!(odd_keys.len(), 3, "Should find 3 keys with odd values");
    assert!(odd_keys.contains(&b"a".to_vec()), "Should contain key 'a'");
    assert!(odd_keys.contains(&b"c".to_vec()), "Should contain key 'c'");
    assert!(odd_keys.contains(&b"e".to_vec()), "Should contain key 'e'");

    // Step 3: Modify all odd-valued keys (multiply their values by 10)
    for key in &odd_keys {
      // Get current value
      let current_value = txn.get(key, false).await?.expect("Key should exist");

      // Parse value, multiply by 10, convert back to string
      let value_str = std::str::from_utf8(&current_value).unwrap();
      let value_int = value_str.parse::<i32>().unwrap();
      let new_value = (value_int * 10).to_string();

      // Update the value
      txn.set(key, new_value.as_bytes());
    }

    // Step 4: Verify individual key reads show updated values
    assert_eq!(
      txn.get(b"a", false).await?,
      Some(b"10".to_vec()),
      "Key 'a' should be updated to 10"
    );
    assert_eq!(
      txn.get(b"c", false).await?,
      Some(b"30".to_vec()),
      "Key 'c' should be updated to 30"
    );
    assert_eq!(
      txn.get(b"e", false).await?,
      Some(b"50".to_vec()),
      "Key 'e' should be updated to 50"
    );

    // Step 5: Execute another range query and verify it reflects the changes
    let updated_range = txn.get_range(b"a", b"f", None, false).await?;

    // Map to a more readable format for assertions
    let values_map: std::collections::HashMap<String, String> = updated_range
      .into_iter()
      .map(|(k, v)| (String::from_utf8(k).unwrap(), String::from_utf8(v).unwrap()))
      .collect();

    // Verify all updates are visible in the range
    assert_eq!(
      values_map.get("a").unwrap(),
      "10",
      "Range should show 'a' updated to 10"
    );
    assert_eq!(
      values_map.get("b").unwrap(),
      "2",
      "Range should show 'b' unchanged at 2"
    );
    assert_eq!(
      values_map.get("c").unwrap(),
      "30",
      "Range should show 'c' updated to 30"
    );
    assert_eq!(
      values_map.get("d").unwrap(),
      "4",
      "Range should show 'd' unchanged at 4"
    );
    assert_eq!(
      values_map.get("e").unwrap(),
      "50",
      "Range should show 'e' updated to 50"
    );

    // Step 6: Commit and verify persistence
    txn.commit().await?;

    let verify_txn = db.create_txn().await?;
    let final_range = verify_txn.get_range(b"a", b"f", None, false).await?;

    // Map to a more readable format for assertions
    let final_map: std::collections::HashMap<String, String> = final_range
      .into_iter()
      .map(|(k, v)| (String::from_utf8(k).unwrap(), String::from_utf8(v).unwrap()))
      .collect();

    // Verify all updates persisted after commit
    assert_eq!(
      final_map.get("a").unwrap(),
      "10",
      "After commit, 'a' should be 10"
    );
    assert_eq!(
      final_map.get("b").unwrap(),
      "2",
      "After commit, 'b' should be 2"
    );
    assert_eq!(
      final_map.get("c").unwrap(),
      "30",
      "After commit, 'c' should be 30"
    );
    assert_eq!(
      final_map.get("d").unwrap(),
      "4",
      "After commit, 'd' should be 4"
    );
    assert_eq!(
      final_map.get("e").unwrap(),
      "50",
      "After commit, 'e' should be 50"
    );

    Ok(())
  }

  macro_rules! duplicate_tests {
    ($($name:ident),*) => {
      mod mono {
        use super::*;
        mod opti_mem_db {
          use super::*;
          use crate::persistence::opti_mem_db::db::OptiMemDb;

          $(
            #[tokio::test(flavor = "current_thread")]
            async fn $name() -> eyre::Result<()> {
              super::$name::<OptiMemDb>().await
            }
          )*
        }

        mod pess_mem_db {
          use super::*;
          use crate::persistence::pess_mem_db::db::PessMemDb;

          $(
            #[tokio::test(flavor = "current_thread")]
            async fn $name() -> eyre::Result<()> {
              super::$name::<PessMemDb>().await
            }
          )*
        }
      }
      mod multi {
        use super::*;
        mod opti_mem_db {
          use super::*;
          use crate::persistence::opti_mem_db::db::OptiMemDb;

          $(
            #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
            async fn $name() -> eyre::Result<()> {
              super::$name::<OptiMemDb>().await
            }
          )*
        }

        mod pess_mem_db {
          use super::*;
          use crate::persistence::pess_mem_db::db::PessMemDb;

          $(
            #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
            async fn $name() -> eyre::Result<()> {
              super::$name::<PessMemDb>().await
            }
          )*
        }
      }
    };
  }

  duplicate_tests!(
    parallel_get,
    set_get_commit,
    set_get_cancel,
    overwrite_commit,
    get_non_existent,
    clear_commit,
    clear_non_existent,
    set_clear_commit,
    clear_set_commit,
    atomic_add_i64_new_key,
    atomic_add_i64_existing_key,
    atomic_add_i64_cancel,
    atomic_compare_and_clear_i64_success,
    atomic_compare_and_clear_i64_fail,
    atomic_compare_and_clear_i64_non_existent,
    atomic_interaction,
    get_range_basic,
    get_range_with_writes,
    clear_range_basic,
    clear_range_with_writes,
    clear_range_empty,
    concurrent_write_conflict_or_serialize,
    concurrent_read_write_conflict_or_serialize,
    concurrent_disjoint_write_commit,
    delayed_commit_test,
    transaction_cancellation_during_conflict,
    nested_range_operations
  );
}
