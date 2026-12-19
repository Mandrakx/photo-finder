use std::ffi::OsString;
use std::io::{self, Write};

const RECIPE_PREFIX: &str = "io.github.mandrakx.recette.";

pub fn recipe_identifier(args: impl IntoIterator<Item = OsString>) -> io::Result<Option<String>> {
    let mut args = args.into_iter();
    let Some(mode) = args.next() else {
        return Ok(None);
    };
    if mode == "--profil-recette" {
        if let Some(case) = args.next().and_then(|value| value.into_string().ok()) {
            if (1..=48).contains(&case.len())
                && case.as_bytes()[0].is_ascii_alphanumeric()
                && case
                    .bytes()
                    .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
                && args.next().is_none()
            {
                return Ok(Some(format!("{RECIPE_PREFIX}{case}")));
            }
        }
    }
    Err(io::Error::new(
        io::ErrorKind::InvalidInput,
        "Usage : photo-finder.exe [--afficher-profil] [--profil-recette <nom en minuscules, chiffres et tirets>]",
    ))
}

/// Read the default Windows profile without starting the WebView or opening SQLite.
pub fn print_profile(config: &tauri::Config) -> io::Result<()> {
    if config.app.app_directories_override.is_some() {
        return Err(io::Error::other(
            "Cette version redéfinit les dossiers Tauri.",
        ));
    }
    let root = photo_finder::library::local_app_data_dir()?.join(&config.identifier);
    let mut out = io::stdout().lock();
    writeln!(
        out,
        "{}",
        serde_json::json!({
            "identifiant": config.identifier,
            "racine": root,
        })
    )
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ordinary_and_named_recipe_launches() {
        assert_eq!(recipe_identifier([]).unwrap(), None);
        let args = ["--profil-recette", "qualification-01"].map(OsString::from);
        let identifier = recipe_identifier(args.clone()).unwrap();
        assert_eq!(
            identifier.as_deref(),
            Some("io.github.mandrakx.recette.qualification-01")
        );
        assert_eq!(identifier, recipe_identifier(args).unwrap());
    }

    #[test]
    fn invalid_arguments_do_not_fall_back_to_the_ordinary_profile() {
        for args in [
            vec!["--profil-recette"],
            vec!["--profil-recette", "../photofinder"],
            vec!["--profil-recette", "Recette"],
            vec!["--profil-recette", "recette", "extra"],
            vec!["--profll-recette", "recette"],
        ] {
            assert!(recipe_identifier(args.into_iter().map(OsString::from)).is_err());
        }
    }
}
