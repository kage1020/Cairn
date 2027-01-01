"""Tests for extract_registry.py, run as `python3 -m unittest discover -s .github/scripts`."""

from __future__ import annotations

import contextlib
import hashlib
import io
import itertools
import json
import shutil
import tempfile
import unittest
import zipfile
from pathlib import Path
from unittest import mock

import extract_registry as registry
import minecraft_load as load


def typed(value) -> str:
    """`value` as JSON, which tells `True` from `1` where `==` does not."""
    return json.dumps(value)


def palette(*entries: tuple[str, dict], version: int = 18_168_865) -> dict:
    """A Bedrock block palette of `entries`, each a block id and one state of it."""
    return {
        "blocks": [
            {"name": name, "states": states, "version": load.Int(version)}
            for name, states in entries
        ]
    }


def table(mc_version: str, blocks: dict, version_int: int = 1) -> registry.Table:
    """A table of `blocks` for `mc_version`, from nowhere in particular."""
    return registry.Table(mc_version, blocks, version_int, {})


class Case(unittest.TestCase):
    def patch(self, target, name: str, value) -> None:
        patcher = mock.patch.object(target, name, value)
        patcher.start()
        self.addCleanup(patcher.stop)

    def temporary_folder(self) -> Path:
        folder = Path(tempfile.mkdtemp())
        self.addCleanup(shutil.rmtree, folder)
        return folder

    def refusal(self, call, *args) -> str:
        with self.assertRaises(load.Refused) as caught:
            call(*args)
        return str(caught.exception)


class JavaBlocks(Case):
    def test_ids_and_properties_sort_by_name_and_each_domain_keeps_the_games_order(self) -> None:
        report = {
            "minecraft:stone": {"states": [{"id": 1, "default": True}]},
            "minecraft:lever": {
                "properties": {"powered": ["true", "false"], "face": ["floor", "wall", "ceiling"]},
                "states": [],
            },
        }
        self.assertEqual(
            typed(registry.java_blocks(report)),
            typed(
                {
                    "lever": {"face": ["floor", "wall", "ceiling"], "powered": ["true", "false"]},
                    "stone": {},
                }
            ),
        )

    def test_an_empty_report_or_an_id_outside_the_namespace_is_refused(self) -> None:
        self.assertEqual(self.refusal(registry.java_blocks, {}), "the block report lists no block")
        self.assertEqual(
            self.refusal(registry.java_blocks, {"other:stone": {}}),
            "`other:stone` is not a `minecraft:` id",
        )


class BedrockValue(Case):
    def test_a_byte_is_a_boolean_and_an_integer_or_string_stays_itself(self) -> None:
        values = (load.Byte(0), load.Byte(1), load.Int(1), load.Short(3), "north")
        self.assertEqual(
            typed([registry.bedrock_value(value) for value in values]),
            typed([False, True, 1, 3, "north"]),
        )

    def test_a_byte_that_is_no_boolean_or_a_float_is_refused(self) -> None:
        self.assertEqual(
            self.refusal(registry.bedrock_value, load.Byte(2)),
            "a byte state holds 2, which is no boolean",
        )
        self.assertEqual(
            self.refusal(registry.bedrock_value, 1.5),
            "a palette state holds 1.5, which is no bool, int or string",
        )


class BedrockBlocks(Case):
    def test_each_property_lists_the_values_its_states_take_in_palette_order(self) -> None:
        blocks, version = registry.bedrock_blocks(
            palette(
                ("minecraft:lever", {"open_bit": load.Byte(0), "lever_direction": "north"}),
                ("minecraft:lever", {"open_bit": load.Byte(1), "lever_direction": "north"}),
                ("minecraft:lever", {"open_bit": load.Byte(0), "lever_direction": "up_east_west"}),
                ("minecraft:air", {}),
            )
        )
        self.assertEqual(
            (typed(blocks), version),
            (
                typed(
                    {
                        "air": {},
                        "lever": {
                            "lever_direction": ["north", "up_east_west"],
                            "open_bit": [False, True],
                        },
                    }
                ),
                18_168_865,
            ),
        )

    def test_a_boolean_value_and_an_integer_value_stay_apart(self) -> None:
        blocks, _ = registry.bedrock_blocks(
            palette(
                ("minecraft:hopper", {"facing_direction": load.Int(0), "toggle_bit": load.Byte(1)}),
                ("minecraft:hopper", {"facing_direction": load.Int(1), "toggle_bit": load.Int(1)}),
            )
        )
        self.assertEqual(
            typed(blocks),
            typed({"hopper": {"facing_direction": [0, 1], "toggle_bit": [True, 1]}}),
        )

    def test_an_empty_palette_or_one_with_two_block_state_versions_is_refused(self) -> None:
        self.assertEqual(
            self.refusal(registry.bedrock_blocks, {"blocks": []}), "the palette lists no block"
        )
        two = palette(("minecraft:air", {}))
        two["blocks"] += palette(("minecraft:stone", {}), version=1)["blocks"]
        self.assertEqual(
            self.refusal(registry.bedrock_blocks, two),
            "the palette carries 2 block-state versions, not one",
        )


class BlocksText(Case):
    def test_one_table_is_the_base_and_no_diff(self) -> None:
        self.assertEqual(
            registry.blocks_text(
                [table("1.0", {"lever": {"powered": ["true", "false"]}, "stone": {}})]
            ),
            "{\n"
            '  "schema_version": 2,\n'
            '  "namespace": "minecraft",\n'
            '  "base": {\n'
            '    "mc_version": "1.0",\n'
            '    "blocks": {\n'
            '      "lever": {"powered": ["true", "false"]},\n'
            '      "stone": {}\n'
            "    }\n"
            "  },\n"
            '  "diffs": []\n'
            "}\n",
        )

    def test_each_later_table_is_a_diff_of_the_one_before_it(self) -> None:
        first = {"lever": {"powered": ["true", "false"]}, "sand": {}, "stone": {}}
        second = {
            "lever": {"face": ["floor"], "powered": ["true", "false"]},
            "stone": {},
            "tuff": {},
        }
        self.assertEqual(
            registry.blocks_text([table("1.0", first), table("1.1", second), table("1.2", second)]),
            "{\n"
            '  "schema_version": 2,\n'
            '  "namespace": "minecraft",\n'
            '  "base": {\n'
            '    "mc_version": "1.0",\n'
            '    "blocks": {\n'
            '      "lever": {"powered": ["true", "false"]},\n'
            '      "sand": {},\n'
            '      "stone": {}\n'
            "    }\n"
            "  },\n"
            '  "diffs": [\n'
            "    {\n"
            '      "mc_version": "1.1",\n'
            '      "inherits": "1.0",\n'
            '      "added": {\n'
            '        "tuff": {}\n'
            "      },\n"
            '      "changed": {\n'
            '        "lever": {"face": ["floor"], "powered": ["true", "false"]}\n'
            "      },\n"
            '      "removed": ["sand"]\n'
            "    },\n"
            "    {\n"
            '      "mc_version": "1.2",\n'
            '      "inherits": "1.1",\n'
            '      "added": {},\n'
            '      "changed": {},\n'
            '      "removed": []\n'
            "    }\n"
            "  ]\n"
            "}\n",
        )

    def test_a_domain_retyped_between_boolean_and_integer_is_a_change(self) -> None:
        for before, after in (([False, True], [0, 1]), ([0, 1], [False, True])):
            with self.subTest(before=before, after=after):
                text = registry.blocks_text(
                    [
                        table("1.0", {"lever": {"open_bit": before}}),
                        table("1.1", {"lever": {"open_bit": after}}),
                    ]
                )
                self.assertEqual(
                    typed(json.loads(text)["diffs"][0]["changed"]),
                    typed({"lever": {"open_bit": after}}),
                )


