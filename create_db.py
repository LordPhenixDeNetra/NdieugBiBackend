import sqlite3
import os

# Create SQLite database
db_path = "ndieug_bi.db"
if os.path.exists(db_path):
    os.remove(db_path)

conn = sqlite3.connect(db_path)
cursor = conn.cursor()

# Read and execute SQL script
with open("setup_db.sql", "r") as f:
    sql_script = f.read()

cursor.executescript(sql_script)
conn.commit()
conn.close()

print(f"Database {db_path} created successfully!")