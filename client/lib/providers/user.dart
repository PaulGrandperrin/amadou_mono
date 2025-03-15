import 'package:logging/logging.dart';
import 'package:riverpod_annotation/riverpod_annotation.dart';

import '../services/drift.dart' as drift;
import 'db.dart';

part 'user.g.dart';

final log = Logger('UserProvider');

@Riverpod(keepAlive: false)
class RawUser extends _$RawUser {
  late final String _userId;

  @override
  Raw<Stream<drift.User>> build(String userId) {
    _userId = userId;
    final db = ref.watch(dbProvider);
    return db.watchUser(userId).map((m) {
      log.info("streaming $userId=$m");
      return m;
    });
  }
}

@Riverpod(keepAlive: false)
class User extends _$User {
  late final String _userId;

  @override
  Stream<drift.User> build(String userId) {
    _userId = userId;
    return ref.watch(rawUserProvider(userId));
  }
}