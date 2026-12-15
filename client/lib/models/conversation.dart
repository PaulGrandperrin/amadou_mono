import 'dart:convert';

import 'package:freezed_annotation/freezed_annotation.dart';

import '../services/drift.dart' as drift;
import 'message.dart';

part 'conversation.freezed.dart';

// part 'conversation.g.dart';

@Freezed(when: FreezedWhenOptions.none, map: FreezedMapOptions.none)
class Conversation with _$Conversation {
  const Conversation({
    required this.userId,
    required this.correspondantName,
    required this.messages,
  });

  final String userId;
  final String correspondantName;
  final List<Message> messages;

  factory Conversation.fromDrift(
    drift.Conversation c,
    String correspondantName,
  ) {
    return Conversation(
      userId: c.userId,
      correspondantName: correspondantName,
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
