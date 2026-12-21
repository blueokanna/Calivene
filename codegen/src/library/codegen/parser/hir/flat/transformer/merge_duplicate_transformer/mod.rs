use itertools::Itertools;
use nextjson::NsonSerialize;
use std::fmt::Debug;
use std::hash::Hash;

use crate::codegen::ir::hir::flat::pack::HirFlatPack;

use crate::codegen::parser::hir::flat::transformer::merge_duplicate_transformer::base::BaseMerger;
use crate::codegen::parser::hir::flat::transformer::merge_duplicate_transformer::function_calivene_override_merger::FunctionCaliveneOverrideMerger;
use crate::codegen::parser::hir::flat::transformer::merge_duplicate_transformer::third_party_override_merger::ThirdPartyOverrideMerger;
use crate::codegen::parser::hir::flat::transformer::merge_duplicate_transformer::trait_def_default_impl_merger::TraitDefDefaultImplMerger;

pub(crate) mod base;
pub(crate) mod function_calivene_override_merger;
pub(crate) mod third_party_override_merger;
pub(crate) mod trait_def_default_impl_merger;

pub(crate) fn transform(mut pack: HirFlatPack) -> anyhow::Result<HirFlatPack> {
    transform_component(
        &mut pack.functions,
        |x| x.owner_and_name_for_dedup(),
        |merger, a, b| merger.merge_functions(a, b),
    );
    transform_component(
        &mut pack.structs,
        |x| x.name.name.clone(),
        |merger, a, b| merger.merge_structs(a, b),
    );
    transform_component(
        &mut pack.enums,
        |x| x.name.name.clone(),
        |merger, a, b| merger.merge_enums(a, b),
    );
    transform_component(
        &mut pack.traits,
        |x| x.name.name.clone(),
        |merger, a, b| merger.merge_traits(a, b),
    );

    Ok(pack)
}

fn transform_component<T: NsonSerialize, K: Eq + Hash + Debug>(
    items: &mut Vec<T>,
    key: impl Fn(&T) -> K,
    merge: impl Fn(&dyn BaseMerger, &T, &T) -> Option<T>,
) {
    use std::collections::{HashMap, hash_map::Entry};

    let mut positions = HashMap::with_capacity(items.len());
    let mut duplicates = HashMap::<usize, Vec<T>>::new();
    let mut next = 0;
    // Leave unique items in source order. Only allocate groups for repeated keys.
    *items = std::mem::take(items)
        .into_iter()
        .filter_map(|item| match positions.entry(key(&item)) {
            Entry::Vacant(entry) => {
                entry.insert(next);
                next += 1;
                Some(item)
            }
            Entry::Occupied(entry) => {
                duplicates.entry(*entry.get()).or_default().push(item);
                None
            }
        })
        .collect();
    drop(positions);

    let mergers: [&dyn BaseMerger; 3] = [
        &ThirdPartyOverrideMerger,
        &FunctionCaliveneOverrideMerger,
        &TraitDefDefaultImplMerger,
    ];
    if duplicates.is_empty() {
        return;
    }
    *items = std::mem::take(items)
        .into_iter()
        .enumerate()
        .map(|(index, first)| {
            let Some(mut group) = duplicates.remove(&index) else {
                return first;
            };
            group.insert(0, first);
            for merger in mergers {
                merge_vec_by_pair(&mut group, |a, b| merge(merger, a, b));
            }
            if group.len() > 1 {
                log::info!(
                    "Multiple definitions for {:?} after merging, selecting the first ({})",
                    key(&group[0]),
                    group
                        .iter()
                        .map(|x| nextjson::to_string(x).unwrap_or_else(|e| e.to_string()))
                        .join(", "),
                );
            }
            group.swap_remove(0)
        })
        .collect();
}

fn merge_vec_by_pair<T>(vec: &mut Vec<T>, merger: impl Fn(&T, &T) -> Option<T>) {
    let mut act_one_round = || {
        // merge(i,j) may be different from merge(j,i)
        for i in 0..vec.len() {
            for j in 0..vec.len() {
                if i == j {
                    continue;
                }

                if let Some(merged) = merger(&vec[i], &vec[j]) {
                    vec.remove(i.max(j));
                    vec.remove(i.min(j));
                    vec.push(merged);

                    return true;
                }
            }
        }
        false
    };

    while act_one_round() {}
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preserves_source_order_and_merges_only_matching_keys() {
        let mut names = vec!["z1", "a1", "z2", "b1", "a2", "z3"];
        transform_component(
            &mut names,
            |name| name.as_bytes()[0],
            |_, left, right| match (*left, *right) {
                ("z1", "z2") => Some("z12"),
                ("z12", "z3") => Some("z123"),
                _ => None,
            },
        );
        assert_eq!(names, ["z123", "a1", "b1"]);
    }

    /// Repeats directional pair merges until no eligible pair remains.
    #[test]
    fn repeatedly_merges_pairs_until_stable() {
        let mut values = vec![1, 2, 3, 4];

        merge_vec_by_pair(&mut values, |left, right| match (*left, *right) {
            (1, 2) => Some(3),
            (3, 4) => Some(7),
            _ => None,
        });

        assert_eq!(values, vec![3, 7]);
    }

    /// Retains every value when no directional pair can merge.
    #[test]
    fn retains_values_when_no_pair_merges() {
        let mut values = vec![1, 2];

        merge_vec_by_pair(&mut values, |_, _| None);

        assert_eq!(values, vec![1, 2]);
    }
}
