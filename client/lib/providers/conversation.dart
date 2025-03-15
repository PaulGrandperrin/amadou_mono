import 'package:amadou/providers/user.dart';
import 'package:logging/logging.dart';
import 'package:riverpod_annotation/riverpod_annotation.dart';
import 'package:rxdart/rxdart.dart';

import '../models/conversation.dart' as models;
import 'db.dart';

part 'conversation.g.dart';

final log = Logger('ConversationProvider');

@Riverpod(keepAlive: false)
class Conversation extends _$Conversation {
  late final String _userId;

  @override
  Stream<models.Conversation> build(String userId) async* {
    _userId = userId;
    final db = ref.watch(dbProvider);

    final user = await ref.watch(userProvider(userId).future);

    yield* db.watchConversation(userId).map((d) {
      final m = models.Conversation.fromDrift(d, user.name);
      log.info("streaming $userId=$m");
      return m;
    });

    // equivalent code using rxdart
    // return db.watchConversation(userId)
    //   .switchMap((c) => db
    //     .watchUser(c.userId)
    //     .map((u) => models.Conversation.fromDrift(c, u.name))
    //   );
  }
}
