import 'package:material_ui/material_ui.dart';
import 'package:flutter_animate/flutter_animate.dart';
import 'package:flutter_hooks/flutter_hooks.dart';

import 'frosted_glass.dart';

double textWidth(BuildContext context, String text) {
  final t = TextPainter(
    text: TextSpan(text: text, style: DefaultTextStyle.of(context).style),
    textDirection: Directionality.of(context),
    maxLines: 1,
    textScaler: MediaQuery.textScalerOf(context),
  )..layout();
  return t.size.width;
}

class AnimatedFilter extends HookWidget {
  final String text;
  final ScrollController scrollController;
  final void Function(String) onChanged;
  final void Function()? onActivated;
  final void Function()? onDesactivated;
  static const double radius = 25;
  static const double borderWidth = 10;
  static const double opacity = 0.1;
  static const double height = 50;
  static const double activatedFractionWidth = 0.8;
  static const double textPadding = 20;

  const AnimatedFilter({
    super.key,
    required this.text,
    required this.scrollController,
    required this.onChanged,
    this.onActivated,
    this.onDesactivated,
  });

  @override
  Widget build(BuildContext context) {
    final controller = useAnimationController(
      duration: const Duration(milliseconds: 500),
    );
    final animation = controller.drive(
      CurveTween(curve: Curves.easeInOutCubicEmphasized),
    ); // It would be better to use different curves for opening and closing, just like if the tapping gave an impultion to the animation
    final focusNode = useFocusNode();
    final textController = useTextEditingController();
    final active = useState(false);

    final filterWordWidth = useMemoized(() {
      return textWidth(context, text);
    }, [text]);

    useEffect(() {
      if (active.value) {
        controller
            .forward(); // TODO: it's ugly that the direction changes instantly
        scrollController.animateTo(
          0,
          duration: const Duration(milliseconds: 500),
          curve: Curves.ease,
        );
        onActivated?.call();
      } else {
        controller.reverse();
        onDesactivated?.call();
      }
      return null;
    }, [active.value]);

    useEffect(() {
      void onTextChanged() {
        onChanged(textController.text);
        scrollController.animateTo(
          0,
          duration: const Duration(milliseconds: 500),
          curve: Curves.ease,
        );

        if (textController.text.isEmpty && !focusNode.hasFocus) {
          active.value = false; // deactivate when unfocused and empty
        }
      }

      textController.addListener(onTextChanged);
      return () => textController.removeListener(onTextChanged);
    }, [textController]);

    useEffect(() {
      void onFocusChanged() {
        if (focusNode.hasFocus) {
          active.value = true; // always activate when focused
        } else {
          if (textController.text.isEmpty) {
            active.value = false; // deactivate when unfocused and empty
          }
        }
      }

      focusNode.addListener(onFocusChanged);
      return () => focusNode.removeListener(onFocusChanged);
    }, [focusNode]);

    final primaryColor = Theme.of(context).colorScheme.primary;

    return AnimatedBuilder(
      animation: controller,
      builder: (context, child) => LayoutBuilder(
        builder: (context, constraints) {
          final unactivatedWidth = filterWordWidth + textPadding * 2;
          final activatedWidth = constraints.maxWidth * activatedFractionWidth;
          return GestureDetector(
            onTap: () => focusNode.requestFocus(),
            child: SizedBox(
              width:
                  unactivatedWidth +
                  (activatedWidth - unactivatedWidth) * animation.value,
              height: height,
              child: Stack(
                alignment: Alignment.center,
                children: [
                  FrostedGlassRounded(
                    borderRadius: BorderRadius.circular(radius),
                    decoration: const BoxDecoration(color: Colors.transparent),
                  ),
                  Container(
                    decoration: BoxDecoration(
                      color: Colors.transparent,
                      borderRadius: BorderRadius.circular(radius),
                      border: Border.all(
                        color: primaryColor.withValues(alpha: opacity),
                        width: borderWidth,
                      ),
                    ),
                    child: Container(
                      decoration: BoxDecoration(
                        color: ColorTween(
                          begin: primaryColor.withValues(alpha: opacity),
                          end: Colors.white.withValues(alpha: opacity),
                        ).evaluate(animation),
                        borderRadius: BorderRadius.circular(
                          radius - borderWidth,
                        ),
                      ),
                    ),
                  ),
                  Container(
                    padding: const EdgeInsets.only(
                      left: textPadding,
                      right: textPadding,
                    ),
                    child: Row(
                      children: [
                        Expanded(
                          child: TextField(
                            focusNode: focusNode,
                            controller: textController,
                            decoration: InputDecoration(
                              hintText: text,
                              border: InputBorder.none,
                              hintFadeDuration: const Duration(
                                milliseconds: 300,
                              ),
                              hintStyle: DefaultTextStyle.of(context).style
                                  .copyWith(
                                    color: ColorTween(
                                      begin: Colors.black,
                                      end: Colors.grey,
                                    ).evaluate(animation),
                                  ),
                            ),
                            autocorrect: false,
                            autofillHints: const [
                              AutofillHints.nickname,
                              AutofillHints.givenName,
                              AutofillHints.name,
                              AutofillHints.username,
                            ],
                            keyboardType: TextInputType.name,
                            onTapOutside: (_) => focusNode.unfocus(),
                          ),
                        ),
                        SizedBox(
                          width: 40 * animation.value,
                          child:
                              IconButton(
                                    icon: const Icon(Icons.clear),
                                    color: Colors.grey[600],
                                    onPressed: () {
                                      textController.clear();
                                    },
                                  )
                                  .animate(
                                    target: textController.text.isEmpty ? 0 : 1,
                                  )
                                  .rotate(
                                    duration: const Duration(milliseconds: 400),
                                    begin: 0.50,
                                    curve: Curves.easeInOut,
                                  )
                                  .scale()
                                  .fade(),
                        ),
                      ],
                    ),
                  ),
                ],
              ),
            ),
          );
        },
      ),
    );
  }
}
