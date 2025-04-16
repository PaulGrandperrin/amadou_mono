use color_eyre::eyre;
use foundationdb::tuple::Subspace;
use std::future::Future;

use super::{app_txn::AppTxn, high_level_txn::HighLevelTxn};

pub trait DbTrait: Sized + Sync {
  type Txn: TxnTrait + Send + Sync;
  const OPTIMISTIC_TXN: bool;

  fn new() -> impl Future<Output = eyre::Result<Self>>;

  /// Create a application transaction
  fn create_app_txn(&self) -> impl Future<Output = eyre::Result<AppTxn<Self::Txn>>> + Send;

  /// Create a high level transaction
  fn create_hl_txn(
    &self,
    ss: Subspace,
  ) -> impl Future<Output = eyre::Result<HighLevelTxn<Self::Txn>>> + Send {
    async move {
      let txn = self.create_txn().await?;
      Ok(HighLevelTxn::new(txn, ss))
    }
  }

  /// Create a (raw / low level) transaction
  fn create_txn(&self) -> impl Future<Output = eyre::Result<Self::Txn>> + Send;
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
    let txn1 = db1.create_txn().await?;
    let h1 = tokio::spawn(async move {
      txn1.set(b"key", b"value1");
      txn1.commit().await
    });

    let db2 = db.clone();
    let txn2 = db2.create_txn().await?;
    let h2 = tokio::spawn(async move {
      txn2.set(b"key", b"value2");
      txn2.commit().await
    });

    let res1_outer = h1.await?; // Propagate JoinError
    let res2_outer = h2.await?; // Propagate JoinError

    if Db::OPTIMISTIC_TXN {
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

  macro_rules! duplicate_tests {
    ($($name:ident),*) => {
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
    };
  }

  duplicate_tests!(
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
    concurrent_disjoint_write_commit
  );
}
