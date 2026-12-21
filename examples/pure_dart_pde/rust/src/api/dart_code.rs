// AUTO-GENERATED FROM examples/pure_dart, DO NOT EDIT

// CALIVENE_INTERNAL_GENERATOR: {"forbiddenDuplicatorModes": ["sync", "rustAsync", "sse", "sync sse", "rustAsync sse"]}

#[cfg_attr(
    calivene_expand,
    allow(reason = r#"calivene: non_hash,
    non_eq,
    non_to_string,
    dart_code = "
  import 'dart:math';

  int dummyMethodThatNeedsDartImport() => Random().nextInt(10);

  @override
  bool operator ==(Object other) =>
    other is TranslatableStructWithDartCodeTwinNormal && a == other.a;

  @override
  int get hashCode => a.hashCode;

  @override
  String toString() => 'custom-translatable($a)';

  int dartCodeMethod() => a * 2;
""#)
)]
pub struct TranslatableStructWithDartCodeTwinNormal {
    pub a: i32,
}

impl TranslatableStructWithDartCodeTwinNormal {
    pub fn normal_method_twin_normal(&self) -> i32 {
        self.a * 2
    }
}

#[cfg_attr(
    calivene_expand,
    allow(reason = r#"calivene: opaque, dart_code = "static int get dartCodeGetter => 123;""#)
)]
pub struct OpaqueStructWithDartCodeTwinNormal;

impl OpaqueStructWithDartCodeTwinNormal {
    pub fn normal_method_twin_normal(&self) -> i32 {
        100
    }
}
