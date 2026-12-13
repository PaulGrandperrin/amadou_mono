import 'package:flutter/widgets.dart';

class AnimatedNavigatorContainer extends StatelessWidget {
  final List<Widget> children;
  final int currentIndex;
  final Duration duration;

  const AnimatedNavigatorContainer({
    required this.children,
    required this.currentIndex,
    required this.duration,
    super.key,
  });

  @override
  Widget build(BuildContext context) {
    return Stack(
      children:
          children
                  .asMap()
                  .map((index, navigator) {
                    final w = AnimatedScale(
                      scale: index == currentIndex ? 1.0 : 0.9,
                      duration: duration,
                      child: AnimatedOpacity(
                        opacity: index == currentIndex ? 1.0 : 0.0,
                        duration: duration,
                        child: IgnorePointer(
                          ignoring: index != currentIndex,
                          child: navigator,
                        ),
                      ),
                    );
                    return MapEntry(index, w);
                  })
                  .values
                  .toList()
              as List<Widget>,
    );
  }
}
