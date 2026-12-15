use std::fmt;
use std::io::{self, Write};

use rusqlite::OptionalExtension;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use source_access::{create_output, WritableRoot};

use crate::CatalogReader;

#[derive(Clone, Copy, Debug)]
pub enum AnnotationFormat {
    Json,
    Csv,
    Xmp,
}

#[derive(Debug)]
pub struct AnnotationExport {
    pub filename: String,
    pub omitted_fields: Vec<String>,
}

#[derive(Debug)]
pub enum AnnotationExportError {
    UnknownPhoto,
    UnsafeDestination,
    Catalog(rusqlite::Error),
    InvalidAnnotation(serde_json::Error),
    Io(io::Error),
}

impl fmt::Display for AnnotationExportError {
    fn fmt(&self, output: &mut fmt::Formatter<'_>) -> fmt::Result {
        output.write_str(match self {
            Self::UnknownPhoto => "La fiche à exporter est introuvable.",
            Self::UnsafeDestination => {
                "La destination d’export n’est pas sûre ou le fichier existe."
            }
            Self::Catalog(_) => "Le catalogue n’a pas pu être lu.",
            Self::InvalidAnnotation(_) => "Une annotation est illisible.",
            Self::Io(_) => "L’export a échoué.",
        })
    }
}

impl std::error::Error for AnnotationExportError {}

struct ExportField {
    provenance: String,
    name: String,
    content: Value,
}

impl CatalogReader {
    /// Écrit un fichier distinct et complet par fiche et format dans la destination validée.
    pub fn export_annotations(
        &mut self,
        photo_id: &str,
        format: AnnotationFormat,
        destination: &WritableRoot<'_>,
    ) -> Result<AnnotationExport, AnnotationExportError> {
        let snapshot = self
            .snapshot(|connection| {
                let revision: Option<i64> = connection
                    .query_row(
                        "SELECT annotation_revision FROM main.visible_photos WHERE photo_id=?1",
                        [photo_id],
                        |row| row.get(0),
                    )
                    .optional()?;
                let Some(revision) = revision else {
                    return Ok(None);
                };
                let mut query =
                    connection.prepare(include_str!("statements/export_annotations.sql"))?;
                let fields = query
                    .query_map([photo_id], |row| {
                        Ok((
                            row.get::<_, String>(0)?,
                            row.get::<_, String>(1)?,
                            row.get::<_, String>(2)?,
                        ))
                    })?
                    .collect::<rusqlite::Result<Vec<_>>>()?;
                Ok(Some((revision, fields)))
            })
            .map_err(AnnotationExportError::Catalog)?;
        let (revision, fields) = snapshot.ok_or(AnnotationExportError::UnknownPhoto)?;
        let fields = fields
            .into_iter()
            .map(|(provenance, name, text)| {
                let content = serde_json::from_str(&text)
                    .map_err(AnnotationExportError::InvalidAnnotation)?;
                Ok(ExportField {
                    provenance,
                    name,
                    content,
                })
            })
            .collect::<Result<Vec<_>, _>>()?;
        let mut omitted_fields = Vec::new();
        let (extension, data) = match format {
            AnnotationFormat::Json => {
                let annotations: Vec<_> = fields.iter().map(|field| json!({
                    "field": field.name, "provenance": field.provenance, "value": field.content,
                })).collect();
                let document = json!({
                    "version": 1, "photo_id": photo_id, "annotation_revision": revision,
                    "annotations": annotations,
                });
                (
                    "json",
                    serde_json::to_string_pretty(&document)
                        .map_err(AnnotationExportError::InvalidAnnotation)?,
                )
            }
            AnnotationFormat::Csv => ("csv", csv(photo_id, revision, &fields)),
            AnnotationFormat::Xmp => ("xmp", xmp(&fields, &mut omitted_fields)),
        };
        let filename = format!(
            "annotations-{:x}.{extension}",
            Sha256::digest(photo_id.as_bytes())
        );
        let mut output = create_output(destination, &filename)
            .map_err(|_| AnnotationExportError::UnsafeDestination)?;
        output
            .write_all(data.as_bytes())
            .and_then(|_| output.sync_all())
            .map_err(AnnotationExportError::Io)?;
        Ok(AnnotationExport {
            filename,
            omitted_fields,
        })
    }
}

fn csv(photo_id: &str, revision: i64, fields: &[ExportField]) -> String {
    fn cell(value: &str) -> String {
        format!("\"{}\"", value.replace('"', "\"\""))
    }

    let mut output = String::from("photo_id,annotation_revision,field,provenance,value\r\n");
    for field in fields {
        let value = match &field.content {
            Value::String(value) => value.clone(),
            value => value.to_string(),
        };
        output.push_str(&format!(
            "{},{revision},{},{},{}\r\n",
            cell(photo_id),
            cell(&field.name),
            cell(&field.provenance),
            cell(&value)
        ));
    }
    output
}

fn xmp(fields: &[ExportField], omitted: &mut Vec<String>) -> String {
    let mut xml = String::from(concat!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n",
        "<x:xmpmeta xmlns:x=\"adobe:ns:meta/\">",
        "<rdf:RDF xmlns:rdf=\"http://www.w3.org/1999/02/22-rdf-syntax-ns#\">",
        "<rdf:Description rdf:about=\"\" xmlns:dc=\"http://purl.org/dc/elements/1.1/\" ",
        "xmlns:xmp=\"http://ns.adobe.com/xap/1.0/\" xmlns:photoshop=\"http://ns.adobe.com/photoshop/1.0/\">",
    ));
    for field in fields {
        let value = &field.content;
        let rendered = if field.provenance == "manual" {
            match field.name.as_str() {
                "title" | "description" => value.as_str().and_then(xml_text).map(|value| {
                    let name = &field.name;
                    format!("<dc:{name}><rdf:Alt><rdf:li xml:lang=\"x-default\">{value}</rdf:li></rdf:Alt></dc:{name}>")
                }),
                "captured_at" => value.as_str().and_then(xml_text).map(|value| {
                    format!("<photoshop:DateCreated>{value}</photoshop:DateCreated>")
                }),
                "rating" => value.as_u64().filter(|value| *value <= 5).map(|value| format!("<xmp:Rating>{value}</xmp:Rating>")),
                "keywords" => value.as_array().and_then(|terms| {
                    let terms: Option<Vec<_>> = terms.iter().map(|term| {
                        term.as_str().and_then(xml_text).map(|text| format!("<rdf:li>{text}</rdf:li>"))
                    }).collect();
                    terms.map(|terms| format!("<dc:subject><rdf:Bag>{}</rdf:Bag></dc:subject>", terms.join("")))
                }),
                _ => None,
            }
        } else {
            None
        };
        match rendered {
            Some(element) => xml.push_str(&element),
            None => omitted.push(format!("{}.{}", field.provenance, field.name)),
        }
    }
    omitted.sort();
    omitted.dedup();
    xml.push_str("</rdf:Description></rdf:RDF></x:xmpmeta>\n");
    xml
}

fn xml_text(text: &str) -> Option<String> {
    let mut escaped = String::with_capacity(text.len());
    for character in text.chars() {
        match character {
            '&' => escaped.push_str("&amp;"),
            '<' => escaped.push_str("&lt;"),
            '>' => escaped.push_str("&gt;"),
            '\r' => escaped.push_str("&#13;"),
            '\t'
            | '\n'
            | '\u{20}'..='\u{d7ff}'
            | '\u{e000}'..='\u{fffd}'
            | '\u{10000}'..='\u{10ffff}' => escaped.push(character),
            _ => return None,
        }
    }
    Some(escaped)
}
