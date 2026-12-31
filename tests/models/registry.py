"""The operations of src/operations/, with what they share in place."""

import json
from pathlib import Path

DEFINITIONS = Path(__file__).resolve().parents[2] / "src" / "operations"


def registry():
    kinds = {}
    for path in sorted(DEFINITIONS.glob("*.json")):
        if path.name == "shared.json":
            continue
        operation = json.loads(path.read_text(encoding="utf-8"))
        variant = f":{operation['variant']}" if operation.get("variant") else ""
        kinds[f"{operation['family']}{variant}/{operation['operation']}"] = operation
    shared = json.loads((DEFINITIONS / "shared.json").read_text(encoding="utf-8"))
    for operation in kinds.values():
        if isinstance(operation["components"], str):
            operation["components"] = kinds[operation["components"]]["components"]
        for key, definition in operation["inputs"].items():
            if name := definition.pop("shared", None):
                operation["inputs"][key] = shared[name] | definition
    return kinds
