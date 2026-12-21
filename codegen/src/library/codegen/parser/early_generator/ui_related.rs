use crate::codegen::ir::early_generator::pack::IrEarlyGeneratorPack;
use crate::codegen::parser::hir::flat::extra_code_injector::{
    InjectExtraCodeBlock, inject_extra_codes,
};
use crate::codegen::parser::mir::internal_config::ParserMirInternalConfig;
use crate::codegen::parser::mir::parser::attribute::CaliveneAttributes;
use crate::utils::basic_code::dart_header_code::DartHeaderCode;
use crate::utils::basic_code::general_code::GeneralDartCode;

pub(crate) fn generate(
    pack: &mut IrEarlyGeneratorPack,
    config_mir: &ParserMirInternalConfig,
) -> anyhow::Result<()> {
    if !should_enable_ui(pack)? {
        return Ok(());
    }

    let output_namespace = &(config_mir.rust_input_namespace_pack).rust_output_path_namespace;
    inject_extra_codes(
        &mut pack.hir_flat_pack,
        output_namespace,
        &[InjectExtraCodeBlock {
            code: generate_rust_boilerplate(),
            should_parse: true,
        }],
    )?;

    pack.hir_flat_pack.extra_dart_output_code += generate_dart_boilerplate();

    Ok(())
}

fn should_enable_ui(pack: &mut IrEarlyGeneratorPack) -> anyhow::Result<bool> {
    for ty in &pack.hir_flat_pack.structs {
        let attr = CaliveneAttributes::parse(&ty.src.attrs)?;
        if attr.ui_state() {
            return Ok(true);
        }
    }
    Ok(false)
}

fn generate_rust_boilerplate() -> String {
    r###"
#[cfg_attr(calivene_expand, allow(reason = "calivene: opaque"))]
#[cfg_attr(calivene_expand, allow(reason = r##"calivene: dart_code = r#"
    factory BaseRustState({required void Function() onMutate}) {
        final object = BaseRustState.empty();
        object.createNotifyUiStream().listen((_) => onMutate());
        return object;
    }
"#"##))]
#[derive(Default)]
pub struct BaseRustState {
    notify_ui: Option<StreamSink<()>>,
}

impl BaseRustState {
    #[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
    pub fn empty() -> Self {
        Self { notify_ui: None }
    }

    #[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
    pub fn create_notify_ui_stream(&mut self, sink: StreamSink<()>) {
        self.notify_ui = Some(sink);
    }

    #[cfg_attr(calivene_expand, allow(reason = "calivene: ignore"))]
    pub(crate) fn on_mutation(&self) {
        // Mutations can precede attachment or race with the UI closing its port.
        if let Some(sink) = &self.notify_ui {
            let _ = sink.add(());
        }
    }
}
    "###
    .to_owned()
}

fn generate_dart_boilerplate() -> GeneralDartCode {
    GeneralDartCode {
        header: DartHeaderCode {
            // The OHOS fork ships Material inside Flutter. Keep dart fix from migrating this import.
            file_top: "\n// ignore_for_file: deprecated_member_use\n".to_owned(),
            import: "import 'package:flutter/material.dart';".to_owned(),
            ..Default::default()
        },
        body: r###"
/// The app owns the Rust state returned by [state] and disposes it on unmount.
Future<void> runRustApp<T>({
  required Widget Function(T state) body,
  required T Function() state,
}) async {
  await RustLib.init();
  runApp(_MyApp(body: (s) => body(s), state: state()));
}

// improve typing later
class _MyApp extends StatefulWidget {
  final Widget Function(dynamic state) body;
  final dynamic state;

  const _MyApp({
    required this.body,
    required this.state,
  });

  @override
  State<_MyApp> createState() => _MyAppState();
}

class _MyAppState extends State<_MyApp> {
  late final BaseRustState baseState;

  @override
  void initState() {
    super.initState();
    baseState = BaseRustState(onMutate: () {
      if (mounted) setState(() {});
    });
    widget.state.setBaseState(baseState: baseState);
  }

  @override
  void dispose() {
    // The model owns the notification sink after setBaseState transfers it.
    final state = widget.state;
    if (state is RustOpaqueInterface) state.dispose();
    baseState.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    // We can allow users to customize MaterialApp/Scaffold by exposing another argument
    // like `Widget Function() app`; but for simplicity let's customize the `body` by default.
    return MaterialApp(
      theme: ThemeData(
        colorScheme: ColorScheme.fromSeed(seedColor: Colors.blue),
        useMaterial3: true,
      ),
      home: Scaffold(body: widget.body(widget.state)),
    );
  }
}

/// Adapted from https://github.com/mobxjs/mobx.dart/issues/750
// TODO: Move to support library instead of inlining here
class SyncTextField extends StatefulWidget {
  final String text;

  // forward
  final ValueChanged<String>? onChanged;
  final InputDecoration? decoration;
  final ValueChanged<String>? onSubmitted;

  const SyncTextField({
    super.key,
    required this.text,
    this.onChanged,
    this.decoration,
    this.onSubmitted,
  });

  @override
  State<SyncTextField> createState() => _SyncTextFieldState();
}

class _SyncTextFieldState extends State<SyncTextField> {
  late final TextEditingController _controller;

  @override
  void initState() {
    super.initState();
    _controller = TextEditingController();
    _controller.text = widget.text;
  }

  @override
  void didUpdateWidget(covariant SyncTextField oldWidget) {
    super.didUpdateWidget(oldWidget);
    if (_controller.text != widget.text) _controller.text = widget.text;
  }

  @override
  void dispose() {
    _controller.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    return TextField(
      controller: _controller,
      // forward
      onChanged: widget.onChanged,
      decoration: widget.decoration,
      onSubmitted: widget.onSubmitted,
    );
  }
}
    "###
        .to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::{generate_dart_boilerplate, generate_rust_boilerplate};

    /// Includes the Rust UI state and notification bridge definitions.
    #[test]
    fn generates_rust_ui_boilerplate() {
        let code = generate_rust_boilerplate();

        assert!(code.contains("pub struct BaseRustState"));
        assert!(code.contains("create_notify_ui_stream"));
        assert!(code.contains("on_mutation"));
    }

    /// Includes the Dart app bootstrap and synchronized text field.
    #[test]
    fn generates_dart_ui_boilerplate() {
        let code = generate_dart_boilerplate();

        assert!(code.header.import.contains("package:flutter/material.dart"));
        assert!(!code.body.contains("import '"));
        assert!(code.body.contains("Future<void> runRustApp"));
        assert!(code.body.contains("class SyncTextField"));
        assert!(code.body.contains("BaseRustState(onMutate"));
    }
}
