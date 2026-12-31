"""Compare four idle reads on synthetic data. No installed journal is opened."""

import ctypes
import os
import sqlite3
from contextlib import closing
from pathlib import Path
from tempfile import TemporaryDirectory


def read_bytes():
    counters = (ctypes.c_ulonglong * 6)()
    if not get_io(ctypes.c_void_p(-1), ctypes.byref(counters)):
        raise ctypes.WinError(ctypes.get_last_error())
    return counters[3]


def measure(db, indexed):
    live = "state!='released'"
    hint = "INDEXED BY resource_live_state_scope" if indexed else ""
    uncertain = (live + " AND " if indexed else "") + "state='uncertain'"
    count = "SELECT count(*) FROM resource_leases WHERE "
    queries = [
        f"SELECT * FROM resource_leases {hint} WHERE {live} ORDER BY rowid",
        count + live + " AND (scope='project_mutation' OR state='uncertain')",
        count + uncertain,
        count + uncertain,
    ]
    for query in queries:
        for row in db.execute("EXPLAIN QUERY PLAN " + query):
            print(" ", row[3])
            if indexed and "resource_leases" in row[3] and "resource_live_state_scope" not in row[3]:
                raise RuntimeError("Unexpected scan of lease history")
    for i in range(4):
        before = read_bytes()
        rows = [db.execute(q).fetchall() for q in queries]
        delta = read_bytes() - before
        if rows != [[], [(0,)], [(0,)], [(0,)]]:
            raise RuntimeError("Unexpected lease query results")
        print(" warmup" if not i else f" pass {i}", "Read Bytes Delta =", delta)


def run(db):
    db.executescript("""
        PRAGMA page_size=4096;
        PRAGMA cache_size=-2000;
        PRAGMA mmap_size=0;
        CREATE TABLE resource_leases(state TEXT, scope TEXT, payload BLOB);
        WITH RECURSIVE n(i) AS (VALUES(1) UNION ALL SELECT i+1 FROM n WHERE i<8725)
        INSERT INTO resource_leases SELECT 'released','project_mutation',zeroblob(540) FROM n;
    """)
    print("SQLite", sqlite3.sqlite_version, "before index")
    measure(db, False)
    db.execute("CREATE INDEX resource_live_state_scope ON resource_leases(state,scope) "
               "WHERE state!='released'")
    print("After index and query changes")
    measure(db, True)


if __name__ == "__main__":
    if os.name != "nt":
        raise SystemExit("Requires Windows GetProcessIoCounters")
    get_io = ctypes.WinDLL("kernel32", use_last_error=True).GetProcessIoCounters
    with TemporaryDirectory(prefix="winbridge-lease-") as directory:
        with closing(sqlite3.connect(Path(directory) / "synthetic.sqlite")) as connection:
            run(connection)
