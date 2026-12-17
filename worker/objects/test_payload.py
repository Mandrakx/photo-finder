"""payload_json des zones d'objets : validation, aller-retour, forme de ZONES (CAT-007)."""

import unittest

from payload import from_payload_json, to_payload_json
from regions import regions

# Copie de la constante ZONES de crates/catalog/tests/object_regions.rs.
ZONES = ('[{"x":0.25,"y":0.5,"width":0.125,"height":0.25,"score":0.875,"class_id":0,'
         '"label_fr":"personne","model_id":"synthetic-objects","model_version":"v1","content_id":"c1"},'
         '{"x":0.5,"y":0.0,"width":0.5,"height":0.5,"score":0.5,"class_id":2,"label_fr":"voiture",'
         '"model_id":"synthetic-objects","model_version":"v1","content_id":"c1"}]')


def zone(**kw):
    z = {"x": 0.1, "y": 0.2, "width": 0.3, "height": 0.4, "score": 0.9, "class_id": 0,
         "label_fr": "personne", "model_id": "m", "model_version": "v1", "content_id": "c1"}
    z.update(kw)
    return z


class PayloadTest(unittest.TestCase):
    def test_matches_catalog_zones_shape(self):
        self.assertEqual(to_payload_json(from_payload_json(ZONES)), ZONES)

    def test_round_trip_from_regions(self):
        dets = [{"class_id": 0, "score": 0.875, "xyxy_pixels": [160, 240, 240, 360]},
                {"class_id": 2, "score": 0.5, "xyxy_pixels": [320, 0, 640, 240]}]
        zs = regions(dets, 640, 480, "synthetic-objects", "v1", "c1")
        self.assertEqual(from_payload_json(to_payload_json(zs)), zs)

    def test_empty_list_is_valid(self):
        self.assertEqual(to_payload_json([]), "[]")
        self.assertEqual(from_payload_json("[]"), [])

    def test_rejects_out_of_range(self):
        for bad in (zone(score=1.1), zone(score=-0.1), zone(x=-0.01), zone(width=0.0),
                    zone(score=float("nan")), zone(score=True), zone(x=0.8, width=0.3),
                    zone(y=0.7, height=0.4)):
            with self.assertRaises(ValueError, msg=bad):
                to_payload_json([bad])

    def test_rejects_missing_provenance_or_label(self):
        for k in ("model_id", "model_version", "content_id", "label_fr"):
            z = zone()
            del z[k]
            with self.assertRaises(ValueError):
                to_payload_json([z])
            with self.assertRaises(ValueError):
                to_payload_json([zone(**{k: " "})])

    def test_rejects_non_integer_class_id(self):
        for bad in (1.0, "1", True, None):
            with self.assertRaises(ValueError):
                to_payload_json([zone(class_id=bad)])

    def test_reload_revalidates(self):
        with self.assertRaises(ValueError):
            from_payload_json('[{"x":2}]')


if __name__ == "__main__":
    unittest.main()
