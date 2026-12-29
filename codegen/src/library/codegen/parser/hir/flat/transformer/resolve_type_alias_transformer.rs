use crate::codegen::ir::hir::flat::pack::HirFlatPack;
use crate::codegen::ir::hir::flat::type_alias::HirFlatTypeAlias;
use crate::codegen::parser::mir::parser::ty::misc::convert_ident_str;
use std::collections::HashMap;
use syn::TypePath;
use syn::visit::{self, Visit};
use topological_sort::TopologicalSort;

pub(crate) fn transform(mut pack: HirFlatPack) -> anyhow::Result<HirFlatPack> {
    resolve_type_aliases(&mut pack.types)?;
    Ok(pack)
}

// Validate nested and generic references before MIR substitution. Resolving
// only the outer identifier misses cycles such as `type A<T> = Vec<A<T>>`.
fn resolve_type_aliases(aliases: &mut [HirFlatTypeAlias]) -> anyhow::Result<()> {
    let indices: HashMap<_, _> = aliases
        .iter()
        .enumerate()
        .map(|(index, alias)| (alias.ident.clone(), index))
        .collect();
    let mut graph = TopologicalSort::<usize>::new();
    for (index, alias) in aliases.iter().enumerate() {
        AliasDependencies {
            index,
            params: &alias.type_params,
            indices: &indices,
            graph: &mut graph,
        }
        .visit_type(&alias.target);
    }
    for index in graph.pop_iter() {
        // Substitution of generic arguments is deferred to each use site.
        let alias = &aliases[index];
        if alias.type_params.is_empty()
            && let Some(key) = convert_ident_str(&alias.target)
            && let Some(&target) = indices.get(&key)
            && aliases[target].type_params.is_empty()
        {
            aliases[index].target = aliases[target].target.clone();
        }
    }
    if !graph.is_empty() {
        let mut names: Vec<_> = graph
            .into_items()
            .map(|i| aliases[i].ident.as_str())
            .collect();
        names.sort_unstable();
        anyhow::bail!(
            "cyclic type alias dependencies prevent resolving {}",
            names.join(", ")
        );
    }
    Ok(())
}

struct AliasDependencies<'a> {
    index: usize,
    params: &'a [String],
    indices: &'a HashMap<String, usize>,
    graph: &'a mut TopologicalSort<usize>,
}

