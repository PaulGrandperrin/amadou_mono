import 'package:riverpod_annotation/riverpod_annotation.dart';

import '../services/drift.dart' as drift;
import 'db.dart';

part 'conversations.g.dart';

@riverpod
class Conversations extends _$Conversations {

  @override
  Stream<List<drift.Conversation>> build() {
    final db = ref.watch(dbProvider);
    return db.watchConversations();
  }
}
