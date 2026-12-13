import 'package:flutter/widgets.dart';

import 'my_page.dart';
import 'my_page_transition.dart';

class MyPageRoute<T> extends PageRoute<T> {
  MyPageRoute({required MyPage<T> page}) : super(settings: page) {
    assert(opaque);
  }

  MyPage<T> get _page => settings as MyPage<T>;

  @override
  bool get maintainState => true;

  @override
  String get debugLabel => '${super.debugLabel}(${_page.name})';

  @override
  Color? get barrierColor => null;

  @override
  String? get barrierLabel => null;

  // @override
  // bool canTransitionTo(TransitionRoute<dynamic> nextRoute) {
  //   // Don't perform outgoing animation if the next route is a fullscreen dialog.
  //   return (nextRoute is MaterialRouteTransitionMixin && !nextRoute.fullscreenDialog)
  //     || (nextRoute is CupertinoRouteTransitionMixin && !nextRoute.fullscreenDialog);
  // }

  @override
  Widget buildPage(
    BuildContext context,
    Animation<double> animation,
    Animation<double> secondaryAnimation,
  ) {
    return Semantics(
      scopesRoute: true,
      explicitChildNodes: true,
      child: _page.child,
    );
  }

  @override
  Duration get transitionDuration => const Duration(milliseconds: 1000);

  @override
  Widget buildTransitions(
    BuildContext context,
    Animation<double> animation,
    Animation<double> secondaryAnimation,
    Widget child,
  ) {
    // final PageTransitionsTheme theme = Theme.of(context).pageTransitionsTheme;
    // return theme.buildTransitions<T>(this, context, animation, secondaryAnimation, child);
    return MyPageTransition().buildTransitions(
      this,
      context,
      animation,
      secondaryAnimation,
      child,
    );
  }
}