impl<'ast> Visit<'ast> for AliasDependencies<'_> {
    fn visit_type_path(&mut self, node: &'ast TypePath) {
        let path = &node.path;
        if node.qself.is_none() && path.leading_colon.is_none() && path.segments.len() == 1 {
            let name = path.segments[0].ident.to_string();
            if !self.params.contains(&name)
                && let Some(&target) = self.indices.get(&name)
            {
                self.graph.add_dependency(target, self.index);
            }
        }
        visit::visit_type_path(self, node);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;
    use syn::{Type, parse_str};

    fn resolve(src: HashMap<String, Type>) -> HashMap<String, Type> {
        let mut aliases: Vec<_> = src
            .into_iter()
            .map(|(ident, target)| HirFlatTypeAlias {
                ident,
                target,
                type_params: vec![],
            })
            .collect();
        resolve_type_aliases(&mut aliases).unwrap();
        aliases
            .into_iter()
            .map(|alias| (alias.ident, alias.target))
            .collect()
    }

    #[test]
    fn detects_nested_cycles_and_respects_parameter_shadowing() {
        let mut aliases = [
            HirFlatTypeAlias {
                ident: "A".into(),
                target: parse_str("B<i32>").unwrap(),
                type_params: vec![],
            },
            HirFlatTypeAlias {
                ident: "B".into(),
                target: parse_str("Vec<(A, T)>").unwrap(),
                type_params: vec!["T".into()],
            },
        ];
        assert!(
            resolve_type_aliases(&mut aliases)
                .unwrap_err()
                .to_string()
                .contains("A, B")
        );
        aliases[1].type_params = vec!["A".into()];
        aliases[1].target = parse_str("Vec<(A, other::B)>").unwrap();
        resolve_type_aliases(&mut aliases).unwrap();
        aliases[0].target = parse_str("A").unwrap();
        assert!(resolve_type_aliases(&mut aliases).is_err());
    }

    /// Resolves an alias through a nested primary alias.
    #[test]
    fn test_topo_resolve_primary_type_with_nest() {
        let input = HashMap::from([
            ("id".to_string(), parse_str::<Type>("i32").unwrap()),
            ("UserId".to_string(), parse_str::<Type>("id").unwrap()),
        ]);
        let expect = HashMap::from([
            ("id".to_string(), parse_str::<Type>("i32").unwrap()),
            ("UserId".to_string(), parse_str::<Type>("i32").unwrap()),
        ]);
        let output = resolve(input);
        assert_eq!(output, expect);
    }

    /// Preserves a primary type alias unchanged.
    #[test]
    fn test_topo_resolve_primary_type() {
        let input = HashMap::from([("id".to_string(), parse_str::<Type>("i32").unwrap())]);
        let expect = HashMap::from([("id".to_string(), parse_str::<Type>("i32").unwrap())]);

        let output = resolve(input);
        assert_eq!(output, expect);
    }

    /// Preserves an alias whose function-pointer target cannot be eagerly resolved.
    #[test]
    fn test_topo_resolve3_unhandle_case() {
        let input = HashMap::from([("DartPostCObjectFnType".to_string(), parse_str::<Type>(r#"unsafe extern "C" fn(port_id: DartPort, message: *mut std::ffi::c_void) -> bool"#).unwrap())]);
        let expect = HashMap::from([("DartPostCObjectFnType".to_string(), parse_str::<Type>(r#"unsafe extern "C" fn(port_id: DartPort, message: *mut std::ffi::c_void) -> bool"#).unwrap())]);
        let output = resolve(input);
        assert_eq!(output, expect);
    }

    /// Propagates an unsupported target through a dependent alias.
    #[test]
    fn test_topo_resolve_unhandle_case_with_nest() {
        let input = HashMap::from([
            ("DartPostCObjectFnType".to_string(), parse_str::<Type>(r#"unsafe extern "C" fn(port_id: DartPort, message: *mut std::ffi::c_void) -> bool"#).unwrap()),
            (
                "DartPostCObjectFnTypeAlias".to_string(),
                parse_str::<Type>("DartPostCObjectFnType").unwrap(),
            )
        ]);
        let expect = HashMap::from([
            ("DartPostCObjectFnType".to_string(), parse_str::<Type>(r#"unsafe extern "C" fn(port_id: DartPort, message: *mut std::ffi::c_void) -> bool"#).unwrap()),
            ("DartPostCObjectFnTypeAlias".to_string(), parse_str::<Type>(r#"unsafe extern "C" fn(port_id: DartPort, message: *mut std::ffi::c_void) -> bool"#).unwrap()),
        ]);
        let output = resolve(input);
        assert_eq!(&output, &expect);
    }

    /// Preserves generic aliases while eagerly resolving non-generic aliases.
    #[test]
    fn transform_preserves_generic_aliases() -> anyhow::Result<()> {
        let pack = HirFlatPack {
            types: vec![
                HirFlatTypeAlias {
                    ident: "RawId".to_owned(),
                    target: parse_str("i32").unwrap(),
                    type_params: vec![],
                },
                HirFlatTypeAlias {
                    ident: "Id".to_owned(),
                    target: parse_str("RawId").unwrap(),
                    type_params: vec![],
                },
                HirFlatTypeAlias {
                    ident: "ResultAlias".to_owned(),
                    target: parse_str("Result<T, Id>").unwrap(),
                    type_params: vec!["T".to_owned()],
                },
            ],
            ..HirFlatPack::default()
        };

        let transformed = transform(pack)?;

        let raw_id = transformed
            .types
            .iter()
            .find(|alias| alias.ident == "RawId")
            .unwrap();
        let id = transformed
            .types
            .iter()
            .find(|alias| alias.ident == "Id")
            .unwrap();
        let result_alias = transformed
            .types
            .iter()
            .find(|alias| alias.ident == "ResultAlias")
            .unwrap();

        assert_eq!(raw_id.type_params, Vec::<String>::new());
        assert_eq!(raw_id.target, parse_str("i32").unwrap());
        assert_eq!(id.type_params, Vec::<String>::new());
        assert_eq!(id.target, parse_str("i32").unwrap());
        assert_eq!(result_alias.target, parse_str("Result<T, Id>").unwrap());
        assert_eq!(result_alias.type_params, vec!["T"]);
        Ok(())
    }
}
