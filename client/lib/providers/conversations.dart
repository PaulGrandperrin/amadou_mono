import 'package:riverpod_annotation/riverpod_annotation.dart';

import '../models/conversation.dart' as models;
import 'db.dart';

part 'conversations.g.dart';

@Riverpod(keepAlive: true)
class Conversations extends _$Conversations {

  @override
  Stream<List<models.Conversation>> build() {
    final db = ref.watch(dbProvider);
    return db.watchConversations().map((l) => l.map(models.Conversation.fromDrift).toList());
  }
}
