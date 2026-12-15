#!/usr/bin/env python3
import sys
from datetime import datetime, timezone
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
MIGRATIONS = ROOT / "crates" / "database" / "migrations"


def main() -> None:
    if len(sys.argv) != 2:
        raise SystemExit("usage: new_migration.py <name>")

    name = "_".join(sys.argv[1].lower().replace("-", " ").split())
    if not name or any(c not in "abcdefghijklmnopqrstuvwxyz0123456789_" for c in name):
        raise SystemExit("migration name must contain only letters, digits, and underscores")

    timestamp = datetime.now(timezone.utc).strftime("%Y%m%d%H%M%S")
    MIGRATIONS.mkdir(parents=True, exist_ok=True)
    path = MIGRATIONS / f"{timestamp}_{name}.sql"
    path.touch(exist_ok=False)
    print(path.relative_to(ROOT))


if __name__ == "__main__":
    main()
