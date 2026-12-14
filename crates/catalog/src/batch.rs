use std::collections::BTreeMap;

use crate::annotations::{advance_revision, check_revision, edit_field};
use crate::keywords::PreparedKeywords;
use crate::preferences::apply_preferences;
use crate::{
    AnnotationEditError, CatalogWriter, KeywordListEdit, PreferenceEdits, RatingEdit, TextEdit,
    TextEdits,
};

#[derive(Default)]
pub struct BatchEdits<'a> {
    pub text: TextEdits<'a>,
    pub preferences: PreferenceEdits,
    pub keywords: KeywordListEdit<'a>,
}

/// Aperçu immuable d'une édition. La sélection contient les identifiants de toutes
/// les pages et les révisions observées par le client. Abandonner l'aperçu annule l'édition.
pub struct SelectionEdit<'a> {
    targets: BTreeMap<String, i64>,
    edits: BatchEdits<'a>,
    keywords: PreparedKeywords,
}

impl<'a> SelectionEdit<'a> {
    pub fn prepare(
        targets: BTreeMap<String, i64>,
        edits: BatchEdits<'a>,
    ) -> Result<Self, AnnotationEditError> {
        edits.preferences.validate()?;
        let keywords = PreparedKeywords::new(edits.keywords)?;
        Ok(Self {
            targets,
            edits,
            keywords,
        })
    }

    pub fn photo_count(&self) -> usize {
        self.targets.len()
    }

    /// Noms de champs du catalogue à présenter avant la confirmation.
    pub fn fields(&self) -> Vec<&'static str> {
        [
            ("title", !matches!(self.edits.text.title, TextEdit::Keep)),
            (
                "description",
                !matches!(self.edits.text.description, TextEdit::Keep),
            ),
            (
                "rating",
                !matches!(self.edits.preferences.rating, RatingEdit::Keep),
            ),
            ("favorite", self.edits.preferences.favorite.is_some()),
            (
                "keywords",
                !matches!(self.edits.keywords, KeywordListEdit::Keep),
            ),
        ]
        .into_iter()
        .filter_map(|(name, selected)| selected.then_some(name))
        .collect()
    }

    /// Retourne le nombre de fiches effectivement changées après validation.
    pub fn confirm(self, writer: &mut CatalogWriter) -> Result<usize, AnnotationEditError> {
        writer.write_checked(|catalog| {
            let mut changed_photos = 0;
            for (id, revision) in self.targets {
                check_revision(catalog, &id, revision)?;
                let changes = edit_field(catalog, &id, "title", self.edits.text.title)?
                    + edit_field(catalog, &id, "description", self.edits.text.description)?
                    + apply_preferences(catalog, &id, &self.edits.preferences)?
                    + usize::from(self.keywords.apply(catalog, &id, "keywords")?);
                if changes > 0 {
                    advance_revision(catalog, &id)?;
                    changed_photos += 1;
                }
            }
            Ok(changed_photos)
        })
    }
}
