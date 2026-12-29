use std::collections::HashMap;
use syn::visit::{self, Visit};
use syn::visit_mut::VisitMut;
use syn::{GenericArgument, PathArguments, Type, TypePath};

// A depth limit alone permits exponential growth in a chain of Pair<T, T>
// substitutions. Account for each copied type before allocating its subtree.
const MAX_ALIAS_NODES: usize = 65_536;
const MAX_ALIAS_DEPTH: usize = 64;

#[derive(Default)]
pub(super) struct AliasBudget {
    pub depth: usize,
    nodes: usize,
}

impl AliasBudget {
    pub fn enter(&mut self, name: &str) -> anyhow::Result<()> {
        if self.depth == 0 {
            self.nodes = 0;
        }
        anyhow::ensure!(
            self.depth < MAX_ALIAS_DEPTH,
            "type alias expansion exceeds {MAX_ALIAS_DEPTH} steps at `{name}`"
        );
        self.depth += 1;
        Ok(())
    }

    pub fn charge(&mut self, ty: &Type) -> anyhow::Result<()> {
        NodeCounter {
            nodes: &mut self.nodes,
            depth: 0,
        }
        .visit_type(ty);
        anyhow::ensure!(
            self.nodes <= MAX_ALIAS_NODES,
            "type alias expansion exceeds the syntax tree budget"
        );
        Ok(())
    }
}

struct NodeCounter<'a> {
    nodes: &'a mut usize,
    depth: usize,
}

impl<'ast> Visit<'ast> for NodeCounter<'_> {
    fn visit_type(&mut self, ty: &'ast Type) {
        if self.depth >= MAX_ALIAS_DEPTH || *self.nodes >= MAX_ALIAS_NODES {
            *self.nodes = MAX_ALIAS_NODES + 1;
            return;
        }
        *self.nodes += 1;
        self.depth += 1;
        visit::visit_type(self, ty);
        self.depth -= 1;
    }
}

/// Substitute the type parameters of a generic alias template with the concrete
/// arguments found at a use site.
///
/// For `type AppResult<T> = Result<T, AppError>` (template `type_params = ["T"]`,
/// `target = Result<T, AppError>`) applied to `AppResult<MyDto>`
/// (`args = [MyDto]`), this returns `Result<MyDto, AppError>`.
///
/// Only fully applied aliases can be substituted. The caller leaves partial
/// applications untouched.
pub(super) fn substitute_type_params(
    type_params: &[String],
    target: &Type,
    args: &[&Type],
    budget: &mut AliasBudget,
) -> anyhow::Result<Type> {
    anyhow::ensure!(
        args.len() == type_params.len(),
        "type alias argument count mismatch"
    );
    budget.charge(target)?;
    let mapping = type_params
        .iter()
        .map(String::as_str)
        .zip(args.iter().copied())
        .collect();
    let mut output = target.clone();
    let mut subst = ParamSubstitutor {
        mapping,
        budget,
        result: Ok(()),
    };
    subst.visit_type_mut(&mut output);
    subst.result?;
    Ok(output)
}

/// Extract the angle-bracketed generic type arguments from the last segment of a
/// path type, e.g. `[MyDto]` for `AppResult<MyDto>`. Returns `None` if the type
/// is not a path or has no angle-bracketed arguments.
pub(super) fn extract_generic_type_args(ty: &Type) -> Option<Vec<&Type>> {
    if let Type::Path(TypePath {
        qself: None, path, ..
    }) = ty
        && let Some(segment) = path.segments.last()
        && let PathArguments::AngleBracketed(angle_bracketed) = &segment.arguments
    {
        let types = (angle_bracketed.args.iter())
            .filter_map(|arg| match arg {
                GenericArgument::Type(t) => Some(t),
                _ => None,
            })
            .collect();
        return Some(types);
    }
    None
}

struct ParamSubstitutor<'a> {
    mapping: HashMap<&'a str, &'a Type>,
    budget: &'a mut AliasBudget,
    result: anyhow::Result<()>,
}

