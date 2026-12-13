import json
import sqlite3
import unittest
from contextlib import closing
from pathlib import Path


CATALOG = Path(__file__).resolve().parents[1]
SCHEMA = (CATALOG / "migrations/0001_initial.sql").read_text(encoding="utf-8")
EXAMPLE = json.loads(
    (CATALOG.parents[1] / "contracts/v1/examples/entities.json").read_text(encoding="utf-8")
)


class CatalogSchemaTests(unittest.TestCase):
    def setUp(self):
        self.db = self.enterContext(closing(sqlite3.connect(":memory:")))
        self.db.execute("PRAGMA foreign_keys = ON")
        self.db.executescript(SCHEMA)
        self.db.executemany(
            "INSERT INTO sources VALUES (:source_id, 'D:/Source-fictive', 'local')",
            EXAMPLE["sources"],
        )
        self.db.executemany(
            "INSERT INTO photos VALUES (:photo_id, :annotation_revision)", EXAMPLE["photos"]
        )
        self.db.executemany(
            "INSERT INTO contents VALUES (:content_id, 12, zeroblob(32))", EXAMPLE["contents"]
        )
        self.db.executemany(
            """INSERT INTO files VALUES (
                :file_id, :photo_id, :source_id, :content_id,
                :file_id || '.jpg', :file_id || '.jpg', :file_revision
            )""",
            EXAMPLE["files"],
        )
        self.db.executemany(
            """INSERT INTO analyses VALUES (
                :analysis_id, :content_id, :kind, :model_id, :model_version, '{"scene":"foret"}'
            )""",
            EXAMPLE["analyses"],
        )
        self.db.executemany(
            "INSERT INTO corrections VALUES (:correction_id, :photo_id, :field, :value_json)",
            [dict(row, value_json=json.dumps(row["value"])) for row in EXAMPLE["corrections"]],
        )
        self.db.commit()

    def test_duplicates_share_an_analysis_and_keep_distinct_annotations(self):
        rows = self.db.execute(
            """SELECT f.relative_path, f.photo_id, a.analysis_id, json_extract(c.value_json, '$')
               FROM files AS f
               JOIN analyses AS a ON a.content_id = f.content_id
               JOIN corrections AS c ON c.photo_id = f.photo_id AND c.field = 'title'
               ORDER BY f.relative_path"""
        ).fetchall()
        self.assertEqual(
            rows,
            [
                ("f1.jpg", "p1", "a1", "Randonnée en été"),
                ("f2.jpg", "p2", "a1", "Copie pour l’album"),
            ],
        )
        self.db.execute(
            "UPDATE corrections SET value_json = json_quote('Titre corrigé') WHERE photo_id = 'p1'"
        )
        self.assertEqual(
            self.db.execute(
                "SELECT json_extract(value_json, '$') FROM corrections WHERE photo_id = 'p2'"
            ).fetchone(),
            ("Copie pour l’album",),
        )

    def test_keeps_file_metadata_analyses_and_manual_values_separate(self):
        self.db.execute(
            "INSERT INTO file_metadata VALUES ('f1', 2, '2026-01-02T03:04:05', 45, 5, '{\"title\":\"extrait\"}')"
        )
        self.db.execute("INSERT INTO places VALUES ('l1', 'Lieu GPS fictif', 'FR', NULL, NULL)")
        self.db.execute("INSERT INTO places VALUES ('l2', 'Lieu choisi', NULL, NULL, NULL)")
        self.db.execute("INSERT INTO file_places VALUES ('f1', 2, 'l1')")
        self.db.execute("INSERT INTO photo_place_overrides VALUES ('p1', 'l2')")
        self.db.execute("INSERT INTO photo_place_overrides VALUES ('p2', NULL)")
        self.db.executemany("INSERT INTO people VALUES (?, 'Camille')", [("person-1",), ("person-2",)])
        self.db.execute("INSERT INTO photo_people VALUES ('p1', 'person-1')")
        row = self.db.execute(
            """SELECT json_extract(m.extracted_json, '$.title'), json_extract(a.payload_json, '$.scene'),
                      json_extract(c.value_json, '$'), g.place_id, o.place_id, p.person_id
               FROM files AS f
               JOIN file_metadata AS m USING (file_id, file_revision)
               JOIN analyses AS a ON a.content_id = f.content_id
               JOIN corrections AS c ON c.photo_id = f.photo_id AND c.field = 'title'
               JOIN file_places AS g USING (file_id, file_revision)
               JOIN photo_place_overrides AS o ON o.photo_id = f.photo_id
               JOIN photo_people AS p ON p.photo_id = f.photo_id
               WHERE f.file_id = 'f1'"""
        ).fetchone()
        self.assertEqual(row, ("extrait", "foret", "Randonnée en été", "l1", "l2", "person-1"))
        self.assertEqual(
            self.db.execute(
                "SELECT place_id FROM photo_place_overrides WHERE photo_id = 'p2'"
            ).fetchone(),
            (None,),
        )

    def test_rejects_bad_locations_or_references_and_stale_metadata(self):
        for path in ("", "/photo.jpg", "D:/photo.jpg", "d/../photo.jpg", "d//photo.jpg", "d\\photo.jpg"):
            with self.subTest(path=path), self.assertRaises(sqlite3.IntegrityError):
                self.db.execute("UPDATE files SET relative_path = ? WHERE file_id = 'f1'", (path,))
        with self.assertRaises(sqlite3.IntegrityError):
            self.db.execute("UPDATE files SET location_key = 'f2.jpg' WHERE file_id = 'f1'")
        with self.assertRaises(sqlite3.IntegrityError):
            self.db.execute("UPDATE files SET relative_path = 'f2.jpg' WHERE file_id = 'f1'")
        with self.assertRaises(sqlite3.IntegrityError):
            self.db.execute("UPDATE files SET content_id = 'missing' WHERE file_id = 'f1'")
        with self.assertRaises(sqlite3.IntegrityError):
            self.db.execute("INSERT INTO file_metadata (file_id, file_revision) VALUES ('f1', 1)")
        with self.assertRaises(sqlite3.IntegrityError):
            self.db.execute("INSERT INTO file_metadata (file_id, file_revision, latitude) VALUES ('f1', 2, 45)")
        self.assertEqual(self.db.execute("PRAGMA foreign_key_check").fetchall(), [])

    def test_keeps_analyses_by_model_version_and_contents_without_a_hash(self):
        with self.assertRaises(sqlite3.IntegrityError):
            self.db.execute("INSERT INTO contents VALUES ('duplicate-fingerprint', 12, zeroblob(32))")
        self.db.executemany("INSERT INTO contents VALUES (?, 12, NULL)", [("unknown-a",), ("unknown-b",)])
        with self.assertRaises(sqlite3.IntegrityError):
            self.db.execute(
                "INSERT INTO analyses VALUES ('a2', 'c1', 'scene', 'synthetic-scene-model', '1', '{}')"
            )
        self.db.execute("INSERT INTO analyses VALUES ('a2', 'c1', 'scene', 'synthetic-scene-model', '2', '{}')")
        self.assertEqual(self.db.execute("SELECT count(*) FROM analyses WHERE content_id = 'c1'").fetchone(), (2,))
        self.assertEqual(self.db.execute("SELECT count(*) FROM corrections").fetchone(), (2,))

    def test_revises_a_file_in_a_transaction_without_losing_photo_annotations(self):
        self.db.execute("INSERT INTO file_metadata (file_id, file_revision) VALUES ('f1', 2)")
        self.db.execute("INSERT INTO places (place_id, label) VALUES ('l1', 'Lieu GPS fictif')")
        self.db.execute("INSERT INTO file_places VALUES ('f1', 2, 'l1')")
        self.db.commit()
        with self.db:
            self.db.execute("DELETE FROM file_metadata WHERE file_id = 'f1'")
            self.db.execute("UPDATE files SET file_revision = 3 WHERE file_id = 'f1'")
            self.db.execute("INSERT INTO file_metadata (file_id, file_revision) VALUES ('f1', 3)")

        self.assertEqual(self.db.execute("SELECT file_revision FROM file_metadata").fetchall(), [(3,)])
        self.assertEqual(self.db.execute("SELECT count(*) FROM file_places").fetchone(), (0,))
        self.assertEqual(self.db.execute("SELECT photo_id FROM files WHERE file_id = 'f1'").fetchone(), ("p1",))
        self.assertEqual(self.db.execute("SELECT count(*) FROM corrections WHERE photo_id = 'p1'").fetchone(), (1,))
