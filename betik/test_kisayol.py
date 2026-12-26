import unittest

from kisayol import YOL, gvariant_metni, listeyi_coz, yol_cikar, yol_ekle

PANO = YOL.replace("tebesir", "pano")


class KisayolTesti(unittest.TestCase):
    def test_liste(self):
        self.assertEqual(listeyi_coz("@as []"), [])
        self.assertEqual(listeyi_coz(f"['{PANO}']"), [PANO])

    def test_baska_kisayollar_korunur(self):
        self.assertEqual(yol_ekle([PANO]), [PANO, YOL])
        self.assertEqual(yol_ekle([PANO, YOL]), [PANO, YOL])
        self.assertEqual(yol_cikar([PANO, YOL]), [PANO])

    def test_bosluklu_yol(self):
        self.assertEqual(gvariant_metni("'/a b/t'"), "'\\'/a b/t\\''")


if __name__ == "__main__":
    unittest.main()
