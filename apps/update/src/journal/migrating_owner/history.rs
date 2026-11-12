//! Exact pre-effect SQL data/DDL, independent of physical pages and row order.
//! Kept only by the original in-memory opening; a hash is not a native permit.
use super::*;
use rusqlite::types::ValueRef;
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
struct Object {
    name: String,
    kind: String,
    table: String,
    sql: Option<String>,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
struct Table {
    columns: Vec<String>,
    rows: u64,
    sha256: String,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub(super) struct History {
    application_id: i64,
    objects: BTreeMap<String, Object>,
    tables: BTreeMap<String, Table>,
}
fn quoted(name: &str) -> String {
    format!("\"{}\"", name.replace('"', "\"\""))
}
fn bytes(hash: &mut Sha256, tag: u8, value: &[u8]) {
    hash.update([tag]);
    hash.update((value.len() as u64).to_le_bytes());
    hash.update(value);
}
fn table(c: &Connection, name: &str) -> Result<Table> {
    let mut query = c
        .prepare(&format!("SELECT * FROM {}", quoted(name)))
        .map_err(storage)?;
    let columns: Vec<String> = query
        .column_names()
        .into_iter()
        .map(str::to_owned)
        .collect();
    let mut multiplicities: BTreeMap<[u8; 32], u64> = BTreeMap::new();
    let mut rows = query.query([]).map_err(storage)?;
    let mut count = 0u64;
    while let Some(row) = rows.next().map_err(storage)? {
        let mut hash = Sha256::new();
        hash.update(b"winbridge.opening.sql-row.v1\n");
        for (i, column) in columns.iter().enumerate() {
            // Only these TWO fields may change in the supported25/26/27 opener.
            // Its own exact before/expected UUID/epoch are checked separately.
            if name == "installation" && matches!(column.as_str(), "owner" | "epoch") {
                bytes(&mut hash, b'o', column.as_bytes());
                continue;
            }
            match row.get_ref(i).map_err(storage)? {
                ValueRef::Null => bytes(&mut hash, b'n', &[]),
                ValueRef::Integer(v) => bytes(&mut hash, b'i', &v.to_le_bytes()),
                ValueRef::Real(v) => bytes(&mut hash, b'r', &v.to_bits().to_le_bytes()),
                ValueRef::Text(v) => bytes(&mut hash, b't', v),
                ValueRef::Blob(v) => bytes(&mut hash, b'b', v),
            }
        }
        let digest: [u8; 32] = hash.finalize().into();
        let n = multiplicities.entry(digest).or_default();
        *n = n
            .checked_add(1)
            .ok_or_else(|| storage("Opening row multiplicity exhausted"))?;
        count = count
            .checked_add(1)
            .ok_or_else(|| storage("Opening row count exhausted"))?;
    }
    let mut hash = Sha256::new();
    hash.update(b"winbridge.opening.sql-table.v1\n");
    for (row, n) in multiplicities {
        hash.update(row);
        hash.update(n.to_le_bytes());
    }
    Ok(Table {
        columns,
        rows: count,
        sha256: format!("{:x}", hash.finalize()),
    })
}
impl History {
    /// Caller holds its original OS lease and a read/write transaction on this
    /// physical DB. Include indexes/triggers and sqlite_sequence when present.
    pub(super) fn capture(c: &Connection) -> Result<Self> {
        let application_id = c
            .query_row("PRAGMA application_id", [], |r| r.get(0))
            .map_err(storage)?;
        let mut q = c
            .prepare("SELECT name,type,tbl_name,sql FROM sqlite_master ORDER BY name")
            .map_err(storage)?;
        let objects = q
            .query_map([], |r| {
                let object = Object {
                    name: r.get(0)?,
                    kind: r.get(1)?,
                    table: r.get(2)?,
                    sql: r.get(3)?,
                };
                // Trigger names have a different namespace from table/index names.
                Ok((format!("{}:{}", object.kind, object.name), object))
            })
            .map_err(storage)?
            .collect::<std::result::Result<BTreeMap<_, _>, _>>()
            .map_err(storage)?;
        let mut tables = BTreeMap::new();
        for object in objects.values() {
            if object.kind == "table" {
                tables.insert(object.name.clone(), table(c, &object.name)?);
            }
        }
        Ok(Self {
            application_id,
            objects,
            tables,
        })
    }
    /// Use the actual schema26 DDL implementation on an isolated memory DB.
    /// No SQL is issued to the retained original writer by this projection.
    fn migrated26(&self) -> Result<Self> {
        let c = Connection::open_in_memory().map_err(storage)?;
        bridge_admission::migrate(&c)?;
        self.with_additions(&c)
    }
    fn migrated27(&self) -> Result<Self> {
        let c = Connection::open_in_memory().map_err(storage)?;
        desktop_exit::migrate(&c)?;
        self.with_additions(&c)
    }
    fn with_additions(&self, c: &Connection) -> Result<Self> {
        let additions = Self::capture(c)?;
        let mut result = self.clone();
        for (name, object) in additions.objects {
            if result.objects.insert(name, object).is_some() {
                return Err(storage(
                    "Original schema already contains migration objects",
                ));
            }
        }
        for (name, value) in additions.tables {
            if result.tables.insert(name, value).is_some() {
                return Err(storage("Original schema already contains migration tables"));
            }
        }
        Ok(result)
    }
    pub(super) fn require(&self, c: &Connection, from: u32, to: u32) -> Result<String> {
        let expected = match (from, to) {
            (25, 26) => self.migrated26()?,
            (25, 27) => self.migrated26()?.migrated27()?,
            (26, 27) => self.migrated27()?,
            (25, 25) | (26, 26) | (27, 27) => self.clone(),
            _ => {
                return Err(storage(
                    "Original pre-effect proof only supports exact schema25/26/27 projections",
                ))
            }
        };
        let actual = Self::capture(c)?;
        if actual != expected {
            return Err(storage(
                "Original opening SQL history/DDL changed; retain writer and lease",
            ));
        }
        actual.sha256()
    }
    pub(super) fn sha256(&self) -> Result<String> {
        let mut hash = Sha256::new();
        hash.update(b"winbridge.opening.sql-history.v1\n");
        hash.update(serde_json::to_vec(self).map_err(storage)?);
        Ok(format!("{:x}", hash.finalize()))
    }
}

#[cfg(test)]
mod desktop_schema_tests {
    use super::*;
    #[test]
    fn schema27_projection_preserves_all_old_data_and_accepts_only_exact_new_ddl() {
        let c = Connection::open_in_memory().unwrap();
        c.execute_batch("PRAGMA application_id=1463965008;PRAGMA user_version=26;CREATE TABLE installation(owner TEXT,epoch INTEGER,scope TEXT);INSERT INTO installation VALUES('old',1,'fixed');CREATE TABLE updates(id TEXT PRIMARY KEY,record TEXT);INSERT INTO updates VALUES('original','unchanged');").unwrap();
        let before = History::capture(&c).unwrap();
        desktop_exit::migrate(&c).unwrap();
        c.execute("UPDATE installation SET owner='new',epoch=2", [])
            .unwrap();
        before.require(&c, 26, 27).unwrap();
        c.execute("UPDATE updates SET record='changed'", [])
            .unwrap();
        assert!(before.require(&c, 26, 27).is_err());
        c.execute("UPDATE updates SET record='unchanged'", [])
            .unwrap();
        before.require(&c, 26, 27).unwrap();
        c.execute_batch("CREATE TABLE unexpected(value TEXT);")
            .unwrap();
        assert!(before.require(&c, 26, 27).is_err());
    }
}
