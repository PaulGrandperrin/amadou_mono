import 'package:amadou/providers/user.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:logging/logging.dart';
import 'package:riverpod_annotation/riverpod_annotation.dart';

import 'package:amadou/models/conversation.dart' as models;
import 'db.dart';

part 'conversations.g.dart';

final log = Logger('ConversationsProvider');

@Riverpod(keepAlive: false)
class Conversations extends _$Conversations {

  @override
  Stream<List<models.Conversation>> build() async* {
    final db = ref.watch(dbProvider);

    await for (final convs in db.watchConversations()) {
      var modelConvs = <models.Conversation>[];
      for (final conv in convs) {
        final user = await ref.watch(userProvider(conv.userId).future);
        modelConvs.add(models.Conversation.fromDrift(conv, user.name));
      }
      yield modelConvs;
    }
  }

  Future<void> add(models.Conversation conversation) async {
    final db = ref.read(dbProvider);
    await db.addConversation(conversation.toDrift());
  }
}

@riverpod
Stream<List<models.Conversation>> filteredConversations(Ref ref, String filter) async* {
  final convs = await ref.watch(conversationsProvider.future);
  final filterNormalized = filter.toLowerCase();
  yield convs.where((conv) => conv.correspondantName.toLowerCase().contains(filterNormalized)).toList();
}