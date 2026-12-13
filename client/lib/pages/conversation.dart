import 'dart:math';

import 'package:amadou/widgets/frosted_glass.dart';
import 'package:amadou/widgets/media_query_padding.dart';
import 'package:material_ui/material_ui.dart';
import 'package:flutter_hooks/flutter_hooks.dart';
import 'package:hooks_riverpod/hooks_riverpod.dart';

import '../providers/conversation.dart';

class ConversationPage extends HookConsumerWidget {
  final String userId;
  static const double padding = 8;

  const ConversationPage({required this.userId, super.key});

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final conversation = ref.watch(conversationProvider(userId));

    final textFieldKey = useMemoized(() => GlobalKey());
    final textFieldHeight = useState(48.0);

    return Scaffold(
      resizeToAvoidBottomInset: false,
      body: Stack(
        children: [
          TweenAnimationBuilder(
            tween: Tween<double>(begin: 0, end: textFieldHeight.value),
            duration: const Duration(milliseconds: 300),
            curve: Curves.easeInOutCubic,
            builder: (context, value, child) => MediaQueryPadding(
              top: padding + MediaQuery.paddingOf(context).top,
              bottom:
                  value +
                  padding * 2 +
                  max(
                    MediaQuery.viewInsetsOf(context).bottom,
                    MediaQuery.paddingOf(context).bottom,
                  ),
              child: child!,
            ),
            child: conversation.when(
              loading: () => const Text('Loading...'),
              error: (error, _) => Text('Error: $error'),
              data: (data) {
                final msgs = data.messages;

                return ListView.builder(
                  physics: const RangeMaintainingScrollPhysics().applyTo(
                    const BouncingScrollPhysics(),
                  ),
                  reverse: true, // Start from the bottom so that the latest messages are visible, when opening, and when the keyboard is shown slides up
                  itemCount: msgs.length,
                  itemBuilder: (context, index) {
                    final msg = msgs[msgs.length - index - 1]; // Reverse the order because we start from the bottom
                    return Container(
                      padding: const EdgeInsets.only(left: 5, right: 5),
                      alignment: msg.isFromMe
                          ? Alignment.topRight
                          : Alignment.topLeft,
                      child: Container(
                        decoration: BoxDecoration(
                          borderRadius: BorderRadius.circular(20),
                          color: msg.isFromMe
                              ? Colors.blue[200]
                              : Colors.grey.shade200,
                        ),
                        padding: const EdgeInsets.all(12),
                        child: Text(
                          msg.text,
                          style: const TextStyle(fontSize: 15),
                        ),
                      ),
                    );
                  },
                );
              },
            ),
          ),
          Padding(
            padding: EdgeInsets.only(
              bottom: max(
                MediaQuery.viewInsetsOf(context).bottom,
                MediaQuery.paddingOf(context).bottom,
              ),
            ),
            child: Align(
              alignment: Alignment.bottomCenter,
              child: FrostedGlassRounded(
                borderRadius: BorderRadius.circular(30 - padding),
                margin: const EdgeInsets.only(
                  left: padding,
                  right: padding,
                  bottom: padding,
                ),
                child: Row(
                  children: [
                    IconButton(
                      onPressed: () {},
                      color: Colors.lightBlue,
                      icon: const Icon(Icons.add),
                    ),
                    Expanded(
                      child: TweenAnimationBuilder(
                        duration: const Duration(milliseconds: 300),
                        curve: Curves.easeInOutCubic,
                        tween: Tween<double>(
                          begin: 0,
                          end: textFieldHeight.value,
                        ),
                        builder: (context, value, child) =>
                            SizedBox(height: value, child: child),
                        child: UnconstrainedBox(
                          constrainedAxis: Axis.horizontal,
                          clipBehavior: Clip.hardEdge,
                          child: TextField(
                            key: textFieldKey,
                            onTapOutside: (_) =>
                                FocusScope.of(context).unfocus(),
                            keyboardType: TextInputType.multiline,
                            minLines: 1,
                            maxLines: 6,
                            onChanged: (_) {
                              // Update the height of the text field
                              WidgetsBinding.instance.addPostFrameCallback((_) {
                                if (!context.mounted) return;
                                textFieldHeight.value =
                                    (textFieldKey.currentContext
                                                ?.findRenderObject()
                                            as RenderBox?)
                                        ?.size
                                        .height ??
                                    textFieldHeight.value;
                              });
                            },
                            decoration: const InputDecoration(
                              hintText: 'Write message...',
                              hintStyle: TextStyle(color: Colors.black54),
                              border: InputBorder.none,
                            ),
                          ),
                        ),
                      ),
                    ),
                    IconButton(
                      onPressed: () => showDialog<void>(
                        context: context,
                        builder: (context) => AlertDialog(
                          title: const Text('Message sent'),
                          actions: [
                            TextButton(
                              onPressed: () => Navigator.of(context).pop(),
                              child: const Text('OK'),
                            ),
                          ],
                        ),
                      ),
                      color: Colors.lightBlue,
                      icon: const Icon(Icons.send),
                    ),
                  ],
                ),
              ),
            ),
          ),
        ],
      ),
    );
  }
}
