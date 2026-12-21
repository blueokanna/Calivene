import 'dart:ffi' as ffi;

import 'package:calivene/src/generalized_uint8list/rust_vec_u8.dart';

/// {@macro calivene.internal}
typedef PlatformGeneralizedUint8List = RustVecU8;

/// {@macro calivene.internal}
typedef PlatformGeneralizedUint8ListPtr = ffi.Pointer<ffi.Uint8>;
