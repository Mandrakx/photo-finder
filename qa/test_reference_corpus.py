import io
import json
import struct
import subprocess
import sys
import unittest
import zipfile
import zlib
from datetime import datetime
from pathlib import Path

from reference_corpus import CORPUS, reference_images


MANIFEST = json.loads((CORPUS / "manifest.json").read_text(encoding="utf-8"))


def _chunks(data):
    pos = 8
    while pos < len(data):
        length, kind = struct.unpack_from(">I4s", data, pos)
        end = pos + 8 + length
        payload = data[pos + 8 : end]
        checksum = struct.unpack_from(">I", data, end)[0]
        if checksum != zlib.crc32(kind + payload):
            raise ValueError(f"Bad PNG checksum: {kind!r}")
        yield kind, payload
        pos = end + 4


def _tags(tiff, offset):
    count = struct.unpack_from("<H", tiff, offset)[0]
    return {
        tag: value for tag, _, _, value in (
            struct.unpack_from("<HHII", tiff, offset + 2 + i * 12) for i in range(count)
        )
    }


def _coordinate(tiff, offset):
    degrees, deg_den, minutes, min_den, seconds, sec_den = struct.unpack_from("<6I", tiff, offset)
    return degrees / deg_den + minutes / min_den / 60 + seconds / sec_den / 3600


class ReferenceCorpusTest(unittest.TestCase):
    def test_committed_pngs_match_generator_and_expected_exif(self):
        generated = reference_images()
        declared = {photo["path"] for photo in MANIFEST["photos"]}
        self.assertEqual(len(declared), len(MANIFEST["photos"]))
        self.assertEqual(declared, generated.keys())
        actual = {
            entry.relative_to(CORPUS).as_posix()
            for entry in (CORPUS / "sources").rglob("*")
            if entry.is_file()
        }
        self.assertEqual(actual, declared)
        for photo in MANIFEST["photos"]:
            with self.subTest(photo=photo["photo_id"]):
                data = (CORPUS / photo["path"]).read_bytes()
                self.assertEqual(data, generated[photo["path"]])
                self.assertTrue(data.startswith(b"\x89PNG\r\n\x1a\n"))
                chunks = dict(_chunks(data))
                width, height, depth, color, *_ = struct.unpack(">IIBBBBB", chunks[b"IHDR"])
                self.assertEqual((width, height), (photo["image"]["width"], photo["image"]["height"]))
                self.assertEqual((depth, color), (8, 2))
                self.assertEqual(len(zlib.decompress(chunks[b"IDAT"])), (width * 3 + 1) * height)
                self.assertEqual(chunks[b"IEND"], b"")
                tiff = chunks[b"eXIf"]
                self.assertEqual(tiff[:4], b"II*\0")
                ifd0 = _tags(tiff, struct.unpack_from("<I", tiff, 4)[0])
                self.assertEqual(ifd0[0x0112], photo["image"]["orientation"])
                datetime_offset = _tags(tiff, ifd0[0x8769])[0x9003]
                self.assertEqual(tiff[datetime_offset : datetime_offset + 20].rstrip(b"\0").decode("ascii"),
                                 photo["exif"]["date_time_original"])
                gps = photo["exif"]["gps"]
                if gps is None:
                    self.assertNotIn(0x8825, ifd0)
                else:
                    tags = _tags(tiff, ifd0[0x8825])
                    self.assertEqual((tags[1], tags[3]), (ord("N"), ord("W")))
                    self.assertAlmostEqual(_coordinate(tiff, tags[2]), gps["latitude"])
                    self.assertAlmostEqual(-_coordinate(tiff, tags[4]), gps["longitude"])

    def test_expected_scenarios_reference_declared_photos(self):
        by_id = {photo["photo_id"]: photo for photo in MANIFEST["photos"]}
        people = {person["person_id"] for person in MANIFEST["people"]}
        sources = {source["source_id"]: source for source in MANIFEST["sources"]}
        for photo in by_id.values():
            path = Path(photo["path"])
            self.assertEqual(path.parent.as_posix(), sources[photo["source_id"]]["directory"])
            self.assertTrue(people.issuperset(photo["fixture_labels"]["person_ids"]))

        scenario = MANIFEST["scenarios"]["search"]
        self.assertTrue(people.issuperset(scenario["ambiguous_person_ids"]))
        self.assertEqual(len(set(scenario["ambiguous_person_ids"])), 2)

        def photos_matching(person_ids, dates):
            matches = []
            for photo in by_id.values():
                labels = photo["fixture_labels"]
                date = datetime.strptime(photo["exif"]["date_time_original"], "%Y:%m:%d %H:%M:%S").date().isoformat()
                if (set(person_ids).issubset(labels["person_ids"])
                        and set(scenario["objects"]).issubset(labels["objects"])
                        and labels["place_id"] == scenario["place_id"]
                        and (dates is None or dates["start"] <= date < dates["end"])):
                    matches.append(photo["photo_id"])
            return matches

        self.assertCountEqual(
            photos_matching(scenario["unambiguous_person_ids"], scenario["dates"]),
            scenario["expected_before_confirmation"],
        )
        self.assertCountEqual(
            photos_matching(scenario["confirmed_person_ids"], scenario["dates"]),
            scenario["expected_after_confirmation"],
        )
        self.assertCountEqual(photos_matching(scenario["confirmed_person_ids"], None),
                              scenario["expected_after_removing_dates"])
        missing = MANIFEST["scenarios"]["missing_gps"]
        self.assertIsNone(by_id[missing["photo_id"]]["exif"]["gps"])
        self.assertIsNone(missing["expected_extracted_gps"])
        self.assertIsNone(missing["expected_inferred_place"])
        network = MANIFEST["scenarios"]["network"]
        photo = by_id[network["correct_place"]["photo_id"]]
        self.assertEqual(photo["source_id"], network["source_id"])
        self.assertEqual(sources[photo["source_id"]]["role"], "smb_test")
        disconnected = network["expected_after_disconnect"]
        self.assertEqual(disconnected["photo_id"], photo["photo_id"])
        self.assertEqual(disconnected["place_id"], network["correct_place"]["place_id"])
        self.assertEqual(disconnected["availability"], "source_offline")
        self.assertTrue(disconnected["cached_thumbnail_visible"])

    def test_archive_contains_only_the_manifest_and_synthetic_images(self):
        script = Path(__file__).with_name("reference_corpus.py")
        command = [sys.executable, "-B", str(script), "--archive"]
        payload = subprocess.check_output(command, timeout=10)
        self.assertEqual(payload, subprocess.check_output(command, timeout=10))
        with zipfile.ZipFile(io.BytesIO(payload)) as archive:
            self.assertCountEqual(archive.namelist(), ["manifest.json", *reference_images()])
            for member in archive.infolist():
                self.assertEqual(member.date_time, (1980, 1, 1, 0, 0, 0))
                self.assertEqual(member.create_system, 3)
            self.assertEqual(json.loads(archive.read("manifest.json")), MANIFEST)
            for name, image in reference_images().items():
                self.assertEqual(archive.read(name), image)
