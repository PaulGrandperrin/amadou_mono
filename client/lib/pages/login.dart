import 'package:amadou/providers/kv.dart';
import 'package:amadou/providers/rust_client.dart';
import 'package:flutter/material.dart';
import 'package:flutter_hooks/flutter_hooks.dart';
import 'package:go_router/go_router.dart';
import 'package:hooks_riverpod/hooks_riverpod.dart';
import 'package:logging/logging.dart';

final log = Logger('Login');

class Login extends HookConsumerWidget {
  const Login({super.key});

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final formKey = useMemoized(() => GlobalKey<FormState>());
    final email = useState<String?>(null);
    final password = useState<String?>(null);

    return Scaffold(
      body: Form(
        key: formKey,
        child: Column(
          mainAxisAlignment: MainAxisAlignment.center,
          children: [
            TextFormField(
              decoration: const InputDecoration(labelText: "Email"),
              keyboardType: TextInputType.emailAddress,
              autofillHints: const [AutofillHints.email],
              onSaved: (value) {
                email.value = value;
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
                  ScaffoldMessenger.of(context).showSnackBar(
                    SnackBar(content: Text('email: ${email.value}, password: ${password.value}')),
                  );

                  ref.read(apiClientProvider.notifier).login(
                    email.value!,
                    password.value!,
                  ).then((result) {
                    // if (result.isError) {
                    //   ScaffoldMessenger.of(context).showSnackBar(
                    //     SnackBar(content: Text('Login failed: ${result.error}')),
                    //   );
                    //   return;
                    // }
                    // final token = result.value;
                    log.info("Login successful");
                    ref.read(kVProvider("isLoggedIn").notifier).set(true);
                  }).catchError((error) {
                    log.severe("Login error: $error");
                    // ScaffoldMessenger.of(context).showSnackBar(
                    //   SnackBar(content: Text('Login error: $error')),
                    // );
                  });
                }
              },
              child: const Text("Login"),
            ),
            ElevatedButton(
              onPressed: () async {
                GoRouter.of(context).go("/signup");
              },
              child: const Text("Sign Up"),
            ),
          ],
        ),
      ),
    );
  }
} 