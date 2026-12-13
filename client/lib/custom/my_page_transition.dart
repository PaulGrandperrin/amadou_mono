import 'package:material_ui/material_ui.dart';

class MyPageTransition extends PageTransitionsBuilder {
  @override
  Widget buildTransitions<T>(
    PageRoute<T> route,
    BuildContext context,
    Animation<double> animation,
    Animation<double> secondaryAnimation,
    Widget child,
  ) {
    return SlideTransition(
      position: Tween(begin: Offset.zero, end: const Offset(0, 0.2))
          .chain(CurveTween(curve: Curves.fastEaseInToSlowEaseOut))
          .animate(secondaryAnimation),
      child: FadeTransition(
        opacity: Tween(
          begin: 1.0,
          end: 0.0,
        ).chain(CurveTween(curve: Curves.easeIn)).animate(secondaryAnimation),
        child: SlideTransition(
          position: Tween(
            begin: const Offset(0, 0.2),
            end: Offset.zero,
          ).chain(CurveTween(curve: Curves.fastOutSlowIn)).animate(animation),
          child: FadeTransition(
            opacity: Tween(
              begin: 0.0,
              end: 1.0,
            ).chain(CurveTween(curve: Curves.easeOut)).animate(animation),
            child: child,
          ),
        ),
      ),
    );
  }
}
