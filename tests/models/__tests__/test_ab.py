import json
import struct
import sys
import tempfile
import unittest
import wave
import zlib
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import ab
from registry import registry


def box(x0, y0=0, x1=10, y1=10):
    return {"x0": x0, "y0": y0, "x1": x1, "y1": y1}


def png(width, height, rows, channels=3):
    """A PNG of `rows`, each a filter type and its filtered bytes."""

    def chunk(kind, body):
        checksum = zlib.crc32(kind + body)
        return struct.pack(">I", len(body)) + kind + body + struct.pack(">I", checksum)

    color = {1: 0, 3: 2, 4: 6}[channels]
    return (
        b"\x89PNG\r\n\x1a\n"
        + chunk(b"IHDR", struct.pack(">IIBBBBB", width, height, 8, color, 0, 0, 0))
        + chunk(b"IDAT", zlib.compress(b"".join(bytes([f, *row]) for f, row in rows)))
        + chunk(b"IEND", b"")
    )


class JsonComparisonsTest(unittest.TestCase):
    def test_every_json_output_has_a_comparison(self):
        binary = {"audio", "image", "image[]", "raster"}
        for kind, operation in registry().items():
            for name, output in operation["outputs"].items():
                if output["type"] not in binary:
                    with self.subTest(kind):
                        self.assertIn(name, ab.JSON_COMPARISONS)

    def test_empty_results_are_the_same(self):
        for name, document, expected in [
            ("beats", {"beats": [], "downbeats": []}, "same counts"),
            ("cameras", {"cameras": []}, "intrinsics max |Δ| 0"),
            ("caption", {"text": ""}, "same text"),
            ("classes", {"classes": []}, "same top class"),
            ("detections", {"detections": []}, "same labels"),
            ("embedding", {"vector": []}, "max |Δ| 0"),
            ("faces", {"faces": []}, "same count"),
            ("intrinsics", {"matrix": []}, "max |Δ| 0"),
            ("poses", {"poses": []}, "same people"),
            ("shots", {"shots": []}, "same count"),
            ("tracks", {"tracks": []}, "same objects and frames"),
            ("trajectories", {"trajectories": []}, "positions shift up to 0 px"),
            ("transcript", {"text": "", "language": None, "spans": []}, "same text"),
        ]:
            with self.subTest(name):
                result = ab.JSON_COMPARISONS[name](document, document)
                self.assertTrue(result.startswith(expected), result)

    def test_transcripts(self):
        def transcript(text="a b", language="en", start=0.0, spans=("a", "b")):
            return {
                "text": text,
                "language": language,
                "spans": [{"text": s, "start": start, "end": 1.0} for s in spans],
            }

        for other, expected in [
            (transcript(text="a c"), "text differs"),
            (transcript(language="ja"), "language en → ja"),
            (transcript(spans=("a b",)), "spans differ"),
            (transcript(start=0.02), "same text, spans shift up to 20 ms"),
        ]:
            self.assertEqual(ab.transcripts(transcript(), other), expected)

    def test_captions(self):
        self.assertEqual(ab.captions({"text": "a"}, {"text": "b"}), "text differs")

    def test_beats(self):
        base = {"beats": [0.5, 1.0], "downbeats": [0.5]}
        self.assertEqual(
            ab.beats(base, {"beats": [0.5], "downbeats": [0.5]}), "beats 2 → 1"
        )
        self.assertEqual(
            ab.beats(base, {"beats": [0.5, 1.01], "downbeats": [0.5]}),
            "same counts, times shift up to 10 ms",
        )

    def test_detections(self):
        def found(*labels, x0=0, score=0.5):
            return {
                "detections": [
                    {"label": label, "box": box(x0), "score": score} for label in labels
                ]
            }

        self.assertEqual(
            ab.detections(found("cat"), found("cat", "dog")),
            "labels differ (1 → 2 detections)",
        )
        self.assertEqual(
            ab.detections(found("cat"), found("cat", x0=3, score=0.75)),
            "same labels, boxes shift up to 3 px, scores up to 0.25",
        )

    def test_shots(self):
        base = {"shots": [{"start": 0, "end": 10}]}
        self.assertEqual(ab.shots(base, {"shots": []}), "1 → 0 shots")
        self.assertEqual(
            ab.shots(base, {"shots": [{"start": 0, "end": 12}]}),
            "same count, shift up to 2 frames",
        )

    def test_tracks(self):
        def track(frame=0, x0=0):
            boxes = [{"frame": frame, "box": box(x0)}]
            return {"tracks": [{"id": 1, "label": "cat", "boxes": boxes}]}

        self.assertEqual(
            ab.tracks(track(), track(frame=1)),
            "1 → 1 tracks, different objects or frames",
        )
        self.assertEqual(
            ab.tracks(track(), track(x0=4)),
            "same objects and frames, boxes shift up to 4 px",
        )

    def test_poses_shift_only_by_the_keypoints_found_in_both(self):
        def pose(*points):
            keypoints = [{"x": x, "y": 0, "score": score} for x, score in points]
            return {"poses": [{"keypoints": keypoints}]}

        self.assertEqual(ab.poses(pose(), {"poses": []}), "1 → 0 people")
        self.assertEqual(ab.poses(pose((0, 1)), pose()), "1 → 0 keypoints")
        self.assertEqual(
            ab.poses(pose((0, 1), (0, 0)), pose((2, 1), (90, 0.5))),
            "same people, keypoints shift up to 2 px, scores up to 0.5",
        )

    def test_faces(self):
        def face(x0=0, x=0, score=0.5):
            return {
                "faces": [
                    {"box": box(x0), "landmarks": [{"x": x, "y": 0}], "score": score}
                ]
            }

        self.assertEqual(ab.faces(face(), {"faces": []}), "1 → 0 faces")
        self.assertEqual(
            ab.faces(face(), face(x0=1, x=2.5, score=0.75)),
            "same count, boxes shift up to 1 px, landmarks up to 2.5 px, scores up to 0.25",
        )

    def test_classes(self):
        def scores(**classes):
            ranked = sorted(classes.items(), key=lambda item: -item[1])
            return {"classes": [{"label": k, "score": v} for k, v in ranked]}

        base = scores(cat=0.75, dog=0.25)
        self.assertEqual(ab.classes(base, scores(cat=1)), "labels differ")
        self.assertEqual(
            ab.classes(base, scores(cat=0.25, dog=0.75)),
            "top class differs, scores shift up to 0.5",
        )

    def test_trajectories(self):
        def points(*positions):
            return {
                "trajectories": [
                    {
                        "positions": [
                            {"x": x, "y": 0, "visible": seen} for x, seen in positions
                        ]
                    }
                ]
            }

        base = points((0, True), (1, True))
        self.assertEqual(ab.trajectories(base, points((0, True))), "2 → 1 positions")
        self.assertEqual(
            ab.trajectories(base, points((0, True), (3, False))),
            "positions shift up to 2 px, visibility differs in 1 of 2",
        )

    def test_float_difference(self):
        nan, inf = float("nan"), float("inf")
        self.assertEqual(ab.float_difference([1], [1, 2]), "1 → 2 values")
        self.assertEqual(
            ab.float_difference([1, nan, inf], [1.5, nan, inf]), "max |Δ| 0.5"
        )
        self.assertEqual(
            ab.float_difference([nan, inf], [1, -inf]),
            "max |Δ| 0, 2 non-finite values differ",
        )
        self.assertEqual(
            ab.numbers({"matrix": [[1, 2], [3, 4]]}, {"matrix": [[1, 2], [3, 6]]}),
            "max |Δ| 2",
        )