class UpdatedDataVersions(Case):
    def test_a_targetable_java_row_takes_the_games_data_version_and_latest_is_the_newest(
        self,
    ) -> None:
        rows = {
            "schema_version": 2,
            "latest": "1.21.4",
            "note": "kept",
            "versions": [
                {
                    "mc_version": "1.20.3",
                    "released": "2023-12-05",
                    "data_version": 3698,
                    "targetable": False,
                },
                {"released": "2024-12-03", "mc_version": "1.21.4", "data_version": 1},
                {"mc_version": "26.3", "released": "2026-10-01"},
            ],
        }
        self.assertEqual(
            typed(
                registry.updated_data_versions(
                    rows, "java", [table("1.21.4", {}, 4189), table("26.3", {}, 5023)]
                )
            ),
            typed(
                {
                    "schema_version": 3,
                    "latest": "26.3",
                    "note": "kept",
                    "versions": [
                        {
                            "mc_version": "1.20.3",
                            "data_version": 3698,
                            "released": "2023-12-05",
                            "targetable": False,
                        },
                        {"mc_version": "1.21.4", "data_version": 4189, "released": "2024-12-03"},
                        {"mc_version": "26.3", "data_version": 5023, "released": "2026-10-01"},
                    ],
                }
            ),
        )

    def test_a_targetable_bedrock_row_takes_the_palettes_block_version_beside_its_key(self) -> None:
        rows = {
            "schema_version": 3,
            "latest": "1.21.0",
            "versions": [
                {"mc_version": "1.20.80", "data_version": 12080, "targetable": False},
                {"mc_version": "1.21.0", "released": "2024-06-13", "data_version": 12100},
            ],
        }
        self.assertEqual(
            typed(
                registry.updated_data_versions(rows, "bedrock", [table("1.21.0", {}, 18_090_528)])
            ),
            typed(
                {
                    "schema_version": 3,
                    "latest": "1.21.0",
                    "versions": [
                        {"mc_version": "1.20.80", "data_version": 12080, "targetable": False},
                        {
                            "mc_version": "1.21.0",
                            "data_version": 12100,
                            "block_version": 18_090_528,
                            "released": "2024-06-13",
                        },
                    ],
                }
            ),
        )


class ExtractBedrock(Case):
    """`extract_bedrock` offline, its one pinned palette served by a fake `fetch`."""

    PALETTE = load.write_nbt(palette(("minecraft:air", {})))
    SHA256 = hashlib.sha256(PALETTE).hexdigest()
    URL = "https://raw.githubusercontent.com/GeyserMC/Geyser/abc/core/src/main/resources/bedrock/p.nbt"

    def setUp(self) -> None:
        self.cache = self.temporary_folder()
        self.cached = self.cache / f"bedrock-1.21.0-{self.SHA256[:12]}.nbt"
        self.fetched: list[str] = []
        self.patch(registry, "BEDROCK_PALETTES", {"1.21.0": ("abc", "p.nbt", self.SHA256)})

    def serve(self, body: bytes) -> None:
        def fetch(url: str, timeout: int) -> bytes:
            self.fetched.append(url)
            return body

        self.patch(registry, "fetch", fetch)

    def test_a_cached_palette_that_matches_its_pin_is_read_without_a_download(self) -> None:
        self.cached.write_bytes(self.PALETTE)
        self.serve(b"")
        self.assertEqual(
            registry.extract_bedrock("1.21.0", self.cache),
            registry.Table(
                "1.21.0", {"air": {}}, 18_168_865, {"url": self.URL, "sha256": self.SHA256}
            ),
        )
        self.assertEqual(self.fetched, [])

    def test_a_cached_palette_that_fails_its_pin_is_downloaded_again(self) -> None:
        self.cached.write_bytes(b"corrupt")
        self.serve(self.PALETTE)
        self.assertEqual(registry.extract_bedrock("1.21.0", self.cache).blocks, {"air": {}})
        self.assertEqual(self.fetched, [self.URL])
        self.assertEqual(self.cached.read_bytes(), self.PALETTE)

    def test_a_download_that_fails_its_pin_is_refused_and_not_cached(self) -> None:
        self.serve(b"corrupt")
        self.assertEqual(
            self.refusal(registry.extract_bedrock, "1.21.0", self.cache),
            f"the Bedrock 1.21.0 palette at {self.URL} does not match its pinned SHA-256",
        )
        self.assertFalse(self.cached.exists())

    def test_a_version_with_no_pinned_palette_is_refused(self) -> None:
        self.assertEqual(
            self.refusal(registry.extract_bedrock, "1.21.1", self.cache),
            "no Bedrock palette is pinned for 1.21.1; add it to BEDROCK_PALETTES",
        )


class GeyserMappings(Case):
    """`geyser_mappings` offline, its one pinned state map served by a fake `fetch`."""

    MAP = load.write_nbt({"bedrock_mappings": [{"bedrock_identifier": "minecraft:air"}]})
    SHA256 = hashlib.sha256(MAP).hexdigest()
    URL = "https://raw.githubusercontent.com/GeyserMC/mappings/abc/blocks.nbt"

    def setUp(self) -> None:
        self.cache = self.temporary_folder()
        self.cached = self.cache / f"geyser-mappings-{self.SHA256[:12]}.nbt"
        self.fetched: list[str] = []
        self.patch(registry, "BEDROCK_STATE_MAPS", {"1.21.0": ("abc", self.SHA256, "1.21")})

    def serve(self, body: bytes) -> None:
        def fetch(url: str, timeout: int) -> bytes:
            self.fetched.append(url)
            return body

        self.patch(registry, "fetch", fetch)

    def test_a_cached_map_that_matches_its_pin_is_read_without_a_download(self) -> None:
        self.cached.write_bytes(self.MAP)
        self.serve(b"")
        self.assertEqual(
            registry.geyser_mappings("1.21.0", self.cache),
            [{"bedrock_identifier": "minecraft:air"}],
        )
        self.assertEqual(self.fetched, [])

    def test_a_cached_map_that_fails_its_pin_is_downloaded_again(self) -> None:
        self.cached.write_bytes(b"corrupt")
        self.serve(self.MAP)
        self.assertEqual(
            registry.geyser_mappings("1.21.0", self.cache),
            [{"bedrock_identifier": "minecraft:air"}],
        )
        self.assertEqual(self.fetched, [self.URL])
        self.assertEqual(self.cached.read_bytes(), self.MAP)

    def test_a_download_that_fails_its_pin_is_refused_and_not_cached(self) -> None:
        self.serve(b"corrupt")
        self.assertEqual(
            self.refusal(registry.geyser_mappings, "1.21.0", self.cache),
            f"the state map at {self.URL} does not match its pinned SHA-256",
        )
        self.assertFalse(self.cached.exists())

    def test_a_map_whose_nbt_does_not_read_is_refused(self) -> None:
        body = load.write_nbt({"other": []})
        pin = ("abc", hashlib.sha256(body).hexdigest(), "1.21")
        self.patch(registry, "BEDROCK_STATE_MAPS", {"1.21.0": pin})
        self.serve(body)
        self.assertEqual(
            self.refusal(registry.geyser_mappings, "1.21.0", self.cache),
            "the state map for Bedrock 1.21.0 does not read: 'bedrock_mappings'",
        )

    def test_a_version_with_no_pinned_map_is_refused(self) -> None:
        self.assertEqual(
            self.refusal(registry.geyser_mappings, "1.21.1", self.cache),
            "no state map is pinned for Bedrock 1.21.1; add it to BEDROCK_STATE_MAPS",
        )


