import 'package:flutter/widgets.dart';

class CrossFadeTransition extends AnimatedWidget {
  const CrossFadeTransition({
    super.key,
    required Animation<double> animation,
    required this.child1,
    required this.child2
  }) : super(listenable: animation);

  final Widget child1;
  final Widget child2;

  @override
  Widget build(BuildContext context) {
    final animation = listenable as Animation<double>;
    return Stack(
      children: <Widget>[
        TickerMode(
          enabled: animation.value != 1, // disabled when fully invisible
          child: IgnorePointer(
            ignoring: animation.value != 0, // ignoring when not fully visible
            child: ExcludeSemantics(
              excluding: animation.value != 0, // excluding when not fully visible
              child: ExcludeFocus(
                excluding: animation.value != 0, // excluding when not fully visible
                child: Opacity(
                  opacity: 1 - animation.value,
                  child: child1,
                ),
              ),
            ),
          ),
        ),
        TickerMode(
          enabled: animation.value != 0, // disabled when fully invisible
          child: IgnorePointer(
            ignoring: animation.value != 1, // ignoring when not fully visible
            child: ExcludeSemantics(
              excluding: animation.value != 1, // excluding when not fully visible
              child: ExcludeFocus(
                excluding: animation.value != 1, // excluding when not fully visible
                child: Opacity(
                  opacity: animation.value,
                  child: child2,
                ),
              ),
            ),
          ),
        ),
      ],
    );
  }

}