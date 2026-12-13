import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:logging/logging.dart';

import '../services/drift.dart' as drift;
import 'db.dart';

final log = Logger('UserProvider');

// We can't use the annotation-based code generation here because the stream produces freezed objects: https://github.com/rrousselGit/riverpod/issues/4363

final userProvider =
    StreamNotifierProvider.family<UserNotifier, drift.User, String>(
      UserNotifier.new,
    );

class UserNotifier extends StreamNotifier<drift.User> {
  final String _userId;

  UserNotifier(this._userId);

  @override
  Stream<drift.User> build() {
    final db = ref.watch(dbProvider);
    return db.watchUser(_userId).map((m) {
      log.info('streaming user $_userId');
      return m;
    });
  }
}
