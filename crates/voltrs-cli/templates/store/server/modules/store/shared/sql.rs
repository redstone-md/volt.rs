use voltrs::Error;

/// Maps a database error to a 500 and logs the cause; callers never see SQL details.
pub fn db_error(error: sea_orm::DbErr) -> Error {
    voltrs::log::error(&format!("database error: {error}"));
    Error::internal("database error")
}
