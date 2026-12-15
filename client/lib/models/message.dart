import 'package:freezed_annotation/freezed_annotation.dart';

part 'message.freezed.dart';
part 'message.g.dart';

@Freezed(when: FreezedWhenOptions.none, map: FreezedMapOptions.none)
@JsonSerializable()
class Message with _$Message {
  const Message({required this.text, required this.isFromMe});

  final String text;
  final bool isFromMe;

  factory Message.fromJson(Map<String, Object?> json) =>
      _$MessageFromJson(json);

  Map<String, Object?> toJson() => _$MessageToJson(this);
}
