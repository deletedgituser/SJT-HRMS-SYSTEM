use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AuthenticatedUser {
    pub id: String,
    pub full_name: String,
    pub username: String,
    pub position: Option<String>,
    pub organization: Option<String>,
}

#[derive(Debug, Clone)]
pub struct UserRecord {
    pub id: String,
    pub full_name: String,
    pub username: String,
    pub password_hash: String,
    pub position: Option<String>,
    pub organization: Option<String>,
}

impl From<UserRecord> for AuthenticatedUser {
    fn from(value: UserRecord) -> Self {
        Self { id: value.id, full_name: value.full_name, username: value.username, position: value.position, organization: value.organization }
    }
}
