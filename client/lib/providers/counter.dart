import 'package:logging/logging.dart';
import 'package:riverpod_annotation/riverpod_annotation.dart';

import 'db.dart';

part 'counter.g.dart';

final log = Logger('CounterProvider');

@Riverpod() // automatic disposal
class Counter extends _$Counter {
  late final String _id;

  @override
  Stream<int> build(String id) {
    _id = id;
    final db = ref.watch(dbProvider);
    return db.watchCounter(id).map((m) {
      log.info("streaming $id=$m");
      return m;
    });
  }

  Future<void> increment() async {
    final db = ref.read(dbProvider);
    await db.incrementCounter(_id);
  }

  Future<void> set(int value) async {
    final db = ref.read(dbProvider);
    await db.setCounter(_id, value);
  }
}
