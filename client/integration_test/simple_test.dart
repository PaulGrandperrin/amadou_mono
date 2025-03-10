import 'package:amadou/widgets/app.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:amadou/rust_ffi/frb_generated.dart';
import 'package:integration_test/integration_test.dart';

void main() {
  IntegrationTestWidgetsFlutterBinding.ensureInitialized();
  setUpAll(() async => await RustLib.init());
  testWidgets('Can call rust function', (WidgetTester tester) async {
    await tester.pumpWidget(const App());
    expect(find.textContaining('Result: `Hello, Tom!`'), findsOneWidget);
  });
}
