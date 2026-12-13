import 'dart:convert';

import 'package:amadou/models/conversation.dart';
import 'package:amadou/models/message.dart';
import 'package:flutter_test/flutter_test.dart';

void main() {
  group('Message JSON serialization', () {
    test('round-trips through toJson and fromJson', () {
      const msg = Message(text: 'Hello, Amadou!', isFromMe: true);
      final encoded = msg.toJson();

      expect(encoded, equals({'text': 'Hello, Amadou!', 'isFromMe': true}));
      expect(Message.fromJson(encoded), equals(msg));
    });
  });

  group('Conversation Drift serialization', () {
    test('round-trips messages through toDrift and fromDrift', () {
      const conversation = Conversation(
        userId: '42',
        correspondantName: 'Marie',
        messages: [
          Message(text: 'Hello', isFromMe: false),
          Message(text: 'World', isFromMe: true),
        ],
      );

      final driftRow = conversation.toDrift();
      expect(driftRow.userId, equals('42'));
      expect(
        jsonDecode(driftRow.messagesJson),
        equals([
          {'text': 'Hello', 'isFromMe': false},
          {'text': 'World', 'isFromMe': true},
        ]),
      );

      final restored = Conversation.fromDrift(driftRow, 'Marie');
      expect(restored, equals(conversation));
    });

    test('round-trips empty message list', () {
      const conversation = Conversation(
        userId: '7',
        correspondantName: 'Alice',
        messages: [],
      );

      final restored = Conversation.fromDrift(conversation.toDrift(), 'Alice');
      expect(restored, equals(conversation));
    });
  });
}
