//! The primary config lock serializes this client's settings, backups, receipt,
//! and managed desktop files. Other apps do not take our locks: check again
//! before replacing a file and never roll back over a subsequent external edit.
use super::{conflict, read};
use crate::{error::AppError, safe_fs};
use std::path::{Path, PathBuf};

struct Edit {
    path: PathBuf,
    before: Option<Vec<u8>>,
    after: Option<Vec<u8>>,
    staged: Option<safe_fs::PreparedWrite>,
    committed: bool,
}

#[derive(Default)]
pub(super) struct Files(Vec<Edit>);

impl Files {
    pub fn stage(
        &mut self,
        path: &Path,
        before: Option<Vec<u8>>,
        after: Option<Vec<u8>>,
    ) -> Result<(), AppError> {
        // A key-only Codex switch can leave the TOML unchanged. Still verify
        // the file on commit and after changing Keychain, without rewriting it.
        let staged = if before == after {
            None
        } else {
            safe_fs::check_writable_target(path)?;
            after
                .as_ref()
                .map(|bytes| safe_fs::prepare_write_locked(path, bytes))
                .transpose()?
        };
        self.0.push(Edit {
            path: path.into(),
            before,
            after,
            staged,
            committed: false,
        });
        Ok(())
    }

    pub fn commit(&mut self) -> Result<(), AppError> {
        for edit in &mut self.0 {
            if read(&edit.path)? != edit.before {
                return Err(conflict());
            }
            if edit.before == edit.after {
                continue;
            }
            let result = match edit.staged.take() {
                Some(file) => file.commit(),
                None => safe_fs::remove_file_locked(&edit.path),
            };
            edit.committed = result
                .as_ref()
                .err()
                .is_none_or(|e| e.file_was_committed(&edit.path));
            result?;
        }
        self.verify()
    }

    pub fn verify(&self) -> Result<(), AppError> {
        for edit in &self.0 {
            if read(&edit.path)? != edit.after {
                return Err(conflict());
            }
        }
        Ok(())
    }

    pub fn rollback(&self, primary: AppError, extra: Result<(), AppError>) -> AppError {
        let mut failed = None;
        for edit in self.0.iter().rev().filter(|e| e.committed) {
            let revert = || {
                if read(&edit.path)? != edit.after {
                    return Err(conflict());
                }
                safe_fs::restore_optional_locked(&edit.path, edit.before.as_deref())
            };
            if let Err(error) = revert() {
                failed = Some(Box::new(error));
            }
        }
        if failed.is_none() && extra.is_ok() {
            primary
        } else {
            AppError::Transaction {
                primary: Box::new(primary),
                file_rollback: failed,
                environment_rollback: extra.err().map(Box::new),
            }
        }
    }
}
