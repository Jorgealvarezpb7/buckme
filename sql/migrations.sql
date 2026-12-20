CREATE TABLE IF NOT EXISTS users (
    id TEXT NOT NULL PRIMARY KEY,
    name TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS accounts (
    id TEXT NOT NULL PRIMARY KEY,
    balance REAL NOT NULL DEFAULT 0.0,
    goal TEXT,
    type TEXT NOT NULL,
    user_id TEXT NOT NULL,
    FOREIGN KEY(user_id) REFERENCES users(id)
);

CREATE TABLE IF NOT EXISTS transactions (
    id TEXT NOT NULL PRIMARY KEY,
    amount REAl NOT NULL,
    description TEXT,
    effective_at INTEGER NOT NULL,
    sender_acc_id TEXT NOT NULL,
    recipient_acc_id TEXT NOT NULL,
    FOREIGN KEY(sender_acc_id) REFERENCES accounts(id),
    FOREIGN KEY(recipient_acc_id) REFERENCES accounts(id)
);

INSERT OR IGNORE INTO users (id, name) VALUES
    ('01JEQ8K2V3M4N5P6Q7R8S9T0VW', 'Jason Duval'),
    ('01JEQ8K2V3X7Y8Z9A0B1C2D3E4', 'Lucia Caminos');

INSERT OR IGNORE INTO accounts (id, goal, type, user_id) VALUES
    ('01M9KD23TRWSVF2HBTQ8PCERTQ', 'buckin-broke', 'savings','01JEQ8K2V3M4N5P6Q7R8S9T0VW'),
    ('01M9KD2FRDZZTMXN13F63AHHZR', NULL, 'checking','01JEQ8K2V3M4N5P6Q7R8S9T0VW'),
    ('01M9KD2NVPCGEP4140ZS9F74S4', 'buckin-broke', 'savings','01JEQ8K2V3X7Y8Z9A0B1C2D3E4'),
    ('01M9KD2WK9J2EWPCRW8H8PE2PK', NULL, 'checking','01JEQ8K2V3X7Y8Z9A0B1C2D3E4');
