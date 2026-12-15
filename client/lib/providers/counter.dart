import 'package:logging/logging.dart';
import 'package:riverpod_annotation/riverpod_annotation.dart';

import 'db.dart';

part 'counter.g.dart';

final log = Logger('CounterProvider');

@riverpod
class Counter extends _$Counter {
  @override
  Stream<int> build(String id) {
    final db = ref.watch(dbProvider);
    return db.watchCounter(id).map((m) {
      log.info("streaming $id=$m");
      return m;
    });
  }

  Future<void> increment() async {
    final db = ref.read(dbProvider);
    await db.incrementCounter(id);
  }

  Future<void> set(int value) async {
    final db = ref.read(dbProvider);
    await db.setCounter(id, value);
  }
}