class ExtractJava(Case):
    """`extract_java` offline: Mojang's metadata, the jar and the data generator are faked."""

    DOWNLOAD = {"url": "https://example.invalid/server.jar", "sha1": "0" * 40}

    def setUp(self) -> None:
        self.tmp = self.temporary_folder()
        self.jar = self.tmp / "server.jar"
        with zipfile.ZipFile(self.jar, "w") as archive:
            archive.writestr("version.json", json.dumps({"world_version": 5023}))
        self.report: dict = {"minecraft:stone": {}}
        self.downloaded: list[str] = []
        self.patch(registry, "server_download", lambda version, cache: (self.DOWNLOAD, 25))
        self.patch(registry, "server_jar", self.server_jar)
        self.patch(registry, "data_generator", self.data_generator)

    def server_jar(self, version: str, cache: Path) -> tuple[Path, int]:
        self.downloaded.append(version)
        return self.jar, 25

    def data_generator(self, java, jar, cwd, log, mode: str, *args: str) -> None:
        options = dict(zip(args[::2], args[1::2]))
        reports = Path(options["--output"]) / "reports"
        reports.mkdir(parents=True)
        (reports / "blocks.json").write_text(json.dumps(self.report), encoding="utf-8")

    def extract(self, has_java: int):
        self.patch(registry, "java_major", lambda java: has_java)
        return registry.extract_java("26.3", "java", self.tmp, self.tmp / "work")

    def test_the_table_takes_the_reports_blocks_and_the_jars_data_version(self) -> None:
        self.assertEqual(
            self.extract(25),
            registry.Table("26.3", {"stone": {}}, 5023, self.DOWNLOAD),
        )

    def test_a_java_too_old_for_the_server_is_refused_before_the_jar_is_downloaded(self) -> None:
        self.assertEqual(
            self.refusal(self.extract, 21), "Java 26.3 needs Java 25, and `java` is 21"
        )
        self.assertEqual(self.downloaded, [])

    def test_an_empty_block_report_is_refused(self) -> None:
        self.report = {}
        self.assertEqual(self.refusal(self.extract, 25), "the block report lists no block")


class DiffHead(unittest.TestCase):
    def test_a_short_difference_is_shown_whole(self) -> None:
        self.assertEqual(
            registry.diff_head("a.json", '{\n  "x": 1\n}\n', '{\n  "x": 2\n}\n'),
            [
                "--- a.json (committed)\n",
                "+++ a.json (from the game)\n",
                "@@ -1,3 +1,3 @@\n",
                " {\n",
                '-  "x": 1\n',
                '+  "x": 2\n',
                " }\n",
            ],
        )

    def test_a_long_difference_shows_its_first_lines_and_counts_the_rest(self) -> None:
        committed = "".join(f"{i}\n" for i in range(100))
        wanted = "".join(f"{i}!\n" for i in range(100))
        self.assertEqual(
            registry.diff_head("a.json", committed, wanted),
            [
                "--- a.json (committed)\n",
                "+++ a.json (from the game)\n",
                "@@ -1,100 +1,100 @@\n",
                *(f"-{i}\n" for i in range(37)),
                "... and 163 more lines\n",
            ],
        )

    def test_a_last_line_without_a_newline_stays_its_own_line(self) -> None:
        self.assertEqual(
            registry.diff_head("a.json", "{}", "{}\n"),
            [
                "--- a.json (committed)\n",
                "+++ a.json (from the game)\n",
                "@@ -1 +1 @@\n",
                "-{}\n",
                "+{}\n",
            ],
        )


class Main(Case):
    COMMITTED = '{\n  "x": 1\n}\n'

    def setUp(self) -> None:
        self.root = self.temporary_folder()
        self.file = self.root / "blocks.json"
        self.file.write_text(self.COMMITTED, encoding="utf-8")
        self.patch(registry, "ROOT", self.root)

    def main(self, *argv: str, wanted: str, extract=lambda *args: []) -> tuple[int, str]:
        stderr = io.StringIO()
        with (
            mock.patch.object(registry, "extract", extract),
            mock.patch.object(registry, "pack_files", lambda edition, tables: {self.file: wanted}),
            contextlib.redirect_stderr(stderr),
            contextlib.redirect_stdout(io.StringIO()),
        ):
            code = registry.main(["bedrock", *argv])
        return code, stderr.getvalue()

    def test_check_names_each_differing_file_with_its_diff_and_writes_nothing(self) -> None:
        self.assertEqual(
            self.main("--check", wanted='{\n  "x": 2\n}\n'),
            (
                1,
                "blocks.json differs from what the game says:\n"
                "--- blocks.json (committed)\n"
                "+++ blocks.json (from the game)\n"
                "@@ -1,3 +1,3 @@\n"
                " {\n"
                '-  "x": 1\n'
                '+  "x": 2\n'
                " }\n",
            ),
        )
        self.assertEqual(self.file.read_text(encoding="utf-8"), self.COMMITTED)

    def test_check_passes_when_every_file_holds_what_the_game_says(self) -> None:
        self.assertEqual(self.main("--check", wanted=self.COMMITTED), (0, ""))

    def test_without_check_a_differing_file_is_rewritten(self) -> None:
        self.assertEqual(self.main(wanted='{\n  "x": 2\n}\n'), (0, ""))
        self.assertEqual(self.file.read_text(encoding="utf-8"), '{\n  "x": 2\n}\n')

    def test_a_refusal_fails_the_run_and_writes_nothing(self) -> None:
        def refuse(*args):
            raise load.Refused("no palette")

        self.assertEqual(self.main(wanted="", extract=refuse), (1, "error: no palette\n"))
        self.assertEqual(self.file.read_text(encoding="utf-8"), self.COMMITTED)

    def test_the_work_folder_is_gone_once_the_run_ends(self) -> None:
        folders: list[Path] = []

        def extract(edition: str, java: str, cache: Path, work: Path) -> list:
            self.assertTrue(work.is_dir())
            folders.append(work)
            return []

        self.main("--check", wanted=self.COMMITTED, extract=extract)
        self.assertEqual(len(folders), 1)
        self.assertFalse(folders[0].exists())


# --- the Bedrock state map ----------------------------------------------------------------------


def report(blocks: dict[str, tuple[dict[str, list[str]], dict[str, str]]]) -> dict:
    """A `--reports` `blocks.json` holding every state of `blocks`, each its domains and default."""
    out = {}
    next_id = 0
    for name, (domains, default) in blocks.items():
        states = []
        keys = list(domains)
        for values in itertools.product(*(domains[k] for k in keys)):
            properties = dict(zip(keys, values))
            state = {"id": next_id, "properties": properties} if keys else {"id": next_id}
            if properties == default:
                state["default"] = True
            states.append(state)
            next_id += 1
        block = {"states": states}
        if keys:
            block["properties"] = domains
        out[f"minecraft:{name}"] = block
    return out


STAIR_DOMAINS = {
    "facing": ["north", "south"],
    "half": ["top", "bottom"],
    "shape": ["straight", "outer_left"],
    "waterlogged": ["true", "false"],
}
STAIR_DEFAULT = {"facing": "north", "half": "bottom", "shape": "straight", "waterlogged": "false"}
JAVA = registry.java_states(
    report({"oak_stairs": (STAIR_DOMAINS, STAIR_DEFAULT), "oak_planks": ({}, {})})
)


def stair_mapping(properties: dict[str, str]) -> dict:
    """Geyser's entry for a Java stair state: `shape` and `waterlogged` read by no state."""
    return {
        "bedrock_identifier": "minecraft:oak_stairs",
        "state": {
            "upside_down_bit": load.Byte(1 if properties["half"] == "top" else 0),
            "weirdo_direction": 3 if properties["facing"] == "north" else 2,
        },
    }


def mappings() -> list[dict]:
    """Geyser's entries for every state of `JAVA`, in id order."""
    out = []
    for name, properties in JAVA.rows:
        if name == "oak_stairs":
            out.append(stair_mapping(properties))
        else:
            out.append({"bedrock_identifier": "oak_planks"})
    return out


BEDROCK_TABLE = {
    "oak_stairs": {"upside_down_bit": [False, True], "weirdo_direction": [0, 1, 2, 3]},
    "oak_planks": {},
}


