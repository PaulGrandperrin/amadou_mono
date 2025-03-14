import 'dart:convert';
import 'package:freezed_annotation/freezed_annotation.dart';

import '../services/drift.dart' as drift;
import 'message.dart';

part 'conversation.freezed.dart';
// part 'conversation.g.dart';

@freezed
class Conversation with _$Conversation {
  const Conversation._();

  const factory Conversation ({
    required String userId,
    required List<Message> messages,
  }) = _Conversation;

  factory Conversation.fromDrift(drift.Conversation c) {
    return Conversation(
      userId: c.userId,
      messages: (jsonDecode(c.messagesJson) as List<dynamic>)
        .map((e) => Message.fromJson(e as Map<String, Object?>))
        .toList(),
    );
  }

  drift.Conversation toDrift() {
    return drift.Conversation(
      userId: userId,
      messagesJson: jsonEncode(messages),
    );
  }
}