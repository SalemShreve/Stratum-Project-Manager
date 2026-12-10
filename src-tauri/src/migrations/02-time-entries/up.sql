CREATE TABLE time_entries (
                              id          TEXT PRIMARY KEY,
                              taskid      TEXT NOT NULL,
                              entrydate   TEXT NOT NULL DEFAULT (CURRENT_TIMESTAMP),
                              type        TEXT NOT NULL CHECK (type IN ('submission', 'edit')),
                              timebefore  INTEGER NOT NULL,
                              timeafter   INTEGER NOT NULL,
                              location    TEXT,
                              FOREIGN KEY (taskid) REFERENCES tasks (id) ON DELETE CASCADE
);

CREATE INDEX idx_time_entries_taskid ON time_entries (taskid);