-- Draft 08 Initial Migration for SQLite (Local Memory)

-- 1. Agent Sessions
CREATE TABLE agent_sessions (
    id TEXT PRIMARY KEY,
    agent_type TEXT NOT NULL,
    started_at DATETIME NOT NULL,
    ended_at DATETIME,
    context JSON
);

-- 2. Context Storage with FTS5 (External Content)
-- Actual data table
CREATE TABLE context_entries (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    agent_id TEXT NOT NULL,
    project_id TEXT NOT NULL,
    topic TEXT,
    content TEXT,
    created_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP
);

-- FTS5 virtual table for fast searching
CREATE VIRTUAL TABLE context_cache USING fts5(
    agent_id,
    topic,
    content,
    content=context_entries,
    content_rowid=id,
    tokenize='porter unicode61'
);

-- Triggers to keep FTS5 index in sync
CREATE TRIGGER context_entries_ai AFTER INSERT ON context_entries BEGIN
    INSERT INTO context_cache(rowid, agent_id, topic, content)
    VALUES (new.id, new.agent_id, new.topic, new.content);
END;

CREATE TRIGGER context_entries_ad AFTER DELETE ON context_entries BEGIN
    INSERT INTO context_cache(context_cache, rowid, agent_id, topic, content)
    VALUES ('delete', old.id, old.agent_id, old.topic, old.content);
END;

CREATE TRIGGER context_entries_au AFTER UPDATE ON context_entries BEGIN
    INSERT INTO context_cache(context_cache, rowid, agent_id, topic, content)
    VALUES ('delete', old.id, old.agent_id, old.topic, old.content);
    INSERT INTO context_cache(rowid, agent_id, topic, content)
    VALUES (new.id, new.agent_id, new.topic, new.content);
END;

-- 3. Task Results
CREATE TABLE task_results (
    id TEXT PRIMARY KEY,
    task_id TEXT NOT NULL,
    result TEXT,
    created_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP
);
CREATE INDEX idx_task_results_task_id ON task_results(task_id);

-- 4. Sync Metadata
CREATE TABLE sync_metadata (
    table_name TEXT PRIMARY KEY,
    last_synced_at DATETIME NOT NULL,
    last_record_id TEXT
);
