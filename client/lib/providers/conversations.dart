import 'package:amadou/providers/user.dart';
import 'package:logging/logging.dart';
import 'package:riverpod_annotation/riverpod_annotation.dart';
import 'package:tuple/tuple.dart';

import '../models/conversation.dart' as models;
import '../services/drift.dart' as drift;
import 'db.dart';

part 'conversations.g.dart';

final log = Logger('ConversationsProvider');

@Riverpod(keepAlive: false)
class Conversations extends _$Conversations {

  @override
  Stream<List<Tuple2<models.Conversation, drift.User>>> build() {
    final db = ref.watch(dbProvider);
    return db.watchConversations().map((l) {
      final a = l.map(
        (c) => Tuple2(models.Conversation.fromDrift(c), ref.watch(userProvider(c.userId)).value)
      )
      .where((t) => (t.item2 != null)).map((t) => Tuple2(t.item1, t.item2!)) // really super annoying that filterMap() doesn't exist
      .toList();
      log.info("streaming $a");
      return a;
    });
  }

  Future<void> add(models.Conversation conversation) async {
    final db = ref.read(dbProvider);
    await db.addConversation(conversation.toDrift());
  }
}
