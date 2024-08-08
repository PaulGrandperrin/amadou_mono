import 'message.dart';

class Conversation {
  final String userId;
  final List<Message> messages;

  Conversation({
    required this.userId,
    required this.messages,
  });
}