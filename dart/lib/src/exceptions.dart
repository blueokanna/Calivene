/// Base class for exceptions in calivene
class CaliveneException implements Exception {}

/// The rust code is panicked
class PanicException implements CaliveneException {
  /// The error message
  final String message;

  /// The rust code is panicked
  PanicException(this.message);

  @override
  String toString() => 'PanicException($message)';
}

/// The rust code returns `anyhow::Error`
class AnyhowException implements CaliveneException {
  /// The error message
  final String message;

  /// The rust code returns `anyhow::Error`
  AnyhowException(this.message);

  @override
  String toString() => 'AnyhowException($message)';
}

/// Interface indicating exceptions that have backtrace (stack trace)
abstract class CaliveneBacktracedException extends CaliveneException {
  /// The backtrace (stack trace) of the exception
  String get backtrace;
}

/// Platform is not matched
class PlatformMismatchException implements CaliveneException {
  /// Constructs an exception
  const PlatformMismatchException();

  static const _wasm = 'Not implemented on non-WASM platforms';

  @override
  String toString() => _wasm;
}

/// Cannot modify a typed list
class UnmodifiableTypedListException implements CaliveneException {
  /// Constructs an exception
  const UnmodifiableTypedListException();

  static const _message = 'Cannot modify the length of typed lists.';

  @override
  String toString() => _message;
}
