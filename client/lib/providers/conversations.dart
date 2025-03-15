import 'package:amadou/providers/user.dart';
import 'package:logging/logging.dart';
import 'package:riverpod_annotation/riverpod_annotation.dart';
import 'package:tuple/tuple.dart';
import 'package:rxdart/rxdart.dart';

import 'package:amadou/models/conversation.dart' as models;
import 'package:amadou/services/drift.dart' as drift;
import 'db.dart';

part 'conversations.g.dart';

final log = Logger('ConversationsProvider');

@Riverpod(keepAlive: false)
class Conversations extends _$Conversations {

  @override
  Stream<List<models.Conversation>> build() {
    final db = ref.watch(dbProvider);

    // Maps the stream of list of conversations from the db to a stream of list of Conversation objects.
    // The conversation model needs the correspondantName but the conversation table only has the userId.
    // So we need to get the user name from the user table.
    // In order to be fully reactive, we use CombineLatestStream to combine each database conversation with
    // the latest value of the stream of user associated with that userId.
    
    // Of course this could have been done with a join in SQL but we want to be able to replace SQL with 
    // a KV store in the future.
    return db.watchConversations().switchMap((l) => CombineLatestStream.list(
      l.map((c) => ref.read(rawUserProvider(c.userId)).map((u) => models.Conversation.fromDrift(c, u.name)))
    ));
  }

  Future<void> add(models.Conversation conversation) async {
    final db = ref.read(dbProvider);
    await db.addConversation(conversation.toDrift());
  }
}
