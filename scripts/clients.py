import argparse
import sys
from pathlib import Path

from lib.clients import check_client, check_release, languages

ROOT = Path(__file__).resolve().parent.parent


def main():
    parser = argparse.ArgumentParser()
    commands = parser.add_subparsers(dest="command", required=True)
    commands.add_parser("list")
    check = commands.add_parser("check")
    check.add_argument("tag")
    check.add_argument(
        "--no-registry", action="store_true", help="skip the registry, for a tag that is itself the release"
    )
    args = parser.parse_args()

    if args.command == "list":
        print("\n".join(languages(ROOT)))
        return 0
    if args.tag.startswith("clients/"):
        errors = check_client(ROOT, args.tag, registry=not args.no_registry)
    else:
        errors = check_release(ROOT, args.tag)
    for error in errors:
        print(f"clients: {error}", file=sys.stderr)
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main())
