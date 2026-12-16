import argparse
import sys
from pathlib import Path

from lib.clients import check_client, check_release, languages, on_main

ROOT = Path(__file__).resolve().parent.parent


def main():
    parser = argparse.ArgumentParser()
    commands = parser.add_subparsers(dest="command", required=True)
    commands.add_parser("list")
    check = commands.add_parser("check")
    check.add_argument("tag")
    check.add_argument("--no-registry", action="store_true", help="skip the registries")
    check.add_argument(
        "--on-main", metavar="COMMIT", help="require COMMIT to be on origin/main"
    )
    args = parser.parse_args()

    if args.command == "list":
        print("\n".join(languages(ROOT)))
        return 0
    if args.tag.startswith("clients/"):
        errors = check_client(ROOT, args.tag, registry=not args.no_registry)
    else:
        errors = check_release(ROOT, args.tag, registry=not args.no_registry)
    if args.on_main and not on_main(ROOT, args.on_main):
        errors.append(f"{args.tag} is not on main")
    for error in errors:
        print(f"clients: {error}", file=sys.stderr)
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main())