class DecidedBy(unittest.TestCase):
    def test_a_state_is_read_from_the_fewest_properties_that_decide_it(self):
        rows = [
            ({"facing": f, "half": h}, {"bit": h == "top"})
            for f in ("north", "south")
            for h in ("top", "bottom")
        ]
        rule = registry.decided_by(rows, ["facing", "half"], "bit")
        self.assertEqual(rule, registry.StateRule(("half",), (("bottom", False), ("top", True))))

    def test_a_state_every_row_shares_is_a_constant(self):
        rows = [({"facing": f}, {"bit": True}) for f in ("north", "south")]
        self.assertEqual(
            registry.decided_by(rows, ["facing"], "bit"), registry.StateRule((), (("", True),))
        )

    def test_a_state_some_row_lacks_is_decided_by_nothing(self):
        rows = [({"facing": "north"}, {"bit": True}), ({"facing": "south"}, {})]
        self.assertIsNone(registry.decided_by(rows, ["facing"], "bit"))

    def test_a_state_no_property_decides_is_decided_by_nothing(self):
        rows = [({"facing": "north"}, {"bit": True}), ({"facing": "north"}, {"bit": False})]
        self.assertIsNone(registry.decided_by(rows, ["facing"], "bit"))


class Family(unittest.TestCase):
    def test_a_property_no_state_reads_is_dropped_but_the_water_layer(self):
        rows = [(p, stair_mapping(p)["state"]) for name, p in JAVA.rows if name == "oak_stairs"]
        rows = [(p, {k: registry.bedrock_value(v) for k, v in s.items()}) for p, s in rows]
        family = registry.family_of("oak_stairs", rows, JAVA)
        self.assertEqual(family.dropped, ("shape",))
        self.assertEqual(
            [(state, rule.reads) for state, rule in family.states],
            [("upside_down_bit", ("half",)), ("weirdo_direction", ("facing",))],
        )
        self.assertEqual(family.java[0], ("facing", ("north", "south")))

    def test_states_that_are_no_product_of_their_values_are_refused(self):
        rows = [
            ({"facing": "north", "half": "top", "shape": "straight", "waterlogged": "false"}, {}),
            (
                {"facing": "south", "half": "bottom", "shape": "straight", "waterlogged": "false"},
                {},
            ),
        ]
        with self.assertRaisesRegex(load.Refused, "no product of their values"):
            registry.family_of("oak_stairs", rows, JAVA)


class VersionFamilies(unittest.TestCase):
    def test_each_pair_the_palette_accepts_is_one_family(self):
        version_map = registry.version_families(JAVA, mappings(), BEDROCK_TABLE)
        self.assertEqual(
            sorted(version_map.families),
            [("oak_planks", "oak_planks"), ("oak_stairs", "oak_stairs")],
        )
        self.assertEqual(version_map.refused, [])

    def test_a_pair_the_palette_does_not_declare_is_refused(self):
        palette = {
            **BEDROCK_TABLE,
            "oak_stairs": {"upside_down_bit": [False, True], "weirdo_direction": [0]},
        }
        version_map = registry.version_families(JAVA, mappings(), palette)
        self.assertEqual(sorted(version_map.families), [("oak_planks", "oak_planks")])
        self.assertEqual(version_map.refused, ["oak_stairs"])

    def test_a_pair_that_leaves_out_a_state_the_palette_declares_is_refused(self):
        palette = {**BEDROCK_TABLE, "oak_stairs": {**BEDROCK_TABLE["oak_stairs"], "lit": [False]}}
        version_map = registry.version_families(JAVA, mappings(), palette)
        self.assertEqual(sorted(version_map.families), [("oak_planks", "oak_planks")])
        self.assertEqual(version_map.refused, ["oak_stairs"])

    def test_a_bedrock_state_some_java_state_lacks_fails_the_run(self):
        entries = mappings()
        bit = entries[0]["state"]["upside_down_bit"]
        entries[0] = {**entries[0], "state": {"upside_down_bit": bit}}
        with self.assertRaisesRegex(
            load.Refused, "a Bedrock state of `oak_stairs` is no function of its Java states"
        ):
            registry.version_families(JAVA, entries, BEDROCK_TABLE)

    def test_geysers_placeholder_maps_nothing(self):
        entries = mappings()
        entries[-1] = {"bedrock_identifier": "minecraft:unknown"}
        with mock.patch.object(registry, "PLACEHOLDER_BLOCKS", frozenset({"oak_planks"})):
            version_map = registry.version_families(JAVA, entries, BEDROCK_TABLE)
        self.assertEqual(sorted(version_map.families), [("oak_stairs", "oak_stairs")])
        self.assertEqual(version_map.refused, [])

    def test_a_block_newly_mapped_to_the_placeholder_fails_the_run(self):
        entries = mappings()
        entries[-1] = {"bedrock_identifier": "minecraft:unknown"}
        with self.assertRaisesRegex(
            load.Refused,
            "the state map maps `oak_planks` to no Bedrock block; add it to PLACEHOLDER_BLOCKS",
        ):
            registry.version_families(JAVA, entries, BEDROCK_TABLE)

    def test_a_map_whose_length_is_not_the_java_states_is_refused(self):
        with self.assertRaisesRegex(load.Refused, "entries for"):
            registry.version_families(JAVA, mappings()[:-1], BEDROCK_TABLE)


SHAPE = {"kind": "missing_state", "reason": "stairs render straight"}


class Sensitivity(unittest.TestCase):
    def maps(self):
        return {"1.0": registry.version_families(JAVA, mappings(), BEDROCK_TABLE)}

    def check(self, dropped_states: dict) -> None:
        registry.check_sensitivity(self.maps(), {"dropped_states": dropped_states})

    def test_every_dropped_state_classified_once_passes(self):
        self.check({"shape": [SHAPE]})
        self.check({"shape": [{**SHAPE, "java": ["oak_stairs"]}]})

    def test_a_dropped_state_without_a_row_is_refused(self):
        with self.assertRaisesRegex(load.Refused, "`shape` on `oak_stairs` is unclassified"):
            self.check({})

    def test_a_row_nothing_drops_is_refused(self):
        with self.assertRaisesRegex(load.Refused, "no state map drops `shape` on `birch_stairs`"):
            self.check({"shape": [SHAPE, {**SHAPE, "java": ["birch_stairs"]}]})

    def test_a_block_classified_twice_is_refused(self):
        with self.assertRaisesRegex(load.Refused, "`shape` classifies a block twice"):
            self.check({"shape": [SHAPE, SHAPE]})

    def test_an_unnamed_row_left_covering_nothing_is_refused(self):
        with self.assertRaisesRegex(load.Refused, "`shape`'s unnamed row covers no block"):
            self.check({"shape": [SHAPE, {**SHAPE, "java": ["oak_stairs"]}]})


class StatesText(unittest.TestCase):
    def test_a_family_two_versions_share_is_one_row_and_refusals_are_per_version(self):
        mapped = registry.version_families(JAVA, mappings(), BEDROCK_TABLE)
        refusing = registry.version_families(
            JAVA, mappings(), {**BEDROCK_TABLE, "oak_stairs": {"upside_down_bit": [False]}}
        )
        text = registry.states_text(
            {"1.0": mapped, "1.1": mapped, "1.2": refusing},
            {"dropped_states": {"shape": [SHAPE]}},
        )
        body = json.loads(text)
        self.assertEqual(body["refused"], {"1.2": ["oak_stairs"]})
        self.assertEqual(
            body["in_water"], ["bubble_column", "kelp", "kelp_plant", "seagrass", "tall_seagrass"]
        )
        self.assertEqual(
            [(row["mc_versions"], row["ids"]) for row in body["families"]],
            [(["1.0", "1.1", "1.2"], ["oak_planks"]), (["1.0", "1.1"], ["oak_stairs"])],
        )
        stairs = body["families"][1]
        self.assertEqual(stairs["dropped"], ["shape"])
        self.assertEqual(
            stairs["states"]["weirdo_direction"],
            {"reads": ["facing"], "map": {"north": 3, "south": 2}},
        )
        self.assertEqual(body["families"][0]["states"], {})


# --- the block state probe ----------------------------------------------------------------------


