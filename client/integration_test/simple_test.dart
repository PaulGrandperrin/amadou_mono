import 'package:amadou/pages/login.dart';
import 'package:amadou/providers/authed_client.dart';
import 'package:amadou/rust_ffi/ffi.dart';
import 'package:amadou/rust_ffi/frb_generated.dart';
import 'package:amadou/widgets/app.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:hooks_riverpod/hooks_riverpod.dart';
import 'package:integration_test/integration_test.dart';

class _LoggedOutAuthedClient extends AuthedClient {
  @override
  Future<FfiAuthedClient?> build() async => null;
}

void main() {
  IntegrationTestWidgetsFlutterBinding.ensureInitialized();
  setUpAll(() async => await RustLib.init());

  testWidgets('Can construct Rust FfiClient and boot logged-out App', (
    WidgetTester tester,
  ) async {
    final client = await FfiClient.newInstance(
      host: 'localhost',
      port: 8080,
      ssl: false,
    );
    expect(client.isDisposed, isFalse);
    client.dispose();
    expect(client.isDisposed, isTrue);

    await tester.pumpWidget(
      ProviderScope(
        overrides: [
          authedClientProvider.overrideWith(_LoggedOutAuthedClient.new),
        ],
        child: const App(),
      ),
    );
    await tester.pumpAndSettle();

    expect(find.byType(Login), findsOneWidget);
  });
}
