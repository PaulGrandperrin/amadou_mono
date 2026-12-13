import 'package:flutter/widgets.dart';

import 'my_page_route.dart';

class MyPage<T> extends Page<T> {
  final Widget child;

  const MyPage({required this.child});

  @override
  Route<T> createRoute(BuildContext context) {
    return MyPageRoute<T>(page: this);
  }
}
