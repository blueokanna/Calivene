/// {@macro calivene.only_for_generated_code}
mixin SimpleDisposable {
  /// {@macro calivene.only_for_generated_code}
  void dispose() {
    _isDisposed = true;
  }

  /// {@macro calivene.only_for_generated_code}
  bool get isDisposed => _isDisposed;
  bool _isDisposed = false;
}
