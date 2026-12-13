import 'package:amadou/providers/user.dart';
import 'package:logging/logging.dart';
import 'package:riverpod_annotation/riverpod_annotation.dart';

import '../models/conversation.dart' as models;
import 'db.dart';

part 'conversation.g.dart';

final log = Logger('ConversationProvider');

@Riverpod(keepAlive: false)
class Conversation extends _$Conversation {
  @override
  Stream<models.Conversation> build(String userId) async* {
    final db = ref.watch(dbProvider);

    final user = await ref.watch(userProvider(userId).future);
    yield* db.watchConversation(userId).map((d) {
      // asyncMap?
      final m = models.Conversation.fromDrift(d, user.name);
      log.info(
        'streaming conversation $userId (${m.messages.length} messages)',
      );
      return m;
    });
  }
}
