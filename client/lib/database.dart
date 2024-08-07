import 'package:drift/drift.dart';
import 'package:drift_flutter/drift_flutter.dart';
import 'package:flutter/foundation.dart';

part 'database.g.dart';

class Counters extends Table {
  // IntColumn get id => integer().autoIncrement()();
  TextColumn get id => text()();
  IntColumn get value => integer()();

  @override
  Set<Column> get primaryKey => {id};
}


@DriftDatabase(tables: [Counters])
class AppDatabase extends _$AppDatabase {
  AppDatabase(): super(driftDatabase(name: 'amadou', web: DriftWebOptions(
    sqlite3Wasm: Uri.parse('sqlite3.wasm'),
    driftWorker: Uri.parse('drift_worker.js'),
    onResult: (result) {
      if (result.missingFeatures.isNotEmpty) {
        debugPrint(
          'Using ${result.chosenImplementation} due to unsupported '
          'browser features: ${result.missingFeatures}');
      }
    },
  )));

  @override
  int get schemaVersion => 1;

  Future<int> getCounter(String id) {
    debugPrint('getCounter');
    return (select(counters)..where((c) => c.id.equals(id))).getSingleOrNull().then((c) => c?.value ?? 0);
  }

  Stream<int> watchCounter(String id) {
    debugPrint('watchCounter');
    return (select(counters)..where((c) => c.id.equals(id))).watchSingleOrNull().map((c) => c?.value ?? 0);
  }

  Future<void> incrementCounter(String id) async {
    debugPrint('incrementCounter');
    final currentValue = await getCounter(id);
    into(counters).insertOnConflictUpdate(CountersCompanion(id: Value(id), value: Value(currentValue + 1)));
  }

  Future<void> setCounter(String id, int value) async {
    print('setCounter');
    into(counters).insertOnConflictUpdate(CountersCompanion(id: Value(id), value: Value(value)));
  }
}
