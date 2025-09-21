-- Create products table
CREATE TABLE IF NOT EXISTS products (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    description TEXT,
    price_cents INTEGER NOT NULL,
    stock_quantity INTEGER NOT NULL DEFAULT 0,
    barcode TEXT UNIQUE,
    category TEXT,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL,
    synced BOOLEAN NOT NULL DEFAULT FALSE
);

-- Create carts table
CREATE TABLE IF NOT EXISTS carts (
    id TEXT PRIMARY KEY,
    customer_name TEXT,
    customer_phone TEXT,
    total_cents INTEGER NOT NULL DEFAULT 0,
    status TEXT NOT NULL DEFAULT 'active',
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL,
    synced BOOLEAN NOT NULL DEFAULT FALSE
);

-- Create cart_items table
CREATE TABLE IF NOT EXISTS cart_items (
    id TEXT PRIMARY KEY,
    cart_id TEXT NOT NULL,
    product_id TEXT NOT NULL,
    quantity INTEGER NOT NULL,
    unit_price_cents INTEGER NOT NULL,
    total_price_cents INTEGER NOT NULL,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL,
    synced BOOLEAN NOT NULL DEFAULT FALSE,
    FOREIGN KEY (cart_id) REFERENCES carts(id) ON DELETE CASCADE,
    FOREIGN KEY (product_id) REFERENCES products(id)
);

-- Create invoices table
CREATE TABLE IF NOT EXISTS invoices (
    id TEXT PRIMARY KEY,
    cart_id TEXT NOT NULL,
    invoice_number TEXT UNIQUE NOT NULL,
    customer_name TEXT,
    customer_phone TEXT,
    total_cents INTEGER NOT NULL,
    status TEXT NOT NULL DEFAULT 'pending',
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL,
    synced BOOLEAN NOT NULL DEFAULT FALSE,
    FOREIGN KEY (cart_id) REFERENCES carts(id)
);

-- Create sync_log table
CREATE TABLE IF NOT EXISTS sync_log (
    id TEXT PRIMARY KEY,
    table_name TEXT NOT NULL,
    record_id TEXT NOT NULL,
    action TEXT NOT NULL, -- 'create', 'update', 'delete'
    timestamp TEXT NOT NULL,
    synced BOOLEAN NOT NULL DEFAULT FALSE
);