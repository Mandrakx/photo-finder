use rusqlite::hooks::{AuthAction, AuthContext, Authorization};
use rusqlite::Connection;

pub(crate) fn catalog_statements<T>(connection: &Connection, run: impl FnOnce() -> T) -> T {
    struct AuthorizationScope<'a>(&'a Connection);

    impl Drop for AuthorizationScope<'_> {
        fn drop(&mut self) {
            self.0
                .authorizer(None::<fn(AuthContext<'_>) -> Authorization>);
        }
    }

    connection.authorizer(Some(authorize_statement));
    let _scope = AuthorizationScope(connection);
    run()
}

fn authorize_statement(context: AuthContext<'_>) -> Authorization {
    match context.action {
        // FTS5 vérifie la version des données lorsqu’il ouvre son index.
        AuthAction::Pragma {
            pragma_name: "data_version",
            pragma_value: None,
        } => Authorization::Allow,
        // SQLite vérifie les contraintes existantes lors d’un ajout de colonne.
        AuthAction::Pragma {
            pragma_name: "quick_check",
            pragma_value: Some("photo_annotation_text" | "background_jobs" | "hidden_face_regions"),
        } => Authorization::Allow,
        AuthAction::Attach { .. }
        | AuthAction::Detach { .. }
        | AuthAction::Pragma { .. }
        | AuthAction::Savepoint { .. }
        | AuthAction::Transaction { .. }
        | AuthAction::Unknown { .. } => Authorization::Deny,
        _ => Authorization::Allow,
    }
}
