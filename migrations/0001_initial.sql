CREATE TABLE IF NOT EXISTS products
(
    id   INTEGER PRIMARY KEY AUTOINCREMENT,
    name TEXT NOT NULL COLLATE NOCASE UNIQUE
);

CREATE TABLE IF NOT EXISTS recipe
(
    id           INTEGER PRIMARY KEY AUTOINCREMENT,
    name         TEXT NOT NULL COLLATE NOCASE UNIQUE,
    prescription TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS recipe_products
(
    recipe_id  INTEGER NOT NULL,
    product_id INTEGER NOT NULL,
    FOREIGN KEY (recipe_id) REFERENCES recipe (id),
    FOREIGN KEY (product_id) REFERENCES products (id),
    PRIMARY KEY (recipe_id, product_id)
);

CREATE TABLE IF NOT EXISTS receipt
(
    id         INTEGER PRIMARY KEY AUTOINCREMENT,
    created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now'))
);

CREATE TABLE IF NOT EXISTS receipt_products
(
    id         INTEGER PRIMARY KEY AUTOINCREMENT,
    product_id INTEGER NOT NULL,
    receipt_id INTEGER NOT NULL,
    count      INTEGER NOT NULL DEFAULT 1,
    price      REAL,
    expires    TEXT,
    FOREIGN KEY (product_id) REFERENCES products (id),
    FOREIGN KEY (receipt_id) REFERENCES receipt (id)
)