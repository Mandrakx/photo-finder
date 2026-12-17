import unittest

from labels_fr import LABELS_FR, SLUGS, SLUG_TO_ID, check_labels, label_fr


class LabelsFrTest(unittest.TestCase):
    def test_table_complete_et_propre(self):
        self.assertEqual(check_labels(), [])
        self.assertEqual(len(LABELS_FR), 80)

    def test_identifiants_connus_des_evaluations(self):
        for class_id, slug in {41: "cup", 44: "spoon", 59: "bed", 0: "person", 3: "motorbike", 4: "aeroplane", 15: "cat",
                               60: "diningtable", 69: "oven"}.items():
            self.assertEqual(SLUGS[class_id], slug)
            self.assertEqual(SLUG_TO_ID[slug], class_id)
        self.assertEqual((label_fr(0), label_fr(15), label_fr(4)), ("personne", "chat", "avion"))

    def test_controle_detecte_les_defauts(self):
        for i, fr in {1: "", 2: "Voiture", 3: "moto ", 4: "voiture", 6: "trains",
                      7: "e\u0301le\u0301phant"}.items():
            bad = {**LABELS_FR, i: fr}
            self.assertTrue(check_labels(bad), fr)
        del_one = {k: v for k, v in LABELS_FR.items() if k != 79}
        self.assertTrue(check_labels(del_one))

    def test_traduction_modifiable_sans_changer_l_identifiant(self):
        retouche = {**LABELS_FR, 15: "minou"}
        self.assertEqual(label_fr(15, retouche), "minou")
        self.assertEqual(SLUG_TO_ID["cat"], 15)
        self.assertEqual(SLUGS[15], "cat")
        self.assertEqual(check_labels(retouche), [])


if __name__ == "__main__":
    unittest.main()