class CompareTest(unittest.TestCase):
    def setUp(self):
        directory = tempfile.TemporaryDirectory()
        self.addCleanup(directory.cleanup)
        self.root = Path(directory.name)

    def pair(self, name, base, head):
        paths = []
        for label, data in (("base", base), ("head", head)):
            path = self.root / label / name
            path.parent.mkdir(exist_ok=True)
            path.write_bytes(data)
            paths.append([path])
        return paths

    def test_identical_files_and_different_counts(self):
        base, head = self.pair("a.json", b"{}", b"{}")
        self.assertEqual(ab.compare(base, head), "identical")
        self.assertEqual(ab.compare(base, []), "1 → 0 items")

    def test_json_is_compared_by_the_name_of_its_output(self):
        for name, expected in [
            ("caption.json", "text differs"),
            ("unknown.json", "bytes differ (13 → 14 B)"),
        ]:
            pair = self.pair(name, b'{"text": "a"}', b'{"text": "bc"}')
            self.assertEqual(ab.compare(*pair), expected)

    def test_png_pixels_undoes_every_filter(self):
        rows = [
            (0, [10, 20, 30, 40, 50, 60]),
            (1, [10, 20, 30, 30, 30, 30]),
            (2, [1, 1, 1, 1, 1, 1]),
            (3, [5, 10, 15, 15, 15, 15]),
            (4, [1, 1, 1, 1, 1, 1]),
        ]
        ((path,), _) = self.pair("a.png", png(2, 5, rows), b"")
        shape, pixels = ab.png_pixels(path)
        self.assertEqual(shape, (2, 5, 3))
        self.assertEqual(
            [list(pixels[y * 6 : y * 6 + 6]) for y in range(5)],
            [
                [10, 20, 30, 40, 50, 60],
                [10, 20, 30, 40, 50, 60],
                [11, 21, 31, 41, 51, 61],
                [10, 20, 30, 40, 50, 60],
                [11, 21, 31, 41, 51, 61],
            ],
        )

    def test_pngs(self):
        base = png(1, 1, [(0, [0, 0, 0])])
        for head, expected in [
            (png(1, 1, [(1, [0, 0, 0])]), "identical pixels"),
            (png(1, 1, [(0, [255, 255, 255])]), "PSNR 0.0 dB"),
            (png(1, 2, [(0, [0, 0, 0])] * 2), "size differs"),
        ]:
            self.assertEqual(ab.compare(*self.pair("a.png", base, head)), expected)

    def test_wavs(self):
        def wav(*samples):
            path = self.root / "sound.wav"
            with wave.open(str(path), "wb") as writer:
                writer.setparams((1, 2, 8000, 0, "NONE", ""))
                writer.writeframes(struct.pack(f"<{len(samples)}h", *samples))
            return path.read_bytes()

        base = wav(100, -100)
        for head, expected in [
            (wav(110, -90), "SNR 20.0 dB"),
            (wav(100), "length differs"),
        ]:
            self.assertEqual(ab.compare(*self.pair("a.wav", base, head)), expected)

    def test_rasters(self):
        pair = self.pair("a.f32", struct.pack("<2f", 0, 1), struct.pack("<2f", 0, 3))
        self.assertEqual(ab.compare(*pair), "max |Δ| 2")


