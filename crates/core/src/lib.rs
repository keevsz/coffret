//! Motor de la bóveda: toda la seguridad vive aquí.
//!
//! No sabe nada de ventanas ni de terminales; ellas lo usan a él.

mod backup;
mod cipher;
mod entry;
mod error;
mod format;
mod generator;
mod kdf;
mod quick_unlock;
mod random;
mod secret;
mod storage;
mod vault;

pub use backup::{BackupInfo, BackupPreview, KEPT_BACKUPS};
pub use backup::{create_backup, delete_old_backups, list_backups, preview_backup, restore_backup};
pub use entry::{Entry, EntryDraft, EntrySummary};
pub use error::VaultError;
pub use generator::{DEFAULT_LENGTH, generate_password};
pub use quick_unlock::{QuickUnlock, new_challenge};
pub use secret::{SecretKey, SecretString};
pub use storage::write_atomic;
pub use vault::{MIN_MASTER_LENGTH, MasterChange, Vault};
