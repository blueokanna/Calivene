import 'dart:collection';

import 'package:calivene/src/exceptions.dart';
import 'package:meta/meta.dart';

/// {@macro calivene.internal}
abstract class TypedList<T, TInner> extends ListMixin<T> {
  /// {@macro calivene.only_for_generated_code}
  List<TInner> get inner;

  /// {@macro calivene.internal}
  @protected
  T inner2outer(TInner value);

  /// {@macro calivene.internal}
  @protected
  TInner outer2inner(Object? value);

  @override
  T operator [](int index) => inner2outer(inner[index]);

  @override
  void operator []=(int index, Object? value) =>
      inner[index] = outer2inner(value);

  @override
  int get length => inner.length;

  @override
  set length(int newLength) => throw const UnmodifiableTypedListException();
}