impl VisitMut for ParamSubstitutor<'_> {
    fn visit_type_mut(&mut self, node: &mut Type) {
        if self.result.is_err() {
            return;
        }
        // Replace a bare identifier (e.g. `T`) that matches a type parameter with
        // the concrete argument. Only single-segment paths without their own
        // generic arguments are considered type-parameter references.
        if let Type::Path(TypePath {
            qself: None, path, ..
        }) = node
            && path.leading_colon.is_none()
            && path.segments.len() == 1
        {
            let segment = &path.segments[0];
            if matches!(segment.arguments, PathArguments::None)
                && let Some(&replacement) = self.mapping.get(segment.ident.to_string().as_str())
            {
                self.result = self.budget.charge(replacement);
                if self.result.is_ok() {
                    *node = replacement.clone();
                }
                // Do not recurse into the freshly substituted type.
                return;
            }
        }

        syn::visit_mut::visit_type_mut(self, node);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use syn::parse_quote;

    fn parse(s: &str) -> Type {
        syn::parse_str(s).unwrap()
    }

    /// Substitutes a single alias parameter in its result position.
    #[test]
    fn test_substitute_simple_result_alias() {
        let target: Type = parse_quote!(Result<T, AppError>);
        let output = substitute_type_params(
            &["T".to_owned()],
            &target,
            &[&parse("MyDto")],
            &mut AliasBudget::default(),
        )
        .unwrap();
        assert_eq!(output, parse_quote!(Result<MyDto, AppError>));
    }

    /// Preserves the caller-supplied order while substituting multiple parameters.
    #[test]
    fn test_substitute_multiple_params() {
        let target: Type = parse_quote!((B, A));
        let output = substitute_type_params(
            &["A".to_owned(), "B".to_owned()],
            &target,
            &[&parse("i32"), &parse("String")],
            &mut AliasBudget::default(),
        )
        .unwrap();
        assert_eq!(output, parse_quote!((String, i32)));
    }

    /// Rewrites parameters inside nested generic arguments.
    #[test]
    fn test_substitute_nested_param() {
        let target: Type = parse_quote!(Vec<Option<T>>);
        let output = substitute_type_params(
            &["T".to_owned()],
            &target,
            &[&parse("MyDto")],
            &mut AliasBudget::default(),
        )
        .unwrap();
        assert_eq!(output, parse_quote!(Vec<Option<MyDto>>));
    }

    /// Rejects aliases whose supplied argument count does not match.
    #[test]
    fn test_substitute_arg_count_mismatch_is_rejected() {
        let target: Type = parse_quote!(Result<T, AppError>);
        assert!(
            substitute_type_params(
                &["T".to_owned()],
                &target,
                &[&parse("MyDto"), &parse("Extra")],
                &mut AliasBudget::default()
            )
            .is_err()
        );
    }

    /// Extracts the sole type argument from a generic path.
    #[test]
    fn test_extract_generic_type_args() {
        let ty = parse("AppResult<MyDto>");
        assert_eq!(
            extract_generic_type_args(&ty).unwrap(),
            vec![&parse("MyDto")]
        );
    }

    /// Extracts every type argument from a multi-argument path.
    #[test]
    fn test_extract_generic_type_args_multiple() {
        let ty = parse("Map<String, i32>");
        assert_eq!(
            extract_generic_type_args(&ty).unwrap(),
            vec![&parse("String"), &parse("i32")]
        );
    }

    /// Reports no arguments for a path without angle brackets.
    #[test]
    fn test_extract_generic_type_args_none_for_plain_path() {
        assert!(extract_generic_type_args(&parse("PlainType")).is_none());
    }

    /// Reads arguments from the last segment of a qualified path.
    #[test]
    fn test_extract_generic_type_args_qualified_path() {
        let ty = parse("std::result::Result<MyDto>");
        assert_eq!(
            extract_generic_type_args(&ty).unwrap(),
            vec![&parse("MyDto")]
        );
    }

    /// Excludes lifetime and const arguments from the extracted type list.
    #[test]
    fn test_extract_generic_type_args_skips_non_type_args() {
        let ty = parse("Cow<'a, str>");
        assert_eq!(extract_generic_type_args(&ty).unwrap(), vec![&parse("str")]);
    }

    /// Leaves qualified paths named like a parameter unchanged.
    #[test]
    fn test_substitute_does_not_replace_qualified_parameter_name() {
        let target: Type = parse_quote!(module::T);
        let output = substitute_type_params(
            &["T".to_owned()],
            &target,
            &[&parse("String")],
            &mut AliasBudget::default(),
        )
        .unwrap();

        assert_eq!(output, parse_quote!(module::T));
    }

    #[test]
    fn expansion_limits_copies_before_cloning_and_resets_for_next_use() {
        let mut budget = AliasBudget::default();
        for _ in 0..MAX_ALIAS_DEPTH {
            budget.enter("Pair").unwrap();
        }
        assert!(budget.enter("Pair").is_err());
        budget.nodes = MAX_ALIAS_NODES - 4;
        let result = substitute_type_params(
            &["T".into()],
            &parse("(T,T)"),
            &[&parse("i32")],
            &mut budget,
        );
        assert!(result.unwrap_err().to_string().contains("budget"));
        budget.depth = 0;
        budget.enter("Next").unwrap();
        assert_eq!(budget.nodes, 0);
    }
}
