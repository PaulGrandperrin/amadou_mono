import 'dart:convert';

import 'package:flutter/foundation.dart';
import 'package:riverpod_annotation/riverpod_annotation.dart';

import '../services/drift.dart' as drift;
import '../models/conversation.dart' as models;
import '../models/message.dart' as models;
import 'db.dart';

part 'conversation.g.dart';

@riverpod
class Conversation extends _$Conversation {
  late final String _userId;

  @override
  Stream<models.Conversation> build(String userId) {
    _userId = userId;
    final db = ref.watch(dbProvider);

    return db.watchConversation(userId).map((c) =>
      models.Conversation(
        userId: c.userId,
        messages: (jsonDecode(c.messagesJson) as List<dynamic>)
          .map((e) => models.Message.fromJson(e))
          .toList(),
      )
    );
  }
}
