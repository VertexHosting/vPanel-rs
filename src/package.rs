use crate::{Error, menus::Replacement};
use base64::{Engine, engine::general_purpose::STANDARD};
use reqwest::multipart::{Form, Part};
use std::collections::BTreeMap;

/// A .vbp or .vpt archive, including its filename.
pub struct Upload {
    pub filename: String,
    pub bytes: Vec<u8>,
}

impl Upload {
    pub fn new(filename: impl Into<String>, bytes: impl Into<Vec<u8>>) -> Self {
        Self {
            filename: filename.into(),
            bytes: bytes.into(),
        }
    }

    pub(crate) fn form(self, field: &'static str) -> Form {
        Form::new().part(field, Part::bytes(self.bytes).file_name(self.filename))
    }
}

/// Raw editor files, keyed by their path inside the archive.
pub type PackageFiles = BTreeMap<String, Vec<u8>>;

pub(crate) fn build(files: PackageFiles) -> Result<Form, Error> {
    // The editor reads literal paths from multipart field names. Encoding the
    // slashes would turn a nested script path into an unrecognized field.
    let mut form = Form::new().percent_encode_noop();
    for (path, bytes) in files {
        if path.contains(['"', '\\'])
            || path.chars().any(char::is_control)
            || path.split('/').any(|part| matches!(part, "" | "." | ".."))
        {
            return Err(Error::InvalidPath);
        }
        form = form.part(path, Part::bytes(bytes));
    }
    Ok(form)
}

fn decode(files: BTreeMap<String, String>) -> Result<PackageFiles, Error> {
    files
        .into_iter()
        .map(|(path, encoded)| Ok((path, STANDARD.decode(encoded)?)))
        .collect()
}

impl crate::blueprints::Document {
    /// Convert an opened blueprint to the raw files accepted by the builder.
    pub fn into_files(self) -> Result<PackageFiles, Error> {
        let mut files = decode(self.files)?;
        files.insert("Blueprint.toml".into(), self.manifest.into_bytes());
        Ok(files)
    }
}

impl crate::themes::Document {
    /// Convert an opened theme to the raw files accepted by the builder.
    pub fn into_files(self) -> Result<PackageFiles, Error> {
        let mut files = decode(self.files)?;
        files.insert("manifest.json".into(), serde_json::to_vec(&self.manifest)?);
        files.insert("theme.css".into(), self.css.into_bytes());
        Ok(files)
    }
}

/// Use the reviewed checksum to prevent installing a different revision.
pub enum Source {
    Upload(Upload),
    Stored { id: String, sha256: Option<String> },
}

impl Source {
    pub(crate) fn form(self) -> Form {
        match self {
            Self::Upload(file) => file.form("blueprint"),
            Self::Stored { id, sha256 } => {
                let form = Form::new().text("blueprint_id", id);
                match sha256 {
                    Some(hash) => form.text("blueprint_sha256", hash),
                    None => form,
                }
            }
        }
    }
}

/// Inputs are sent as strings, including booleans and integers.
pub struct Install {
    pub source: Source,
    pub variables: BTreeMap<String, String>,
}

impl Install {
    pub fn new(source: Source) -> Self {
        Self {
            source,
            variables: BTreeMap::new(),
        }
    }

    pub(crate) fn form(self) -> Result<Form, Error> {
        Ok(self
            .source
            .form()
            .text("variables", serde_json::to_string(&self.variables)?))
    }
}

pub(crate) fn with_menus(form: Form, replacement: Option<&Replacement>) -> Result<Form, Error> {
    match replacement {
        Some(input) => Ok(form.text("replace_menus", serde_json::to_string(input)?)),
        None => Ok(form),
    }
}
