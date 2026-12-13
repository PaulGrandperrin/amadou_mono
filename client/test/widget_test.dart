import 'dart:async';

import 'package:amadou/pages/login.dart';
import 'package:amadou/pages/signup.dart';
import 'package:amadou/providers/authed_client.dart';
import 'package:amadou/rust_ffi/ffi.dart';
import 'package:amadou/widgets/app.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:hooks_riverpod/hooks_riverpod.dart';

class _StubAuthedClient extends AuthedClient {
  _StubAuthedClient(this._build);

  final Future<FfiAuthedClient?> Function() _build;

  @override
  Future<FfiAuthedClient?> build() => _build();
}

void main() {
  testWidgets('App shows loading spinner while auth state is pending', (WidgetTester tester) async {
    final pendingAuth = Completer<FfiAuthedClient?>();

    await tester.pumpWidget(
      ProviderScope(
        overrides: [
          authedClientProvider.overrideWith(() => _StubAuthedClient(() => pendingAuth.future)),
        ],
        child: const App(),
      ),
    );

    expect(find.byType(CircularProgressIndicator), findsOneWidget);
    expect(find.byType(Login), findsNothing);
  });

  testWidgets('App routes logged-out users to Login and allows navigating to SignUp', (WidgetTester tester) async {
    await tester.pumpWidget(
      ProviderScope(
        overrides: [
          authedClientProvider.overrideWith(() => _StubAuthedClient(() async => null)),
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
  });
}
