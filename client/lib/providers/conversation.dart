import 'package:amadou/providers/user.dart';
import 'package:hooks_riverpod/misc.dart' show ProviderDisposedException;
import 'package:logging/logging.dart';
import 'package:riverpod_annotation/riverpod_annotation.dart';

import '../models/conversation.dart' as models;
import 'db.dart';

part 'conversation.g.dart';

final log = Logger('ConversationProvider');

@riverpod
class Conversation extends _$Conversation {
  @override
  Stream<models.Conversation> build(String userId) async* {
    final db = ref.watch(dbProvider);

    final String userName;
    try {
      userName = (await ref.watch(userProvider(userId).future)).name;
    } on ProviderDisposedException {
      if (!ref.mounted) return;
      rethrow;
    }
    yield* db.watchConversation(userId).map((d) {
      // asyncMap?
      final m = models.Conversation.fromDrift(d, userName);
      log.info(
        'streaming conversation $userId (${m.messages.length} messages)',
      );
      return m;
    });
  }
}
