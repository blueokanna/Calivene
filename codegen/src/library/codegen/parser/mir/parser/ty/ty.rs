use crate::codegen::ir::mir::ty::MirType;
use crate::codegen::parser::mir::parser::ty::generic_type_alias::{
    extract_generic_type_args, substitute_type_params,
};
use crate::codegen::parser::mir::parser::ty::misc::convert_ident_str;
use crate::codegen::parser::mir::parser::ty::{TypeParserParsingContext, TypeParserWithContext};
use crate::utils::syn_utils::ty_to_string;
use anyhow::Context;
use std::borrow::Cow;
use syn::Type;

impl TypeParserWithContext<'_, '_, '_> {
    pub(crate) fn parse_type(&mut self, ty: &Type) -> anyhow::Result<MirType> {
        let depth = self.inner.alias_budget.depth;
        let result = self
            .resolve_alias(ty)
            .and_then(|resolved| self.parse_type_inner(&resolved));
        // Nested lists and tuples share their enclosing alias expansion budget.
        // Restore it on errors too, since parsing may continue with another API.
        self.inner.alias_budget.depth = depth;
        let ans = result?;
        log::debug!(
            "TypeParserWithContext.parse_type ty={} ans={ans:?}",
            ty_to_string(ty)
        );
        Ok(ans)
    }

    pub(crate) fn parse_type_with_context(
        &mut self,
        ty: &Type,
        context_modifier: impl FnOnce(&TypeParserParsingContext) -> TypeParserParsingContext,
    ) -> anyhow::Result<MirType> {
        let new_context = context_modifier(self.context);
        let mut self_with_context = TypeParserWithContext {
            inner: self.inner,
            context: &new_context,
        };
        self_with_context.parse_type(ty)
    }

    fn parse_type_inner(&mut self, ty: &Type) -> anyhow::Result<MirType> {
        Ok(match ty {
            Type::Path(x) => self.parse_type_path(x)?,
            Type::Array(x) => self.parse_type_array(x)?,
            Type::Slice(x) => self.parse_type_slice(x)?,
            Type::Tuple(x) => self.parse_type_tuple(x)?,
            Type::TraitObject(x) => self.parse_type_trait_object(x)?,
            Type::ImplTrait(x) => self
                .parse_type_impl_trait_dart_fn(x)
                .context("when trying to parse DartFn")?,
            _ => self.parse_type_rust_auto_opaque_implicit(None, ty, None, None)?,
        })
    }

    fn resolve_alias<'a>(&mut self, ty: &'a Type) -> anyhow::Result<Cow<'a, Type>> {
        if self.inner.src_generic_type_aliases.is_empty() && self.inner.src_types.is_empty() {
            return Ok(Cow::Borrowed(ty));
        }
        let mut current = Cow::Borrowed(ty);
        let budget = &mut self.inner.alias_budget;
        loop {
            let Some(key) = convert_ident_str(&current) else {
                return Ok(current);
            };
            if let Some(template) = self.inner.src_generic_type_aliases.get(&key)
                && let Some(args) = extract_generic_type_args(&current)
                && args.len() == template.type_params.len()
            {
                budget.enter(&key)?;
                let next =
                    substitute_type_params(&template.type_params, &template.target, &args, budget)
                        .with_context(|| format!("while expanding type alias `{key}`"))?;
                current = Cow::Owned(next);
                continue;
            }
            // A plain alias can itself refer to a generic specialization.
            if let Some(alias) = self.inner.src_types.get(&key) {
                budget.enter(&key)?;
                budget.charge(alias)?;
                current = Cow::Owned(alias.clone());
                continue;
            }
            return Ok(current);
        }
    }
}
