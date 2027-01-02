#!/usr/bin/env python3
"""Check that the built-in registry packs cover the releases each edition has out.

Every release since the first row of an edition's `data_versions.json` needs a row there, and the
pack's `latest` has to be the edition's newest release. Java's releases are read from Mojang's
version manifest, and Bedrock's from the `version.json` of Mojang's sample packs.

Standard library only: it runs on a bare `ubuntu-latest` runner.
"""

from __future__ import annotations

import json
import sys
from dataclasses import dataclass
from datetime import datetime

from extract_registry import PACKS
from minecraft_load import MANIFEST_URL, Refused, fetch_json

BEDROCK_VERSIONS_URL = (
    "https://raw.githubusercontent.com/Mojang/bedrock-samples/main/version.json"
)


@dataclass(frozen=True)
class Releases:
    """An edition's releases: the newest, and the ISO date each came out."""

    newest: str
    released: dict[str, str]


def java_releases(manifest: dict) -> Releases:
    """Java's releases in Mojang's version manifest, which lists snapshots beside them."""
    released = {
        version["id"]: version["releaseTime"][:10]
        for version in manifest["versions"]
        if version["type"] == "release"
    }
    return Releases(manifest["latest"]["release"], released)


def bedrock_releases(listing: dict) -> Releases:
    """Bedrock's releases in the sample packs' `version.json`, whose fourth number is a build."""

    def release(build: str) -> str:
        return ".".join(build.split(".")[:3])

    released = {
        release(build): datetime.strptime(entry["date"], "%d-%m-%Y").date().isoformat()
        for build, entry in listing.items()
        if build != "latest"
    }
    return Releases(release(listing["latest"]["version"]), released)


def gaps(edition: str, table: dict, releases: Releases) -> list[str]:
    """What `table`, the edition's `data_versions.json`, lacks of `releases`, oldest first."""
    rows = {row["mc_version"] for row in table["versions"]}
    first = table["versions"][0]["released"]
    found = [
        f"{edition} {version}, released {date}, has no row in `{edition}/data_versions.json`"
        for version, date in sorted(releases.released.items(), key=lambda item: item[1])
        if date >= first and version not in rows
    ]
    if table["latest"] != releases.newest:
        found.append(
            f"{edition} {releases.newest} is the newest release, and the pack's `latest` is "
            f"{table['latest']}"
        )
    return found


def main() -> int:
    """0 when both packs cover their edition's releases; 1 on a gap or a refusal."""
    try:
        current = {
            "java": java_releases(fetch_json(MANIFEST_URL)),
            "bedrock": bedrock_releases(fetch_json(BEDROCK_VERSIONS_URL)),
        }
    except Refused as refusal:
        print(f"error: {refusal}", file=sys.stderr)
        return 1
    found = []
    for edition, releases in current.items():
        table = json.loads((PACKS / edition / "data_versions.json").read_text(encoding="utf-8"))
        found += gaps(edition, table, releases)
    if found:
        print(
            "The registry packs do not cover the current releases. Add what is missing as "
            '`development.md` "The registry tables" says:',
            file=sys.stderr,
        )
        for gap in found:
            print(f"- {gap}", file=sys.stderr)
        return 1
    newest = " and ".join(f"{edition} {releases.newest}" for edition, releases in current.items())
    print(f"The registry packs cover the current releases, {newest}.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
