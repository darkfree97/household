ALTER TABLE receipt_products ADD COLUMN barcode TEXT;
ALTER TABLE receipt_products ADD COLUMN used_count INTEGER NOT NULL DEFAULT 0 CHECK (used_count BETWEEN 0 AND count);

CREATE INDEX IF NOT EXISTS idx_receipt_products_barcode ON receipt_products (barcode);
