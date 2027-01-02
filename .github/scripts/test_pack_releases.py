"""Tests for pack_releases.py, run as `python3 -m unittest discover -s .github/scripts`."""

from __future__ import annotations

import contextlib
import io
import json
import shutil
import tempfile
import unittest
from pathlib import Path
from unittest import mock

import pack_releases
from minecraft_load import MANIFEST_URL, Refused

MANIFEST = {
    "latest": {"release": "26.4", "snapshot": "26.5-snapshot-1"},
    "versions": [
        {
            "id": "26.5-snapshot-1",
            "type": "snapshot",
            "releaseTime": "2026-12-15T10:00:00+00:00",
        },
        {"id": "26.4", "type": "release", "releaseTime": "2026-12-08T09:55:40+00:00"},
        {"id": "26.3", "type": "release", "releaseTime": "2026-09-15T11:23:02+00:00"},
        {"id": "26.2", "type": "release", "releaseTime": "2026-06-16T12:03:33+00:00"},
    ],
}

LISTING = {
    "latest": {"version": "1.26.70.3", "date": "08-12-2026"},
    "1.26.70.3": {"version": "1.26.70.3", "date": "08-12-2026"},
    "1.19.30": {"version": "1.19.30", "date": "21-09-2022"},
}


def table(latest: str, *rows: tuple[str, str]) -> dict:
    """A `data_versions.json` of `rows`, each a version and the date it came out."""
    return {
        "latest": latest,
        "versions": [{"mc_version": version, "released": date} for version, date in rows],
    }


class Upstream(unittest.TestCase):
    def test_java_lists_releases_and_leaves_out_snapshots(self) -> None:
        self.assertEqual(
            pack_releases.java_releases(MANIFEST),
            pack_releases.Releases(
                "26.4", {"26.4": "2026-12-08", "26.3": "2026-09-15", "26.2": "2026-06-16"}
            ),
        )

    def test_bedrock_drops_the_build_number_and_reads_the_day_first(self) -> None:
        self.assertEqual(
            pack_releases.bedrock_releases(LISTING),
            pack_releases.Releases(
                "1.26.70", {"1.26.70": "2026-12-08", "1.19.30": "2022-09-21"}
            ),
        )


class Gaps(unittest.TestCase):
    RELEASES = pack_releases.java_releases(MANIFEST)

    def test_a_table_with_every_release_since_its_first_row_has_none(self) -> None:
        covered = table("26.4", ("26.3", "2026-09-15"), ("26.4", "2026-12-08"))
        self.assertEqual(pack_releases.gaps("java", covered, self.RELEASES), [])

    def test_each_release_without_a_row_is_named_oldest_first(self) -> None:
        behind = table("26.2", ("26.2", "2026-06-16"))
        self.assertEqual(
            pack_releases.gaps("java", behind, self.RELEASES),
            [
                "java 26.3, released 2026-09-15, has no row in `java/data_versions.json`",
                "java 26.4, released 2026-12-08, has no row in `java/data_versions.json`",
                "java 26.4 is the newest release, and the pack's `latest` is 26.2",
            ],
        )

    def test_a_newest_release_with_a_row_but_no_target_is_a_gap(self) -> None:
        listed = table("26.3", ("26.3", "2026-09-15"), ("26.4", "2026-12-08"))
        self.assertEqual(
            pack_releases.gaps("java", listed, self.RELEASES),
            ["java 26.4 is the newest release, and the pack's `latest` is 26.3"],
        )


class Main(unittest.TestCase):
    def setUp(self) -> None:
        self.packs = Path(tempfile.mkdtemp())
        self.addCleanup(shutil.rmtree, self.packs)
        self.write("java", table("26.4", ("26.3", "2026-09-15"), ("26.4", "2026-12-08")))
        self.write("bedrock", table("1.26.70", ("1.26.70", "2026-12-08")))

    def write(self, edition: str, data: dict) -> None:
        (self.packs / edition).mkdir(exist_ok=True)
        path = self.packs / edition / "data_versions.json"
        path.write_text(json.dumps(data), encoding="utf-8")

    def run_main(self, fetch) -> tuple[int, str, str]:
        out, err = io.StringIO(), io.StringIO()
        with (
            mock.patch.object(pack_releases, "PACKS", self.packs),
            mock.patch.object(pack_releases, "fetch_json", fetch),
            contextlib.redirect_stdout(out),
            contextlib.redirect_stderr(err),
        ):
            return pack_releases.main(), out.getvalue(), err.getvalue()

    @staticmethod
    def upstream(url: str) -> dict:
        return MANIFEST if url == MANIFEST_URL else LISTING

    def test_covering_packs_name_the_newest_release_of_each_edition(self) -> None:
        self.assertEqual(
            self.run_main(self.upstream),
            (
                0,
                "The registry packs cover the current releases, java 26.4 and bedrock 1.26.70.\n",
                "",
            ),
        )

    def test_a_gap_fails_and_says_how_to_close_it(self) -> None:
        self.write("java", table("26.3", ("26.3", "2026-09-15"), ("26.4", "2026-12-08")))
        self.assertEqual(
            self.run_main(self.upstream),
            (
                1,
                "",
                "The registry packs do not cover the current releases. Add what is missing as "
                '`development.md` "The registry tables" says:\n'
                "- java 26.4 is the newest release, and the pack's `latest` is 26.3\n",
            ),
        )

    def test_a_list_that_cannot_be_read_is_no_pass(self) -> None:
        def unreachable(url: str) -> dict:
            raise Refused(f"cannot download {url}")

        self.assertEqual(
            self.run_main(unreachable), (1, "", f"error: cannot download {MANIFEST_URL}\n")
        )


if __name__ == "__main__":
    unittest.main()