def answer(
    conducts: bool = False, sturdy: tuple[str, ...] = (), covers: tuple[str, ...] = ()
) -> registry.Answer:
    return registry.Answer(conducts, sturdy, covers)


# The probe's names as Mojang's mappings of an obfuscated server write them, with a field, an
# overload and a class the probe does not reach beside them.
MAPPINGS = """\
# {"id":"sourceFile","fileName":"SharedConstants.java"}
net.minecraft.SharedConstants -> ab:
    int WORLD_RESOLUTION -> a
    12:20:void tryDetectVersion():88:96 -> b
net.minecraft.server.Bootstrap -> ka:
    30:44:void bootStrap() -> a
net.minecraft.world.level.block.Block -> dfy:
    net.minecraft.core.IdMapper BLOCK_STATE_REGISTRY -> q
net.minecraft.world.level.block.state.BlockBehaviour$BlockStateBase -> dzz$a:
    7:7:boolean isRedstoneConductor() -> f
    8:8:boolean isRedstoneConductor(net.minecraft.world.level.BlockGetter,net.minecraft.core.BlockPos) -> g
    9:9:net.minecraft.world.phys.shapes.VoxelShape getCollisionShape(net.minecraft.world.level.BlockGetter,net.minecraft.core.BlockPos) -> h
    10:10:boolean isFaceSturdy(net.minecraft.world.level.BlockGetter,net.minecraft.core.BlockPos,net.minecraft.core.Direction) -> c
net.minecraft.world.level.BlockGetter -> dcc:
    int getMaxLightLevel() -> m
net.minecraft.world.level.EmptyBlockGetter -> dcd:
    net.minecraft.world.level.EmptyBlockGetter INSTANCE -> a
net.minecraft.core.BlockPos -> jd:
    net.minecraft.core.BlockPos ZERO -> c
net.minecraft.core.Direction -> ji:
    net.minecraft.core.Direction DOWN -> a
net.minecraft.world.phys.shapes.BooleanOp -> fbl:
    net.minecraft.world.phys.shapes.BooleanOp ONLY_FIRST -> e
net.minecraft.world.phys.shapes.Shapes -> fcb:
    11:11:net.minecraft.world.phys.shapes.VoxelShape box(double,double,double,double,double,double) -> b
    12:12:boolean joinIsNotEmpty(net.minecraft.world.phys.shapes.VoxelShape,net.minecraft.world.phys.shapes.VoxelShape,net.minecraft.world.phys.shapes.BooleanOp) -> c
net.minecraft.world.phys.shapes.VoxelShape -> fcd:
    13:13:net.minecraft.world.phys.shapes.VoxelShape getFaceShape(net.minecraft.core.Direction) -> a
net.minecraft.Util -> ac:
    void shutdownExecutors() -> h
"""


class ProbeArguments(Case):
    def test_an_obfuscated_server_is_asked_by_the_names_its_mappings_give(self) -> None:
        self.assertEqual(
            " ".join(registry.probe_arguments(MAPPINGS)),
            "ab b ka a dfy q dcd a dcc jd fcd ji a fbl e "
            "dzz$a g dzz$a c dzz$a h fcd a fcb b fcb c",
        )

    def test_a_server_that_keeps_its_names_is_asked_by_them(self) -> None:
        self.assertEqual(
            registry.probe_arguments(None)[:9],
            [
                "net.minecraft.SharedConstants",
                "tryDetectVersion",
                "net.minecraft.server.Bootstrap",
                "bootStrap",
                "net.minecraft.world.level.block.Block",
                "BLOCK_STATE_REGISTRY",
                "net.minecraft.world.level.EmptyBlockGetter",
                "INSTANCE",
                "net.minecraft.world.level.BlockGetter",
            ],
        )

    def test_mappings_that_lack_a_name_the_probe_needs_are_refused(self) -> None:
        lacking = MAPPINGS.replace("    net.minecraft.core.Direction DOWN -> a\n", "").replace(
            "net.minecraft.server.Bootstrap -> ka:\n    30:44:void bootStrap() -> a\n", ""
        )
        self.assertEqual(
            self.refusal(registry.probe_arguments, lacking),
            "the mappings name no `net.minecraft.server.Bootstrap.bootStrap`, "
            "`net.minecraft.core.Direction.DOWN`",
        )

    def test_mappings_that_give_a_member_two_names_are_refused(self) -> None:
        down = "    net.minecraft.core.Direction DOWN -> a\n"
        self.assertEqual(
            self.refusal(
                registry.probe_arguments, MAPPINGS.replace(down, down + down.replace("a\n", "b\n"))
            ),
            "the mappings give `net.minecraft.core.Direction.DOWN` two names",
        )

    def test_a_line_that_is_no_mapping_is_refused(self) -> None:
        self.assertEqual(
            self.refusal(registry.probe_arguments, "net.minecraft.SharedConstants\n"),
            "a line of the mappings names no class: 'net.minecraft.SharedConstants'",
        )


class ServerMappings(Case):
    """`server_mappings` offline, Mojang's metadata and downloads faked."""

    BODY = MAPPINGS.encode("utf-8")
    DOWNLOAD = {"url": "https://example.invalid/server.txt", "sha1": hashlib.sha1(BODY).hexdigest()}

    def setUp(self) -> None:
        self.cache = self.temporary_folder()
        self.cached = self.cache / "server-mappings-1.21.txt"
        self.fetched: list[str] = []
        self.downloads: dict = {"server_mappings": self.DOWNLOAD}
        self.patch(registry, "version_meta", lambda version, cache: {"downloads": self.downloads})

    def serve(self, body: bytes) -> None:
        def fetch(url: str, timeout: int) -> bytes:
            self.fetched.append(url)
            return body

        self.patch(registry, "fetch", fetch)

    def test_a_release_mojang_publishes_no_mappings_for_keeps_its_names(self) -> None:
        self.downloads = {}
        self.serve(b"")
        self.assertEqual(registry.server_mappings("1.21", self.cache), (None, None))
        self.assertEqual(self.fetched, [])

    def test_cached_mappings_that_match_mojangs_sha1_are_read_without_a_download(self) -> None:
        self.cached.write_bytes(self.BODY)
        self.serve(b"")
        self.assertEqual(registry.server_mappings("1.21", self.cache), (MAPPINGS, self.DOWNLOAD))
        self.assertEqual(self.fetched, [])

    def test_cached_mappings_that_fail_it_are_downloaded_again(self) -> None:
        self.cached.write_bytes(b"corrupt")
        self.serve(self.BODY)
        self.assertEqual(registry.server_mappings("1.21", self.cache), (MAPPINGS, self.DOWNLOAD))
        self.assertEqual(self.fetched, [self.DOWNLOAD["url"]])
        self.assertEqual(self.cached.read_bytes(), self.BODY)

    def test_a_download_that_fails_it_is_refused_and_not_cached(self) -> None:
        self.serve(b"corrupt")
        self.assertEqual(
            self.refusal(registry.server_mappings, "1.21", self.cache),
            "the 1.21 server mappings do not match the SHA-1 Mojang publishes",
        )
        self.assertFalse(self.cached.exists())


class ProbeClasspath(Case):
    def test_the_bundled_class_path_is_unpacked_in_the_order_the_bundler_lists_it(self) -> None:
        folder = self.temporary_folder()
        jar = folder / "server.jar"
        with zipfile.ZipFile(jar, "w") as bundler:
            bundler.writestr("META-INF/classpath-joined", "libraries/b.jar;versions/1.21/a.jar\n")
            bundler.writestr("META-INF/libraries/b.jar", b"library")
            bundler.writestr("META-INF/versions/1.21/a.jar", b"game")
        into = folder / "classpath"
        self.assertEqual(
            registry.probe_classpath(jar, into),
            [into / "libraries/b.jar", into / "versions/1.21/a.jar"],
        )
        self.assertEqual((into / "versions/1.21/a.jar").read_bytes(), b"game")

    def test_a_jar_that_lists_a_file_it_does_not_hold_is_refused(self) -> None:
        folder = self.temporary_folder()
        jar = folder / "server.jar"
        with zipfile.ZipFile(jar, "w") as bundler:
            bundler.writestr("META-INF/classpath-joined", "libraries/b.jar")
        self.assertEqual(
            self.refusal(registry.probe_classpath, jar, folder / "classpath"),
            "server.jar does not unpack its class path: "
            "\"There is no item named 'META-INF/libraries/b.jar' in the archive\"",
        )


