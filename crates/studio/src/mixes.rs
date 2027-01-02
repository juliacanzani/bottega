//! Mixes the painter has named, and what is in them.

use std::collections::BTreeMap;

use bottega_engine::{Library, Shares, same};

use crate::passage::names;

/// Paints and their parts by volume: pigments, or mixes that have a name.
pub type Recipe = BTreeMap<String, f64>;

/// Named mixes, each worked out to shares of pigments that come to 1.
#[derive(Debug, Clone, Default)]
pub struct Mixes(BTreeMap<String, BTreeMap<String, f64>>);

impl Mixes {
    /// These mixes and new ones, which may be made from one another in any
    /// order. A new recipe for an old name replaces it, and leaves mixes made
    /// from it earlier as they were.
    pub fn with(
        &self,
        recipes: &BTreeMap<String, Recipe>,
        library: &Library,
        tubes: Option<&[String]>,
    ) -> Result<Self, String> {
        for name in recipes.keys() {
            if name.trim().is_empty() {
                return Err("mixes: a mix needs a name".to_owned());
            }
            if library.pigments.contains_key(name) {
                return Err(format!(
                    "mixes.{name}: that is a pigment; choose another name"
                ));
            }
        }
        let mut all = self.clone();
        // A mix is worked out once everything new in it has been.
        let mut left: Vec<(&String, &Recipe)> = recipes.iter().collect();
        while !left.is_empty() {
            let waiting: Vec<&String> = left.iter().map(|(name, _)| *name).collect();
            let (ready, rest): (Vec<_>, Vec<_>) = left
                .into_iter()
                .partition(|(_, recipe)| !recipe.keys().any(|paint| waiting.contains(&paint)));
            if ready.is_empty() {
                let (name, _) = rest[0];
                return Err(format!(
                    "mixes.{name}: it is made from itself; to change a mix, give the new one \
                     another name"
                ));
            }
            for (name, recipe) in ready {
                let pigments = all
                    .pigments(recipe, library, tubes)
                    .map_err(|problem| format!("mixes.{name}: {problem}"))?;
                let total: f64 = pigments.values().sum();
                let shares = pigments.into_iter().map(|(p, part)| (p, part / total));
                all.0.insert(name.clone(), shares.collect());
            }
            left = rest;
        }
        Ok(all)
    }

    /// A recipe in pigments alone. One without mixes comes back as it is. Only
    /// the painter's tubes may be in it, if it had to choose some.
    pub fn pigments(
        &self,
        recipe: &Recipe,
        library: &Library,
        tubes: Option<&[String]>,
    ) -> Result<BTreeMap<String, f64>, String> {
        if recipe.is_empty() {
            return Err("name at least one pigment or mix".to_owned());
        }
        let mut pigments = BTreeMap::new();
        for (paint, &parts) in recipe {
            if parts <= 0.0 {
                return Err(format!("the parts of {paint} must be above 0"));
            }
            let usable = match tubes {
                // What thins paint is always at hand.
                Some(tubes) => {
                    tubes.contains(paint)
                        || library.pigments.get(paint).is_some_and(|p| p.is_liquid())
                }
                None => library.pigments.contains_key(paint),
            };
            if usable {
                *pigments.entry(paint.clone()).or_insert(0.0) += parts;
            } else if let Some(mix) = self.0.get(paint) {
                for (pigment, share) in mix {
                    *pigments.entry(pigment.clone()).or_insert(0.0) += parts * share;
                }
            } else {
                let mixes = match self.names() {
                    Some(mixes) => format!("your mixes are {mixes}"),
                    None => "you have named no mixes".to_owned(),
                };
                return Err(match tubes {
                    Some(tubes) => format!(
                        "you have no tube or mix named {paint}; your tubes are {}, and {mixes}",
                        tubes.join(", ")
                    ),
                    None => format!(
                        "there is no pigment or mix named {paint}; the pigments are {}, and \
                         {mixes}",
                        names(&library.pigments)
                    ),
                });
            }
        }
        Ok(pigments)
    }

    /// The name of the mix with these shares, if there is one.
    pub fn name_of(&self, shares: &Shares) -> Option<String> {
        self.0
            .iter()
            .find(|(_, mix)| {
                let mix: Shares = mix.iter().map(|(p, s)| (p.clone(), *s)).collect();
                same(&mix, shares)
            })
            .map(|(name, _)| name.clone())
    }

    /// The names, or none if there are no mixes.
    pub fn names(&self) -> Option<String> {
        (!self.0.is_empty()).then(|| names(&self.0))
    }
}
