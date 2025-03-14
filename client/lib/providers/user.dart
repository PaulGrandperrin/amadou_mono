import 'package:logging/logging.dart';
import 'package:riverpod_annotation/riverpod_annotation.dart';

import '../services/drift.dart' as drift;
import 'db.dart';

part 'user.g.dart';

final log = Logger('UserProvider');

@Riverpod(keepAlive: true) // TODO check why removing the keepalive cause the provider to be rebuilt in a loop
class User extends _$User {
  late final String _userId;

  @override
  Stream<drift.User> build(String userId) {
    _userId = userId;
    final db = ref.watch(dbProvider);
    return db.watchUser(userId).map((m) {
      log.info("streaming $userId=$m");
      return m;
    });
  }

}