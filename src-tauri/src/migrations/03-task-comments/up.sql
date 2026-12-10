CREATE TABLE task_comments (
                               id           TEXT PRIMARY KEY,
                               taskid       TEXT NOT NULL,
                               content      TEXT NOT NULL,
                               datecreated  TEXT NOT NULL DEFAULT (CURRENT_TIMESTAMP),
                               FOREIGN KEY (taskid) REFERENCES tasks (id) ON DELETE CASCADE
);

CREATE INDEX idx_task_comments_taskid ON task_comments (taskid, datecreated);