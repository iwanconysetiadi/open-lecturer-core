#!/usr/bin/env python3
"""Suggest matching Dira diagram templates from the local catalog."""

import argparse
import json
import re
from pathlib import Path


def tokens(text: str) -> set[str]:
    return {token for token in re.findall(r"[a-z0-9]+", text.lower()) if len(token) > 1}


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--query", required=True, help="Diagram goal or subject")
    parser.add_argument("--limit", type=int, default=5, help="Maximum suggestions (default: 5)")
    args = parser.parse_args()
    if args.limit < 1:
        parser.error("--limit must be positive")

    skill_root = Path(__file__).resolve().parents[1]
    catalog = skill_root / "assets" / "templates" / "template-catalog.json"
    items = json.loads(catalog.read_text(encoding="utf-8"))
    query = args.query.lower()
    query_tokens = tokens(args.query)
    scored = []

    for item in items:
        title = item["title"].lower()
        keywords = [word.lower() for word in item["keywords"]]
        score = sum(4 for keyword in keywords if keyword in query)
        score += len(query_tokens & tokens(title)) * 2
        score += len(query_tokens & set().union(*(tokens(word) for word in keywords)))
        if score:
            scored.append((score, item["title"].lower(), item))

    for score, _, item in sorted(scored, key=lambda row: (-row[0], row[1]))[: args.limit]:
        print(f"{item['id']}\t{item['title']}\tscore={score}\t{item['path']}")

    if not scored:
        print("No strong catalog match; inspect the catalog and choose manually.")


if __name__ == "__main__":
    main()
