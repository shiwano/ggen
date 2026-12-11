import tarfile
import tempfile
import unittest
import zipfile
from pathlib import Path

from scripts.image import layer


class LayerTest(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.root = Path(self.temp.name)
        self.addCleanup(self.temp.cleanup)
        self.archive = self.root / "ggen.zip"
        with zipfile.ZipFile(self.archive, "w") as packed:
            packed.writestr(zipfile.ZipInfo("lib/libstable-diffusion.so"), b"lib")
            binary = zipfile.ZipInfo("bin/ggen")
            binary.external_attr = 0o100755 << 16
            packed.writestr(binary, b"binary")
        self.licenses = self.root / "licenses"
        (self.licenses / "cuda").mkdir(parents=True)
        (self.licenses / "cuda" / "LICENSE.txt").write_text("cuda")
        self.license = self.root / "LICENSE"
        self.license.write_text("MIT")

    def build(self, name):
        out = self.root / name
        layer(self.archive, self.licenses, self.license, out)
        return out

    def test_layer_is_reproducible(self):
        self.assertEqual(self.build("a.tar").read_bytes(), self.build("b.tar").read_bytes())

    def test_layer_contents(self):
        with tarfile.open(self.build("layer.tar")) as tar:
            members = {m.name: m for m in tar.getmembers()}
        self.assertEqual(sorted(members), [
            "models", "opt", "opt/ggen", "opt/ggen/LICENSE", "opt/ggen/bin", "opt/ggen/bin/ggen",
            "opt/ggen/lib", "opt/ggen/lib/libstable-diffusion.so", "opt/ggen/licenses",
            "opt/ggen/licenses/cuda", "opt/ggen/licenses/cuda/LICENSE.txt", "out",
        ])
        for name in ("models", "out"):
            self.assertTrue(members[name].isdir())
            self.assertEqual(members[name].mode, 0o777)
        self.assertEqual(members["opt/ggen/bin/ggen"].mode, 0o755)
        self.assertEqual(members["opt/ggen/lib/libstable-diffusion.so"].mode, 0o644)
        self.assertTrue(all(m.mtime == 0 and m.uid == 0 and m.gid == 0 for m in members.values()))


if __name__ == "__main__":
    unittest.main()