class ProbedStates(Case):
    """`probed_states` offline: the jars, the mappings and the probe's run are faked."""

    SERVER = {"url": "https://example.invalid/server.jar", "sha1": "0" * 40}
    MAPPED = {"url": "https://example.invalid/server.txt", "sha1": "1" * 40}

    def setUp(self) -> None:
        self.work = self.temporary_folder()
        self.cache = self.temporary_folder()
        self.root = self.work / "1.21" / "probe"
        self.runs: list[tuple[list[str], float | None]] = []
        self.patch(registry, "server_jar", lambda version, cache: (cache / "server.jar", 21))
        self.patch(registry, "server_download", lambda version, cache: (self.SERVER, 21))
        self.patch(registry, "server_mappings", lambda version, cache: (MAPPINGS, self.MAPPED))
        self.patch(registry, "probe_classpath", lambda jar, into: [into / "a.jar", into / "b.jar"])

    def probe(self, returncode: int, answers: str | None) -> None:
        def run_tool(command: list[str], cwd: Path | None = None, timeout: float | None = None):
            self.runs.append((command, timeout))
            if answers is not None:
                Path(command[4]).write_text(answers + "\n", encoding="utf-8")
            return mock.Mock(returncode=returncode, stdout="booted\n", stderr="")

        self.patch(registry, "run_tool", run_tool)

    def states(self) -> tuple[list[registry.Answer], dict]:
        return registry.probed_states("1.21", "java", self.cache, self.work)

    def test_the_probe_runs_from_its_source_with_the_servers_classes_and_its_names(self) -> None:
        self.probe(0, "1;up,down;north,post\n0;;")
        self.assertEqual(
            self.states(),
            (
                [answer(True, ("down", "up"), ("post", "north")), answer()],
                {"server": self.SERVER, "mappings": self.MAPPED},
            ),
        )
        classpath = (
            f"{self.root / 'classpath' / 'a.jar'}{registry.os.pathsep}"
            f"{self.root / 'classpath' / 'b.jar'}"
        )
        self.assertEqual(
            self.runs,
            [
                (
                    [
                        "java",
                        "-cp",
                        classpath,
                        str(registry.PROBE),
                        str(self.root / f"answers-{'0' * 40}.txt"),
                        *registry.probe_arguments(MAPPINGS),
                    ],
                    registry.PROBE_TIMEOUT,
                )
            ],
        )

    def test_a_probe_that_fails_is_refused_with_a_log_that_outlives_the_run(self) -> None:
        self.probe(1, None)
        log = self.cache / "block-state-probe-1.21.log"
        self.assertEqual(
            self.refusal(self.states),
            f"the 1.21 block state probe failed (exit 1, log in {log}):\nbooted",
        )
        self.assertEqual(log.read_text(encoding="utf-8"), "booted\n")

    def test_a_probe_that_runs_past_its_time_is_stopped_and_refused(self) -> None:
        def run_tool(command: list[str], cwd: Path | None = None, timeout: float | None = None):
            raise registry.subprocess.TimeoutExpired(command, timeout)

        self.patch(registry, "run_tool", run_tool)
        self.assertEqual(
            self.refusal(self.states),
            f"the 1.21 block state probe ran past {registry.PROBE_TIMEOUT} s and was stopped",
        )

    def test_the_answers_of_the_same_jar_are_read_again_and_another_jars_are_not(self) -> None:
        self.root.mkdir(parents=True)
        (self.root / f"answers-{'0' * 40}.txt").write_text("0;down;\n", encoding="utf-8")
        (self.root / f"answers-{'2' * 40}.txt").write_text("0;up;\n", encoding="utf-8")
        self.probe(0, "1;;")
        self.assertEqual(self.states()[0], [answer(sturdy=("down",))])
        self.assertEqual(self.runs, [])
        self.SERVER = {**self.SERVER, "sha1": "3" * 40}
        self.assertEqual(self.states()[0], [answer(True)])
        self.assertEqual(len(self.runs), 1)

    def test_a_line_that_is_no_answer_is_refused(self) -> None:
        no_answer = "which is no answer about a block state"
        for line, refused in [
            ("1;down", f"the probe answered '1;down', {no_answer}"),
            ("x;;", f"the probe answered 'x;;', {no_answer}"),
            (
                "0;;post,top",
                "the probe answered '0;;post,top', whose 'post,top' are not all of "
                "('post', 'north', 'east', 'south', 'west')",
            ),
        ]:
            self.assertEqual(self.refusal(registry.read_answer, line), refused)


# --- the connection table -----------------------------------------------------------------------


def archive(files: dict[str, object]) -> zipfile.ZipFile:
    """An in-memory jar holding each of `files` as JSON."""
    buffer = io.BytesIO()
    with zipfile.ZipFile(buffer, "w") as out:
        for name, body in files.items():
            out.writestr(name, json.dumps(body))
    return zipfile.ZipFile(buffer)


class TagMembers(unittest.TestCase):
    def test_a_tag_follows_its_nested_tags_and_reads_each_feature_packs_additions(self):
        server = archive(
            {
                "data/minecraft/tags/blocks/walls.json": {
                    "values": ["minecraft:cobblestone_wall", "#minecraft:extra"]
                },
                "data/minecraft/tags/blocks/extra.json": {
                    "values": [{"id": "minecraft:brick_wall", "required": False}]
                },
                "data/minecraft/datapacks/update_1_21/data/minecraft/tags/blocks/walls.json": {
                    "values": ["minecraft:tuff_wall"]
                },
            }
        )
        self.assertEqual(
            registry.tag_members(server, "walls"), {"cobblestone_wall", "brick_wall", "tuff_wall"}
        )

    def test_a_tag_a_feature_pack_replaces_is_refused(self):
        server = archive(
            {
                "data/minecraft/tags/block/walls.json": {"values": []},
                "data/minecraft/datapacks/x/data/minecraft/tags/block/walls.json": {
                    "replace": True,
                    "values": [],
                },
            }
        )
        with self.assertRaises(load.Refused):
            registry.tag_members(server, "walls")


TAGS = {
    "walls": {"cobblestone_wall"},
    "fences": {"oak_fence", "nether_brick_fence"},
    "wooden_fences": {"oak_fence"},
    "fence_gates": set(),
}
FENCE_STATES = {**registry.KIND_STATES["fence"], "waterlogged": registry.BOOLEAN}


class BlockKind(unittest.TestCase):
    def test_a_pane_is_a_block_with_a_panes_states_that_is_no_fence(self):
        self.assertEqual(registry.block_kind("glass_pane", FENCE_STATES, TAGS), "pane")
        self.assertEqual(registry.block_kind("oak_fence", FENCE_STATES, TAGS), "wooden_fence")
        self.assertEqual(registry.block_kind("nether_brick_fence", FENCE_STATES, TAGS), "fence")
        self.assertIsNone(registry.block_kind("stone", {}, TAGS))

    def test_a_chest_is_a_block_whose_type_pairs_it(self):
        chest = {**registry.KIND_STATES["chest"], "waterlogged": registry.BOOLEAN}
        self.assertEqual(registry.block_kind("trapped_chest", chest, TAGS), "chest")
        ender = {"facing": chest["facing"], "waterlogged": registry.BOOLEAN}
        self.assertIsNone(registry.block_kind("ender_chest", ender, TAGS))
        slab = {"type": ["top", "bottom", "double"], "waterlogged": registry.BOOLEAN}
        self.assertIsNone(registry.block_kind("oak_slab", slab, TAGS))

    def test_a_tagged_block_without_its_kinds_states_is_refused(self):
        with self.assertRaises(load.Refused):
            registry.block_kind("cobblestone_wall", FENCE_STATES, TAGS)

    def test_dust_is_redstone_wire_whatever_order_its_values_come_in(self):
        power = {"power": [str(level) for level in range(16)]}
        dust = {**registry.KIND_STATES["redstone_dust"], **power}
        self.assertEqual(registry.block_kind("redstone_wire", dust, TAGS), "redstone_dust")
        reordered = {**{side: ["none", "side", "up"] for side in registry.SIDES}, **power}
        self.assertEqual(registry.block_kind("redstone_wire", reordered, TAGS), "redstone_dust")
        flat = {side: ["side", "none"] for side in registry.SIDES}
        self.assertIsNone(registry.block_kind("tripwire", flat, TAGS))

    def test_redstone_wire_without_dusts_states_is_refused(self):
        flat = {side: ["side", "none"] for side in registry.SIDES}
        with self.assertRaises(load.Refused):
            registry.block_kind("redstone_wire", flat, TAGS)