class FractionProblemsTest(unittest.TestCase):
    def test_a_growing_fraction_has_none(self):
        timeline = [
            (0, "queued", None),
            (1, "running", 0.1),
            (5, "running", 0.9),
            (6, "succeeded", 1),
        ]
        self.assertEqual(ab.fraction_problems(timeline, audio=False), [])

    def test_problems(self):
        for running, audio, expected in [
            ([(0, 0.5), (1, 0.4)], False, ["running decreases"]),
            ([(0, None), (1, None)], False, ["running stays null"]),
            ([(0, None), (1, None)], True, []),
            ([(0, 0.1), (1, 0.99)], False, ["running passes 0.95 at 10% of its time"]),
        ]:
            timeline = [(at, "running", fraction) for at, fraction in running]
            timeline.append((10, "succeeded", 1))
            self.assertEqual(ab.fraction_problems(timeline, audio), expected)


class RequestTest(unittest.TestCase):
    def test_uploads_are_found_at_any_depth(self):
        inputs = {
            "images": [{"upload": "a"}],
            "videos": [{"frames": [{"upload": "b"}]}],
        }
        self.assertEqual(list(ab.uploads(inputs)), ["a", "b"])

    def test_cases_are_selected_by_family_or_name(self):
        self.assertEqual(ab.select(["krea2/generate"]), ["krea2/generate"])
        family = ab.select(["stable_audio"])
        self.assertTrue(family)
        self.assertTrue(all(name.startswith("stable_audio/") for name in family))
        self.assertEqual(ab.select(["cross-engine"]), list(ab.CROSS_ENGINES))
        with self.assertRaisesRegex(SystemExit, "unknown case: missing"):
            ab.select(["missing"])

    def test_a_cached_result_needs_the_same_key(self):
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / "cache.json"
            key = ab.cache_key({"backend": "cpu"}, {"kind": "a"})
            self.assertIsNone(ab.load_cached(path, key))
            ab.store_cached(path, key, {"seconds": 1})
            self.assertEqual(ab.load_cached(path, key), {"seconds": 1})
            other = ab.cache_key({"backend": "cpu"}, {"kind": "b"})
            self.assertIsNone(ab.load_cached(path, other))
            self.assertIsNone(ab.cache_key(None, {"kind": "a"}))
            self.assertIsNone(ab.load_cached(path, None))
            self.assertIn("result", json.loads(path.read_text()))


if __name__ == "__main__":
    unittest.main()
