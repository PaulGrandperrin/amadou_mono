import 'package:freezed_annotation/freezed_annotation.dart';

part 'message.freezed.dart';
part 'message.g.dart';

@freezed
@JsonSerializable()
class Message with _$Message {
  const Message({
    required this.text,
    required this.isFromMe,
  });

  @override
  final String text;
  @override
  final bool isFromMe;

  factory Message.fromJson(Map<String, Object?> json) => _$MessageFromJson(json);
}
