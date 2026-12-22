//! Motor de la bóveda: toda la seguridad vive aquí.
//!
//! No sabe nada de ventanas ni de terminales; ellas lo usan a él.

mod backup;
mod cipher;
mod entry;
mod error;
mod format;
mod generator;
mod import;
mod kdf;
mod quick_unlock;
mod random;
mod review;
mod secret;
mod storage;
mod vault;

pub use backup::{BackupInfo, BackupPreview, KEPT_BACKUPS, KEPT_DAYS};
pub use backup::{
    create_backup, delete_stale_asides, list_backups, list_stale_asides, preview_backup,
    replace_backups, restore_backup, vault_id,
};
pub use entry::{Entry, EntryDraft, EntrySummary};
pub use error::VaultError;
pub use generator::{DEFAULT_LENGTH, generate_password};
pub use import::{PasswordList, read_password_list};
pub use quick_unlock::{QuickUnlock, new_challenge};
pub use review::{PasswordIssue, Weakness};
pub use secret::{SecretKey, SecretString};
pub use storage::write_atomic;
pub use vault::{MIN_MASTER_LENGTH, MasterChange, Vault};
