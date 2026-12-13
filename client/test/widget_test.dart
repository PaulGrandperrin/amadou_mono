import 'dart:async';

import 'package:amadou/models/conversation.dart';
import 'package:amadou/models/message.dart';
import 'package:amadou/pages/login.dart';
import 'package:amadou/pages/signup.dart';
import 'package:amadou/providers/authed_client.dart';
import 'package:amadou/providers/conversations.dart';
import 'package:amadou/rust_ffi/ffi.dart';
import 'package:amadou/widgets/app.dart';
import 'package:amadou/widgets/conversation_list.dart';
import 'package:amadou/widgets/declarative_sliver_animated_list.dart';
import 'package:material_ui/material_ui.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:hooks_riverpod/hooks_riverpod.dart';

class _StubAuthedClient extends AuthedClient {
  _StubAuthedClient(this._build);

  final Future<FfiAuthedClient?> Function() _build;

  @override
  Future<FfiAuthedClient?> build() => _build();

  void emitSameState() {
    state = AsyncData(state.value);
  }

  @override
  bool updateShouldNotify(
    AsyncValue<FfiAuthedClient?> previous,
    AsyncValue<FfiAuthedClient?> next,
  ) => true;
}

class _StubConversations extends Conversations {
  _StubConversations(this._conversations);

  final List<Conversation> _conversations;

  @override
  Stream<List<Conversation>> build() => Stream.value(_conversations);
}

