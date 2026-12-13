import 'dart:async';

import 'package:amadou/pages/login.dart';
import 'package:amadou/pages/signup.dart';
import 'package:amadou/providers/authed_client.dart';
import 'package:amadou/rust_ffi/ffi.dart';
import 'package:amadou/widgets/app.dart';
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
}
