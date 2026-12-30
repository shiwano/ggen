import contextlib
import io
import tarfile
import tempfile
import unittest
import zipfile
from pathlib import Path
from unittest import mock

from scripts import image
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


class FindArchiveTest(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.enterContext(contextlib.chdir(temp.name))
        self.enterContext(contextlib.redirect_stderr(io.StringIO()))
        self.head = "a" * 40
        self.enterContext(mock.patch.object(image, "git", lambda *_: self.head))
        self.fetched = []

        def fetch(archive, head, backend, arch):
            self.fetched.append(head)
            archive.write_text(head)

        self.fetch = self.enterContext(mock.patch.object(image, "fetch", side_effect=fetch))

    def test_a_download_is_reused_only_for_its_commit(self):
        first = image.find_archive("cpu", "amd64")
        self.assertEqual(image.find_archive("cpu", "amd64"), first)
        self.assertEqual(self.fetched, ["a" * 40])
        self.head = "b" * 40
        self.assertEqual(image.find_archive("cpu", "amd64").read_text(), self.head)
        self.assertEqual(self.fetched, ["a" * 40, "b" * 40])

    def test_a_placed_archive_is_used(self):
        placed = image.archive_path("cpu", "amd64")
        placed.parent.mkdir()
        placed.write_text("placed")
        self.assertEqual(image.find_archive("cpu", "amd64"), placed)
        self.assertEqual(self.fetched, [])

    def test_a_failed_download_leaves_no_archive(self):
        self.fetch.side_effect = SystemExit("sha256 mismatch")
        with self.assertRaises(SystemExit):
            image.find_archive("cpu", "amd64")
        self.assertEqual(list(image.FETCHED.iterdir()), [])


if __name__ == "__main__":
    unittest.main()
