import 'package:riverpod_annotation/riverpod_annotation.dart';

import '../services/drift.dart' as drift;
import 'db.dart';

part 'conversation.g.dart';

@riverpod
class Conversation extends _$Conversation {
  late final String _userId;

  @override
  Stream<drift.Conversation> build(String userId) {
    _userId = userId;
    final db = ref.watch(dbProvider);
    return db.watchConversation(userId);
  }
}
