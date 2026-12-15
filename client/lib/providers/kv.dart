import 'package:logging/logging.dart';
import 'package:riverpod_annotation/riverpod_annotation.dart';
import 'package:msgpack_dart/msgpack_dart.dart' as msgpack;
import 'package:rxdart/rxdart.dart';

import 'db.dart';

part 'kv.g.dart';

final log = Logger('KV');

@riverpod
class KV extends _$KV {
  @override
  Stream<dynamic> build(dynamic k) {
    final sk = msgpack.serialize(k);
    final db = ref.watch(dbProvider);
    return db.watchKV(sk).map((m) {
      final v = m != null ? msgpack.deserialize(m) : null;
      log.info('streaming $k (present=${v != null})');
      return v;
    });
  }

  Future<void> set(dynamic v) async {
    final db = ref.read(dbProvider);
    await db.setKV(msgpack.serialize(k), msgpack.serialize(v));
  }
}

@riverpod
Stream<dynamic> kVNullityChange(Ref ref, dynamic k) {
  // Will only produce an event when the value changes from null to non-null or vice versa
  final sk = msgpack.serialize(k);
  final db = ref.watch(dbProvider);
  return db
      .watchKV(sk)
      .map((m) => m != null ? msgpack.deserialize(m) : null)
      .scan<(dynamic, bool?)>((state, value, i) {
        final (last, init) = state;
        if (init == true) {
          return (value, false);
        }

        if ((last == null) != (value == null)) {
          // when nullity changes
          return (value, false);
        } else {
          return (value, null);
        }
      }, (null, true))
      .where((t) => t.$2 != null)
      .map((t) => t.$1);
}
