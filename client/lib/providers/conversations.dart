import 'package:amadou/providers/user.dart';
import 'package:riverpod_annotation/riverpod_annotation.dart';
import 'package:tuple/tuple.dart';

import '../models/conversation.dart' as models;
import '../services/drift.dart' as drift;
import 'db.dart';

part 'conversations.g.dart';

@Riverpod(keepAlive: true)
class Conversations extends _$Conversations {

  @override
  Stream<List<Tuple2<models.Conversation, drift.User>>> build() {
    final db = ref.watch(dbProvider);
    return db.watchConversations().map(
      (l) => l.map(
        (c) => Tuple2(models.Conversation.fromDrift(c), ref.watch(userProvider(c.userId)).value)
      )
      .where((t) => (t.item2 != null)).map((t) => Tuple2(t.item1, t.item2!)) // really super annoying that filterMap() doesn't exist
      .toList()
    );
  }

  Future<void> add(models.Conversation conversation) async {
    final db = ref.read(dbProvider);
    await db.addConversation(conversation.toDrift());
  }
}
