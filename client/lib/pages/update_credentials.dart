import 'package:amadou/providers/authed_client.dart';
import 'package:amadou/providers/email.dart';
import 'package:material_ui/material_ui.dart';
import 'package:flutter_hooks/flutter_hooks.dart';
import 'package:go_router/go_router.dart';
import 'package:hooks_riverpod/hooks_riverpod.dart';
import 'package:logging/logging.dart';

final log = Logger('UpdateCredentials');

class UpdateCredentialsPage extends HookConsumerWidget {
  const UpdateCredentialsPage({super.key});

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final formKey = useMemoized(() => GlobalKey<FormState>());
    final newEmail = useState<String?>(null);
    final password = useState<String?>(null);

    final oldEmail = ref.watch(emailProvider);

    return Scaffold(
      body: oldEmail.when(
        error: (error, stack) => Center(child: Text("Error: $error")),
        loading: () => const Center(child: CircularProgressIndicator()),
        data: (oldEmail) => Form(
          key: formKey,
          child: AutofillGroup(
            child: Column(
              mainAxisAlignment: MainAxisAlignment.center,
              children: [
                TextFormField(
                  decoration: const InputDecoration(labelText: "Email"),
                  initialValue: oldEmail,
                  keyboardType: TextInputType.emailAddress,
                  autofillHints: const [
                    AutofillHints.email,
                    AutofillHints.username,
                  ],
                  onSaved: (value) {
                    newEmail.value = value;
                  },
                  validator: (value) {
                    if (value == null || value.isEmpty) {
                      return 'Please enter your email';
                    }
                    return null;
                  },
                ),
                TextFormField(
                  decoration: const InputDecoration(labelText: "Password"),
                  obscureText: true,
                  keyboardType: TextInputType.visiblePassword,
                  autofillHints: const [AutofillHints.password],
                  onSaved: (value) {
                    password.value = value;
                  },
                  validator: (value) {
                    if (value == null || value.isEmpty) {
                      return 'Please enter your password';
                    }
                    return null;
                  },
                ),
                ElevatedButton(
                  onPressed: () async {
                    if (formKey.currentState!.validate()) {
                      formKey.currentState!.save();

                      try {
                        final c = ref.read(authedClientProvider.notifier);
                        await c.updateCredentials(
                          newEmail.value!,
                          password.value!,
                        );
                        log.info("Credentials updated successfully");
                      } on Exception catch (e) {
                        log.severe("Credentials update failed: $e");
                      }
                    }
                    if (!context.mounted) return;
                    GoRouter.of(context).go("/settings");
                  },
                  child: const Text("Update Credentials"),
                ),
                ElevatedButton(
                  onPressed: () {
                    GoRouter.of(context).go("/settings");
                  },
                  child: const Text("Go Back"),
                ),
              ],
            ),
          ),
        ),
      ),
    );
  }
}
