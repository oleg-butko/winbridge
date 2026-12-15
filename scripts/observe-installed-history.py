"""Read one SQLite snapshot. Return no task arguments, events or output data."""
import argparse
from contextlib import closing
import hashlib
import json
from pathlib import Path
import sqlite3


def observe(path, through=None):
    digest = hashlib.sha256(b'winbridge-task-history-v1')

    def add(row):
        for value in row:
            data = value if isinstance(value, bytes) else json.dumps(value).encode('ascii')
            digest.update(len(data).to_bytes(8, 'big'))
            digest.update(data)

    # Keep the two queries on the same WAL snapshot. New tasks after the
    # preparation watermark must not hide changes to any earlier task.
    with closing(sqlite3.connect(path.as_uri() + '?mode=ro', uri=True, timeout=10)) as db:
        db.execute('BEGIN')
        if through is None:
            through, = db.execute('SELECT coalesce(max(rowid),0) FROM tasks').fetchone()
        if type(through) is not int or through < 0:
            raise ValueError('Invalid task history watermark')
        tasks = events = chunks = size = 0
        for row in db.execute('''SELECT id,project,key,payload,record,revision
                                 FROM tasks WHERE rowid<=? ORDER BY id''', (through,)):
            record = json.loads(row[4])
            if (record['taskId'] != row[0] or not isinstance(record['events'], list)
                    or record['status'] not in ('succeeded', 'failed', 'cancelled', 'interrupted', 'indeterminate')):
                raise ValueError('Expected a quiescent target with valid task records')
            add(('task', *row))
            tasks += 1
            events += len(record['events'])
            # Use the (task,sequence) index and stream each output chunk.
            for chunk in db.execute("""SELECT task,sequence,stream,offset,bytes
                                      FROM output WHERE task=? ORDER BY sequence""", (row[0],)):
                add(('output', *chunk))
                chunks += 1
                size += len(chunk[4])
    return dict(through=through, tasks=tasks, events=events, chunks=chunks, outputBytes=size,
                sha256=digest.hexdigest())


if __name__ == '__main__':
    parser = argparse.ArgumentParser()
    parser.add_argument('database', type=Path)
    parser.add_argument('--through', type=int)
    args = parser.parse_args()
    print(json.dumps(observe(args.database, args.through)))