SOURCE_TAGS = {"buttons": {"oak_button"}, "pressure_plates": {"stone_pressure_plate"}}
FACING = {"facing": ["north", "east", "south", "west", "up", "down"]}


class DustFaces(unittest.TestCase):
    def test_a_signal_source_is_joined_on_every_side(self):
        every = registry.Lookup((), (("", ("north", "south", "west", "east")),))
        for name in ("oak_button", "stone_pressure_plate", "redstone_torch", "waxed_lightning_rod"):
            self.assertEqual(registry.dust_faces(name, {}, SOURCE_TAGS), every, name)
        self.assertIsNone(registry.dust_faces("stone", {}, SOURCE_TAGS))

    def test_a_repeater_is_joined_along_its_facing(self):
        faces = registry.dust_faces("repeater", {"facing": FACING["facing"][:4]}, SOURCE_TAGS)
        self.assertEqual(
            faces,
            registry.Lookup(
                ("facing",),
                (
                    ("east", ("west", "east")),
                    ("north", ("north", "south")),
                    ("south", ("north", "south")),
                    ("west", ("west", "east")),
                ),
            ),
        )

    def test_an_observer_is_joined_at_its_back(self):
        faces = registry.dust_faces("observer", FACING, SOURCE_TAGS)
        self.assertEqual(
            faces,
            registry.Lookup(
                ("facing",),
                (
                    ("down", ()),
                    ("east", ("west",)),
                    ("north", ("south",)),
                    ("south", ("north",)),
                    ("up", ()),
                    ("west", ("east",)),
                ),
            ),
        )


class DustNames(unittest.TestCase):
    def report(self, names) -> dict:
        return report({name: ({}, {}) for name in names})

    def test_a_report_holding_every_named_block_and_a_lightning_rod_passes(self):
        registry.check_dust_names(self.report((*registry.DUST_NAMED, "waxed_lightning_rod")))

    def test_a_report_missing_a_named_block_or_every_lightning_rod_is_refused(self):
        named = [name for name in registry.DUST_NAMED if name != "observer"]
        for names in ((*named, "lightning_rod"), registry.DUST_NAMED):
            with self.subTest(names=names), self.assertRaises(load.Refused):
                registry.check_dust_names(self.report(names))


def tagged_server() -> zipfile.ZipFile:
    """A server declaring the tags the rules read, over a few blocks."""
    tags = {
        "walls": ["minecraft:cobblestone_wall"],
        "fences": [],
        "wooden_fences": [],
        "fence_gates": ["minecraft:oak_fence_gate"],
        "wall_post_override": ["minecraft:torch"],
        "leaves": ["minecraft:oak_leaves"],
        "shulker_boxes": [],
        "buttons": [],
        "pressure_plates": [],
    }
    return archive(
        {f"data/minecraft/tags/block/{tag}.json": {"values": v} for tag, v in tags.items()}
    )


class ConnectionTable(unittest.TestCase):
    def test_each_block_is_read_with_its_kind_tags_faces_and_covered_parts(self):
        blocks = report(
            {
                "stone": ({}, {}),
                "oak_leaves": ({}, {}),
                "torch": ({}, {}),
                "lantern": ({"hanging": registry.BOOLEAN}, {"hanging": "false"}),
                "cobblestone_wall": (
                    registry.KIND_STATES["wall"],
                    {"east": "none", "north": "none", "south": "none", "west": "none", "up": "true"},
                ),
                "oak_fence_gate": (
                    registry.KIND_STATES["fence_gate"],
                    {"facing": "north", "in_wall": "false", "open": "false"},
                ),
            }
        )
        whole = answer(sturdy=registry.FACES, covers=registry.WALL_PARTS)
        answers = {
            "stone": lambda states: whole,
            "oak_leaves": lambda states: answer(covers=registry.WALL_PARTS),
            "torch": lambda states: answer(),
            "lantern": lambda states: answer(covers=("post",) * (states["hanging"] == "false")),
            "cobblestone_wall": lambda states: answer(covers=("post",) * (states["up"] == "true")),
            "oak_fence_gate": lambda states: answer(covers=("post",)),
        }
        every_part = registry.Lookup((), (("", registry.WALL_PARTS),))
        self.assertEqual(
            registry.connection_table(
                blocks,
                tagged_server(),
                [answers[name](states) for name, states in registry.java_states(blocks).rows],
            ),
            {
                "stone": registry.Joins(
                    None,
                    False,
                    False,
                    sturdy=registry.Lookup((), (("", registry.FACES),)),
                    covers=every_part,
                ),
                "oak_leaves": registry.Joins(None, True, False, sturdy=None, covers=every_part),
                "torch": registry.Joins(None, False, True, sturdy=None),
                "lantern": registry.Joins(
                    None,
                    False,
                    False,
                    sturdy=None,
                    covers=registry.Lookup(("hanging",), (("false", ("post",)), ("true", ()))),
                    defaults=(("hanging", "false"),),
                ),
                # What a connecting block covers is its connection states'.
                "cobblestone_wall": registry.Joins("wall", False, False, sturdy=None),
                "oak_fence_gate": registry.Joins(
                    "fence_gate",
                    False,
                    False,
                    sturdy=None,
                    defaults=(("facing", "north"), ("open", "false")),
                ),
            },
        )


class ConnectionsText(unittest.TestCase):
    def test_a_block_read_alike_at_two_versions_is_one_row_with_both(self):
        wall = registry.Joins("wall", False, False, None)
        slab = registry.Joins(
            None,
            False,
            False,
            sturdy=registry.Lookup(("type",), (("bottom", ("down",)), ("top", ("up",)))),
            covers=registry.Lookup(("type",), (("bottom", ("post",)), ("top", ()))),
            defaults=(("type", "bottom"),),
        )
        body = json.loads(
            registry.connections_text(
                {
                    "1.0": {"cobblestone_wall": wall, "oak_slab": slab},
                    "1.1": {"cobblestone_wall": wall, "tuff_wall": wall},
                }
            )
        )
        self.assertEqual(
            body["rows"],
            [
                {"mc_versions": ["1.0", "1.1"], "ids": ["cobblestone_wall"], "kind": "wall"},
                {
                    "mc_versions": ["1.0"],
                    "ids": ["oak_slab"],
                    "defaults": {"type": "bottom"},
                    "sturdy": {"reads": ["type"], "map": {"bottom": ["down"], "top": ["up"]}},
                    "covers": {"reads": ["type"], "map": {"bottom": ["post"], "top": []}},
                },
                {"mc_versions": ["1.1"], "ids": ["tuff_wall"], "kind": "wall"},
            ],
        )

    def test_the_faces_dust_joins_follow_the_whole_ones(self):
        lever = registry.Joins(
            None, False, False, None, dust=registry.Lookup((), (("", ("north", "east")),))
        )
        observer = registry.Joins(
            None,
            False,
            False,
            sturdy=registry.Lookup((), (("", ("down", "up")),)),
            defaults=(("facing", "south"),),
            dust=registry.Lookup(("facing",), (("north", ("south",)), ("south", ("north",)))),
        )
        body = json.loads(registry.connections_text({"1.0": {"lever": lever, "observer": observer}}))
        self.assertEqual(
            body["rows"],
            [
                {"mc_versions": ["1.0"], "ids": ["lever"], "dust": ["north", "east"]},
                {
                    "mc_versions": ["1.0"],
                    "ids": ["observer"],
                    "defaults": {"facing": "south"},
                    "sturdy": ["down", "up"],
                    "dust": {"reads": ["facing"], "map": {"north": ["south"], "south": ["north"]}},
                },
            ],
        )