void main() {
  testWidgets('App shows loading spinner while auth state is pending', (
    WidgetTester tester,
  ) async {
    final pendingAuth = Completer<FfiAuthedClient?>();

    await tester.pumpWidget(
      ProviderScope(
        overrides: [
          authedClientProvider.overrideWith(
            () => _StubAuthedClient(() => pendingAuth.future),
          ),
        ],
        child: const App(),
      ),
    );

    expect(find.byType(CircularProgressIndicator), findsOneWidget);
    expect(find.byType(Login), findsNothing);
  });

  testWidgets(
    'App routes logged-out users to Login and allows navigating to SignUp',
    (WidgetTester tester) async {
      await tester.pumpWidget(
        ProviderScope(
          overrides: [
            authedClientProvider.overrideWith(
              () => _StubAuthedClient(() async => null),
            ),
          ],
          child: const App(),
        ),
      );
      await tester.pumpAndSettle();

      expect(find.byType(Login), findsOneWidget);
      expect(find.text('Email'), findsOneWidget);
      expect(find.text('Password'), findsOneWidget);

      await tester.tap(find.text('Sign Up'));
      await tester.pumpAndSettle();

      expect(find.byType(SignUp), findsOneWidget);
      expect(find.byType(Login), findsNothing);
    },
  );

  testWidgets(
    'App preserves navigation state across rebuilds and disposes router cleanly on auth transitions',
    (WidgetTester tester) async {
      var authCompleter = Completer<FfiAuthedClient?>()..complete(null);
      late ProviderContainer container;

      await tester.pumpWidget(
        ProviderScope(
          overrides: [
            authedClientProvider.overrideWith(
              () => _StubAuthedClient(() => authCompleter.future),
            ),
          ],
          child: Consumer(
            builder: (context, ref, _) {
              container = ProviderScope.containerOf(context);
              return const App();
            },
          ),
        ),
      );
      await tester.pumpAndSettle();

      await tester.tap(find.text('Sign Up'));
      await tester.pumpAndSettle();
      expect(find.byType(SignUp), findsOneWidget);

      // Triggering App.build() while still logged-out must keep the existing GoRouter on /signup.
      (container.read(authedClientProvider.notifier) as _StubAuthedClient)
          .emitSameState();
      await tester.pumpAndSettle();
      expect(find.byType(SignUp), findsOneWidget);

      // Transitioning logged-out -> loading -> logged-out must dispose the old
      // router without use-after-dispose errors and start fresh on /login.
      authCompleter = Completer<FfiAuthedClient?>();
      container.invalidate(authedClientProvider, asReload: true);
      await tester.pump();
      expect(find.byType(CircularProgressIndicator), findsOneWidget);

      authCompleter.complete(null);
      await tester.pumpAndSettle();
      expect(find.byType(Login), findsOneWidget);
      expect(find.byType(SignUp), findsNothing);
    },
  );

  testWidgets('ConversationListWidget filters conversations by name', (
    WidgetTester tester,
  ) async {
    const conversations = [
      Conversation(
        userId: '1',
        correspondantName: 'Alice',
        messages: [Message(text: 'Hello', isFromMe: false)],
      ),
      Conversation(
        userId: '2',
        correspondantName: 'Bob',
        messages: [Message(text: 'Hey', isFromMe: true)],
      ),
    ];

    await tester.pumpWidget(
      ProviderScope(
        overrides: [
          conversationsProvider.overrideWith(
            () => _StubConversations(conversations),
          ),
        ],
        child: const MaterialApp(
          home: Scaffold(body: ConversationListWidget()),
        ),
      ),
    );
    await tester.pumpAndSettle();

    expect(find.text('Alice'), findsOneWidget);
    expect(find.text('Bob'), findsOneWidget);

    // Filter to Bob (uppercase) so Bob shifts from index 1 -> 0 in filteredConvs,
    // exercising findChildIndexCallback against filteredConvs rather than convs.
    final bobElementBefore = tester.element(
      find.byKey(const ValueKey('2')).first,
    );
    await tester.enterText(find.byType(TextField), 'BOB');
    await tester.pumpAndSettle();

    expect(find.text('Alice'), findsNothing);
    expect(find.text('Bob'), findsOneWidget);
    expect(
      tester.element(find.byKey(const ValueKey('2')).first),
      same(bobElementBefore),
    );

    // Non-matching query empties the list cleanly, and clearing restores all items.
    await tester.enterText(find.byType(TextField), 'zzz');
    await tester.pumpAndSettle();

    expect(find.text('Alice'), findsNothing);
    expect(find.text('Bob'), findsNothing);

    await tester.enterText(find.byType(TextField), '');
    await tester.pumpAndSettle();

    expect(find.text('Alice'), findsOneWidget);
    expect(find.text('Bob'), findsOneWidget);
  });

  testWidgets(
    'DeclarativeSliverAnimatedList handles unmodifiable/mutable lists, duplicates, itemKey updates, and custom durations',
    (WidgetTester tester) async {
      Widget buildList(
        List<String> items, {
        Object Function(String)? itemKey,
      }) => MaterialApp(
        home: Scaffold(
          body: CustomScrollView(
            slivers: [
              DeclarativeSliverAnimatedList<String>(
                items: items,
                itemKey: itemKey,
                insertDuration: const Duration(milliseconds: 200),
                removeDuration: const Duration(milliseconds: 40),
                itemBuilder: (item, context, animation, inserting) =>
                    FadeTransition(opacity: animation, child: Text(item)),
              ),
            ],
          ),
        ),
      );

      // Starts from unmodifiable const [] and updates cleanly.
      await tester.pumpWidget(buildList(const []));
      await tester.pumpAndSettle();
      expect(find.text('Alpha'), findsNothing);

      // Mutable caller-owned list must not be mutated across updates.
      final mutable = ['Alpha', 'Beta'];
      await tester.pumpWidget(buildList(mutable));
      // Insert takes 200ms (must not finish at 10ms, must finish well before 800ms).
      await tester.pump(const Duration(milliseconds: 10));
      final insertingFade = tester.widget<FadeTransition>(
        find
            .ancestor(
              of: find.text('Alpha'),
              matching: find.byType(FadeTransition),
            )
            .first,
      );
      expect(insertingFade.opacity.value, lessThan(1.0));
      await tester.pump(const Duration(milliseconds: 250));
      expect(insertingFade.opacity.value, 1.0);

      // Caller-side in-place mutation of the same list + custom 40ms removeDuration.
      mutable.remove('Alpha');
      await tester.pumpWidget(buildList(mutable));
      await tester.pump(const Duration(milliseconds: 60));
      expect(find.text('Alpha'), findsNothing);
      expect(find.text('Beta'), findsOneWidget);
      expect(mutable, ['Beta']);

      // Duplicates must not crash or desync SliverAnimatedListState.
      await tester.pumpWidget(buildList(const ['A', 'A']));
      await tester.pumpAndSettle();
      expect(mutable, ['Beta']);
      expect(find.text('A'), findsNWidgets(2));

      await tester.pumpWidget(buildList(const ['A']));
      await tester.pumpAndSettle();
      expect(find.text('A'), findsOneWidget);

      await tester.pumpWidget(buildList(const ['A', 'A', 'B']));
      await tester.pumpAndSettle();
      expect(find.text('A'), findsNWidgets(2));
      expect(find.text('B'), findsOneWidget);

      // Content updates with identical itemKey update in place without duplicate tiles.
      await tester.pumpWidget(
        buildList(const ['1:old'], itemKey: (s) => s.split(':').first),
      );
      await tester.pumpAndSettle();
      await tester.pumpWidget(
        buildList(const ['1:new'], itemKey: (s) => s.split(':').first),
      );
      await tester.pump(const Duration(milliseconds: 10));
      expect(find.text('1:new'), findsOneWidget);
      expect(find.text('1:old'), findsNothing);
    },
  );
}
