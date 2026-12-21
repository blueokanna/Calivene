/// {@macro calivene.only_for_generated_code}
library;

export 'package:calivene/calivene_for_generated_io.dart'
    if (dart.library.js_interop) 'package:calivene/calivene_for_generated_web.dart';
export 'package:calivene/src/logging/calivene_logging.dart'
    show CaliveneDartLogging, CaliveneLogRecordData, kCaliveneDartLogging;
