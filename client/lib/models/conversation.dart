import 'dart:convert';

import '../services/drift.dart' as drift;
import 'message.dart';

class Conversation {
  final String userId;
  final List<Message> messages;

  Conversation({
    required this.userId,
    required this.messages,
  });

  factory Conversation.fromDrift(drift.Conversation c) {
    return Conversation(
      userId: c.userId,
      messages: (jsonDecode(c.messagesJson) as List<dynamic>)
        .map((e) => Message.fromJson(e))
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