# --- the conductor table ------------------------------------------------------------------------

class ConductorTable(unittest.TestCase):
    REPORT = report(
        {
            "stone": ({}, {}),
            "glass": ({}, {}),
            "oak_slab": (
                {"type": ["top", "bottom", "double"], "waterlogged": ["true", "false"]},
                {"type": "bottom", "waterlogged": "false"},
            ),
        }
    )

    def answers(self, bits: str) -> list[registry.Answer]:
        return [answer(bit == "1") for bit in bits]

    def test_a_block_is_read_with_the_fewest_properties_that_decide_whether_it_conducts(self):
        self.assertEqual(
            registry.conductor_table(self.REPORT, self.answers("10000011")),
            {
                "oak_slab": registry.Conduction(
                    registry.StateRule(
                        ("type",), (("bottom", False), ("double", True), ("top", False))
                    ),
                    (("type", "bottom"),),
                ),
                "stone": registry.Conduction(registry.StateRule((), (("", True),)), ()),
            },
        )

    def test_answers_that_are_not_one_per_state_are_refused(self):
        with self.assertRaises(load.Refused) as caught:
            registry.conductor_table(self.REPORT, self.answers("10"))
        self.assertEqual(str(caught.exception), "the probe answered 2 times for 8 block states")


class ConductorsText(unittest.TestCase):
    def test_a_block_that_conducts_alike_at_two_versions_is_one_row_with_both(self):
        every = registry.Conduction(registry.StateRule((), (("", True),)), ())
        slab = registry.Conduction(
            registry.StateRule(("type",), (("bottom", False), ("double", True), ("top", False))),
            (("type", "bottom"),),
        )
        body = json.loads(
            registry.conductors_text(
                {
                    "1.0": {"stone": every, "oak_slab": slab},
                    "1.1": {"stone": every, "oak_slab": slab, "tuff": every},
                }
            )
        )
        self.assertEqual(
            body,
            {
                "schema_version": 1,
                "namespace": "minecraft",
                "rows": [
                    {
                        "mc_versions": ["1.0", "1.1"],
                        "ids": ["oak_slab"],
                        "defaults": {"type": "bottom"},
                        "conducts": {
                            "reads": ["type"],
                            "map": {"bottom": False, "double": True, "top": False},
                        },
                    },
                    {"mc_versions": ["1.0", "1.1"], "ids": ["stone"]},
                    {"mc_versions": ["1.1"], "ids": ["tuff"]},
                ],
            },
        )


# --- the default states -------------------------------------------------------------------------


class DefaultStates(Case):
    def test_each_block_with_a_property_gives_its_default_state_in_name_order(self) -> None:
        defaults = registry.default_states(
            report(
                {
                    "stone": ({}, {}),
                    "oak_stairs": (STAIR_DOMAINS, STAIR_DEFAULT),
                    "lever": ({"powered": ["true", "false"]}, {"powered": "false"}),
                }
            )
        )
        self.assertEqual(
            defaults,
            {
                "lever": (("powered", "false"),),
                "oak_stairs": (
                    ("facing", "north"),
                    ("half", "bottom"),
                    ("shape", "straight"),
                    ("waterlogged", "false"),
                ),
            },
        )
        self.assertEqual(list(defaults), ["lever", "oak_stairs"])

    def test_a_block_whose_report_marks_no_default_is_refused(self) -> None:
        unmarked = report({"lever": ({"powered": ["true", "false"]}, {"powered": "neither"})})
        self.assertEqual(
            self.refusal(registry.default_states, unmarked),
            "the block report marks no state of `lever` as its default",
        )

    def test_a_block_whose_report_marks_two_defaults_is_refused(self) -> None:
        marked = report({"lever": ({"powered": ["true", "false"]}, {"powered": "false"})})
        for state in marked["minecraft:lever"]["states"]:
            state["default"] = True
        self.assertEqual(
            self.refusal(registry.default_states, marked),
            "the block report marks two states of `lever` as its default",
        )


LEVER = (("powered", "false"),)
SIGN_0 = (("rotation", "0"),)
SIGN_8 = (("rotation", "8"),)


class DefaultsText(unittest.TestCase):
    def test_blocks_sharing_a_default_state_at_the_same_versions_are_one_row(self) -> None:
        body = json.loads(
            registry.defaults_text(
                {
                    "1.0": {"lever": LEVER, "oak_sign": SIGN_0, "stone_button": LEVER},
                    "1.1": {"lever": LEVER, "oak_sign": SIGN_8, "stone_button": LEVER},
                }
            )
        )
        self.assertEqual(
            body,
            {
                "schema_version": 1,
                "namespace": "minecraft",
                "rows": [
                    {
                        "mc_versions": ["1.0", "1.1"],
                        "ids": ["lever", "stone_button"],
                        "defaults": {"powered": "false"},
                    },
                    {"mc_versions": ["1.0"], "ids": ["oak_sign"], "defaults": {"rotation": "0"}},
                    {"mc_versions": ["1.1"], "ids": ["oak_sign"], "defaults": {"rotation": "8"}},
                ],
            },
        )


class PackFiles(Case):
    """`pack_files` for a Java pack in a temporary `registry-data`."""

    FILES = {
        "data_versions": "data_versions.json",
        "blocks": "blocks.json",
        "connections": "connections.json",
        "conductors": "conductors.json",
        "defaults": "defaults.json",
    }

    def pack(self, files: dict[str, str]) -> Path:
        root = self.temporary_folder()
        pack = root / "registry-data" / "java"
        pack.mkdir(parents=True)
        manifest = {"schema_version": 1, "edition": "java", "files": files}
        (pack / "pack.json").write_text(json.dumps(manifest), encoding="utf-8")
        versions = {
            "schema_version": 3,
            "latest": "1.0",
            "versions": [{"mc_version": "1.0", "data_version": 1}],
        }
        (pack / "data_versions.json").write_text(json.dumps(versions), encoding="utf-8")
        self.patch(registry, "PACKS", root / "registry-data")
        return pack

    def extracted(self) -> registry.Extracted:
        return registry.Extracted(
            tables=[table("1.0", {"lever": {"powered": ["true", "false"]}})],
            maps={},
            connections={"1.0": {}},
            connection_sources=[],
            conductors={"1.0": {}},
            conductor_sources=[],
            defaults={"1.0": {"lever": LEVER}},
        )

    def test_a_java_pack_writes_its_default_states_beside_its_other_tables(self) -> None:
        pack = self.pack(self.FILES)
        files = registry.pack_files("java", self.extracted())
        self.assertEqual(
            sorted(path.name for path in files),
            [
                "blocks.json",
                "conductors.json",
                "connections.json",
                "data_versions.json",
                "defaults.json",
                "pack.json",
            ],
        )
        self.assertEqual(
            files[pack / "defaults.json"], registry.defaults_text({"1.0": {"lever": LEVER}})
        )

    def test_a_java_pack_that_names_no_defaults_file_is_refused(self) -> None:
        self.pack({k: v for k, v in self.FILES.items() if k != "defaults"})
        self.assertEqual(
            self.refusal(registry.pack_files, "java", self.extracted()),
            "java/pack.json names no `defaults` file",
        )


if __name__ == "__main__":
    unittest.main()
