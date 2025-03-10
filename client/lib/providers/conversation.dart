import 'package:logging/logging.dart';
import 'package:riverpod_annotation/riverpod_annotation.dart';

import '../models/conversation.dart' as models;
import 'db.dart';

part 'conversation.g.dart';

final log = Logger('ConversationProvider');

@Riverpod() // automatic disposal
class Conversation extends _$Conversation {
  late final String _userId;

  @override
  Stream<models.Conversation> build(String userId) {
    _userId = userId;
    final db = ref.watch(dbProvider);

    return db.watchConversation(userId).map((d) {
      final m = models.Conversation.fromDrift(d);
      log.info("streaming $userId=$m");
      return m;
    });
  }
}
