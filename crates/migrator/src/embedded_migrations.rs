use std::fmt::Display;

use crate::errors::RunMigrationsError;
use crate::file_based_migrations::{HormeMigrationName, TomlMetadataWrapper};
use crate::MigrationError;
use horme::Database;
use horme::migration::{Migration, MigrationName, MigrationSource, MigrationVersion, Result};

/// A migration source that embeds migrator into the final binary
///
/// This source can be created via the [`embed_migrations!`](crate::embed_migrations!)
/// at compile time.
#[allow(missing_copy_implementations)]
pub struct EmbeddedMigrations {
    migrator: &'static [EmbeddedMigration],
}

impl EmbeddedMigrations {
    #[doc(hidden)]
    pub const fn new(migrator: &'static [EmbeddedMigration]) -> Self {
        Self { migrator }
    }
}

impl<DB: sqlx::Database> MigrationSource<DB> for EmbeddedMigrations {
    fn migrator(&self) -> Result<Vec<Box<dyn Migration<DB>>>> {
        Ok(self
            .migrator
            .iter()
            .map(|m| Box::new(m) as Box<dyn Migration<DB>>)
            .collect())
    }
}

#[doc(hidden)]
pub struct EmbeddedMigration {
    up: &'static str,
    down: Option<&'static str>,
    name: EmbeddedName,
    metadata: TomlMetadataWrapper,
}

impl EmbeddedMigration {
    #[doc(hidden)]
    pub const fn new(
        up: &'static str,
        down: Option<&'static str>,
        name: EmbeddedName,
        metadata: TomlMetadataWrapper,
    ) -> Self {
        Self {
            up,
            down,
            name,
            metadata,
        }
    }
}

#[derive(Clone, Copy)]
#[doc(hidden)]
pub struct EmbeddedName {
    name: &'static str,
}

impl EmbeddedName {
    #[doc(hidden)]
    pub const fn new(name: &'static str) -> Self {
        Self { name }
    }
}

impl MigrationName for EmbeddedName {
    fn version(&self) -> MigrationVersion {
        migrations_internals::version_from_string(self.name)
            .expect(
                "This name contains a valid version. We checked this at compile time by our macro",
            )
            .into()
    }
}

impl Display for EmbeddedName {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.name)
    }
}

impl<'a, DB: sqlx::Database> Migration<DB> for &'a EmbeddedMigration {
    async fn run<'c, E>(&self, db: E) -> Result<()>
    where
        E: Executor<'c, Database = DB>,
    {
        Ok(db.execute(self.up).map_err(|e| {
            let name = HormeMigrationName::from_name(self.name.name)
                .expect("We have a valid name here, we checked this in `embed_migration!`");
            RunMigrationsError::QueryError(name, e)
        })?)
    }

    async fn revert<'c, E>(&self, db: E) -> Result<()>
    where
        E: Executor<'c, Database = DB>,
    {
        match self.down {
            Some(down) => Ok(db.execute(down).map_err(|e| {
                let name = HormeMigrationName::from_name(self.name.name)
                    .expect("We have a valid name here, we checked this in `embed_migration!`");
                RunMigrationsError::QueryError(name, e)
            })?),
            None => Err(MigrationError::NoMigrationRevertFile.into()),
        }
    }

    fn metadata(&self) -> &dyn horme::migration::MigrationMetadata {
        &self.metadata as &dyn horme::migration::MigrationMetadata
    }

    fn name(&self) -> &dyn MigrationName {
        &self.name
    }
}
