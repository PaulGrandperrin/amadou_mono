import 'package:riverpod_annotation/riverpod_annotation.dart';

import '../models/conversation.dart' as models;
import 'db.dart';

part 'conversation.g.dart';

@Riverpod(keepAlive: true)
class Conversation extends _$Conversation {
  late final String _userId;

  @override
  Stream<models.Conversation> build(String userId) {
    _userId = userId;
    final db = ref.watch(dbProvider);

    return db.watchConversation(userId).map(models.Conversation.fromDrift);
  }
}
