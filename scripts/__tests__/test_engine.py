import unittest

from scripts.engine import (
    readme_line,
    repo_name,
    update_build_rs,
    update_readme,
    web_url,
)

REV = "25168e5e7ed004ebe3de90a877b0b1bd98217a91"


class EngineTest(unittest.TestCase):
    def test_web_url(self):
        for url in (
            "git@github.com:leejet/stable-diffusion.cpp.git",
            "ssh://git@github.com/leejet/stable-diffusion.cpp.git",
            "https://github.com/leejet/stable-diffusion.cpp.git",
            "https://github.com/leejet/stable-diffusion.cpp",
        ):
            with self.subTest(url=url):
                self.assertEqual(
                    web_url(url), "https://github.com/leejet/stable-diffusion.cpp"
                )
                self.assertEqual(repo_name(url), "leejet/stable-diffusion.cpp")

    def test_readme_line(self):
        self.assertEqual(
            readme_line(
                "stable-diffusion.cpp",
                "git@github.com:shiwano/stable-diffusion.cpp.git",
                REV[:12],
                REV,
            ),
            "- [stable-diffusion.cpp](https://github.com/shiwano/stable-diffusion.cpp)"
            f" at [`{REV[:12]}`](https://github.com/shiwano/stable-diffusion.cpp/tree/{REV})",
        )

    def test_update_readme(self):
        text = "Engines:\n\n- [stable-diffusion.cpp](old) at [`a`](old)\n- [audio.cpp](x) at [`b`](x)\n"
        line = "- [stable-diffusion.cpp](new) at [`c`](new)"
        self.assertEqual(
            update_readme(text, line),
            f"Engines:\n\n{line}\n- [audio.cpp](x) at [`b`](x)\n",
        )

    def test_update_readme_without_line(self):
        with self.assertRaises(ValueError):
            update_readme("- [audio.cpp](x)\n", "- [stable-diffusion.cpp](new)")

    def test_update_build_rs(self):
        self.assertEqual(
            update_build_rs('"-DAUDIOCPP_VERSION=v0.9.7",', "v0.9.8"),
            '"-DAUDIOCPP_VERSION=v0.9.8",',
        )


if __name__ == "__main__":
    unittest.main()
