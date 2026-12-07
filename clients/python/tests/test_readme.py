from __future__ import annotations

import ast
import os
import re

from tests import support


def test_the_python_examples_of_the_readmes_compile() -> None:
    for readme in ("README.md", "clients/python/README.md"):
        with open(os.path.join(support.ROOT, readme), encoding="utf-8") as f:
            blocks = re.findall(r"^```python\n(.*?)^```$", f.read(), re.M | re.S)
        assert blocks, readme
        for block in blocks:
            compile(block, readme, "exec", flags=ast.PyCF_ALLOW_TOP_LEVEL_AWAIT)
