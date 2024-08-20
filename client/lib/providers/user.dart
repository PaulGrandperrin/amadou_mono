import 'package:riverpod_annotation/riverpod_annotation.dart';

import '../services/drift.dart' as drift;
import 'db.dart';

part 'user.g.dart';

@Riverpod(keepAlive: true)
class User extends _$User {
  late final String _userId;

  @override
  Stream<drift.User> build(String userId) {
    _userId = userId;
    final db = ref.watch(dbProvider);
    return db.watchUser(userId);
  }

}