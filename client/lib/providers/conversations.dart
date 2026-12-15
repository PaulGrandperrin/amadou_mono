import 'package:amadou/providers/user.dart';
import 'package:hooks_riverpod/misc.dart' show ProviderDisposedException;
import 'package:logging/logging.dart';
import 'package:riverpod_annotation/riverpod_annotation.dart';

import 'package:amadou/models/conversation.dart' as models;

import 'db.dart';

part 'conversations.g.dart';

final log = Logger('ConversationsProvider');

@riverpod
class Conversations extends _$Conversations {
  @override
  Stream<List<models.Conversation>> build() async* {
    final db = ref.watch(dbProvider);

    await for (final convs in db.watchConversations()) {
      final modelConvs = <models.Conversation>[];
      for (final conv in convs) {
        if (!ref.mounted) return;
        try {
          final user = await ref.watch(userProvider(conv.userId).future);
          modelConvs.add(models.Conversation.fromDrift(conv, user.name));
        } on ProviderDisposedException {
          if (!ref.mounted) return;
          rethrow;
        }
      }
      if (!ref.mounted) return;
      yield modelConvs;
    }
  }

  Future<void> add(models.Conversation conversation) async {
    final db = ref.read(dbProvider);
    await db.addConversation(conversation.toDrift());
  }
}
