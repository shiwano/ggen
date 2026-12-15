# Adapted from konte under the MIT License (see konte-LICENSE).
import re
from pathlib import Path

SUBJECT_MAX = 72
RELEASE_MARK = "🔮"
RELEASE = re.compile(r"🔮 Materialize v(\S+)")
CLIENT_RELEASE = re.compile(r"🔮 Materialize ([a-z][a-z0-9./-]*) v(\S+)")
GIT_AUTHORED = re.compile(r"(?:(?:fixup|squash|amend)! |Merge )")
PR_SUFFIX = re.compile(r" \(#[0-9]+\)$")
TYPE_PREFIX = re.compile(r"[A-Za-z]+(?:\([^)]*\))?!?: ")
SCOPE = re.compile(r"([a-z][a-z0-9./-]*): ")
ENGINES = "engines/"
CLIENTS = sorted(
    path.name
    for path in (Path(__file__).resolve().parents[2] / "clients").iterdir()
    if path.is_dir()
)
SCOPES = ("ggen", "engine", *CLIENTS)
CLIENT_FILES = {"composer.json": "php"}
SHARED = (
    ".agents/",
    ".github/",
    "scripts/",
    "Makefile",
    "README.md",
    "flake.lock",
    "flake.nix",
    "tests/docs.rs",
)
ATTRIBUTION = re.compile(
    r"(?:co-authored-by:|claude-session:|generated[- ](?:by|with)\b)", re.I | re.ASCII
)
SESSION_LINK = re.compile(r"claude\.ai/code/session_\w", re.I | re.ASCII)
SCISSORS = re.compile(r"# -+ >8 -+")

# Unicode Extended_Pictographic ranges.
EMOJI = re.compile(
    r"["
    r"\u00a9\u00ae\u203c\u2049\u2122\u2139\u2194-\u2199\u21a9-\u21aa\u231a-\u231b"
    r"\u2328\u23cf\u23e9-\u23f3\u23f8-\u23fa\u24c2\u25aa-\u25ab\u25b6\u25c0"
    r"\u25fb-\u25fe\u2600-\u2604\u260e\u2611\u2614-\u2615\u2618\u261d\u2620"
    r"\u2622-\u2623\u2626\u262a\u262e-\u262f\u2638-\u263a\u2640\u2642\u2648-\u2653"
    r"\u265f-\u2660\u2663\u2665-\u2666\u2668\u267b\u267e-\u267f\u2692-\u2697\u2699"
    r"\u269b-\u269c\u26a0-\u26a1\u26a7\u26aa-\u26ab\u26b0-\u26b1\u26bd-\u26be"
    r"\u26c4-\u26c5\u26c8\u26ce-\u26cf\u26d1\u26d3-\u26d4\u26e9-\u26ea"
    r"\u26f0-\u26f5\u26f7-\u26fa\u26fd\u2702\u2705\u2708-\u270d\u270f\u2712\u2714"
    r"\u2716\u271d\u2721\u2728\u2733-\u2734\u2744\u2747\u274c\u274e\u2753-\u2755"
    r"\u2757\u2763-\u2764\u2795-\u2797\u27a1\u27b0\u27bf\u2934-\u2935\u2b05-\u2b07"
    r"\u2b1b-\u2b1c\u2b50\u2b55\u3030\u303d\u3297\u3299\U0001f004"
    r"\U0001f02c-\U0001f02f\U0001f094-\U0001f09f\U0001f0af-\U0001f0b0\U0001f0c0"
    r"\U0001f0cf-\U0001f0d0\U0001f0f6-\U0001f0ff\U0001f170-\U0001f171"
    r"\U0001f17e-\U0001f17f\U0001f18e\U0001f191-\U0001f19a\U0001f1ae-\U0001f1e5"
    r"\U0001f201-\U0001f20f\U0001f21a\U0001f22f\U0001f232-\U0001f23a"
    r"\U0001f23c-\U0001f23f\U0001f249-\U0001f25f\U0001f266-\U0001f321"
    r"\U0001f324-\U0001f393\U0001f396-\U0001f397\U0001f399-\U0001f39b"
    r"\U0001f39e-\U0001f3f0\U0001f3f3-\U0001f3f5\U0001f3f7-\U0001f3fa"
    r"\U0001f400-\U0001f4fd\U0001f4ff-\U0001f53d\U0001f549-\U0001f54e"
    r"\U0001f550-\U0001f567\U0001f56f-\U0001f570\U0001f573-\U0001f57a\U0001f587"
    r"\U0001f58a-\U0001f58d\U0001f590\U0001f595-\U0001f596\U0001f5a4-\U0001f5a5"
    r"\U0001f5a8\U0001f5b1-\U0001f5b2\U0001f5bc\U0001f5c2-\U0001f5c4"
    r"\U0001f5d1-\U0001f5d3\U0001f5dc-\U0001f5de\U0001f5e1\U0001f5e3\U0001f5e8"
    r"\U0001f5ef\U0001f5f3\U0001f5fa-\U0001f64f\U0001f680-\U0001f6c5"
    r"\U0001f6cb-\U0001f6d2\U0001f6d5-\U0001f6e5\U0001f6e9\U0001f6eb-\U0001f6f0"
    r"\U0001f6f3-\U0001f6ff\U0001f7da-\U0001f7ff\U0001f80c-\U0001f80f"
    r"\U0001f848-\U0001f84f\U0001f85a-\U0001f85f\U0001f888-\U0001f88f"
    r"\U0001f8ae-\U0001f8af\U0001f8bc-\U0001f8bf\U0001f8c2-\U0001f8cf"
    r"\U0001f8d9-\U0001f8ff\U0001f90c-\U0001f93a\U0001f93c-\U0001f945"
    r"\U0001f947-\U0001f9ff\U0001fa58-\U0001fa5f\U0001fa6e-\U0001faff"
    r"\U0001fc00-\U0001fffd"
    r"]"
)


def strip_git_comments(message):
    lines = []
    for line in message.replace("\r\n", "\n").replace("\r", "\n").split("\n"):
        if SCISSORS.fullmatch(line):
            break
        if not line.startswith("#"):
            lines.append(line)
    return "\n".join(lines)


def in_scope(path, roots):
    return any(
        path == root or (root.endswith("/") and path.startswith(root)) for root in roots
    )


def path_scope(path):
    if in_scope(path, (ENGINES, ".gitmodules")):
        return "engine"
    for name in CLIENTS:
        if in_scope(
            path, (f"clients/{name}/", f".github/workflows/release-{name}.yml")
        ):
            return name
    if path in CLIENT_FILES:
        return CLIENT_FILES[path]
    if in_scope(path, SHARED):
        return None
    return "ggen"


def commit_scope(paths):
    scopes = {path: path_scope(path) for path in paths}
    engine = next((path for path, scope in scopes.items() if scope == "engine"), None)
    other = next((path for path, scope in scopes.items() if scope != "engine"), None)
    if engine and other:
        raise ValueError(
            f'{engine} and {other} change together — commit engine changes alone under "engine: "'
        )
    owners = set(scopes.values()) - {None}
    return owners.pop() if len(owners) == 1 else "ggen"


def check_paths(scope, paths):
    if not scope or not paths:
        return []
    try:
        expected = commit_scope(paths)
    except ValueError as error:
        return [str(error)]
    if scope != expected:
        return [f'the changes take "{expected}: ", not "{scope}: "']
    return []


def check_commit_message(message, *, version=None, previous_version=None, paths=None):
    message = message.removeprefix("\ufeff")
    lines = message.replace("\r\n", "\n").replace("\r", "\n").strip().split("\n")
    subject, *body = [line.rstrip() for line in lines]
    subject = PR_SUFFIX.sub("", subject)

    if not subject:
        return ["the subject is empty"]
    if GIT_AUTHORED.match(subject):
        return []

    moves = (
        version is not None
        and previous_version is not None
        and version != previous_version
    )
    if subject.startswith(RELEASE_MARK):
        return check_release(subject, body, version, previous_version, moves, paths)
    if moves:
        return [
            f'Cargo.toml moves to v{version} — the subject is "{RELEASE_MARK} Materialize v{version}", with no body'
        ]

    errors = []
    reverting = subject.startswith('Revert "')
    length = len(subject)
    if length > SUBJECT_MAX and not reverting:
        errors.append(f"the subject is {length} characters — at most {SUBJECT_MAX}")
    reverted = subject.removeprefix('Revert "')
    scoped = SCOPE.match(reverted)
    scope = scoped[1] if scoped and scoped[1] in SCOPES else None
    if scoped and scope:
        text = reverted[scoped.end() :]
        prefix = TYPE_PREFIX.match(text)
        if prefix:
            errors.append(f'the subject has a type prefix — drop "{prefix[0]}"')
        elif not text or not "A" <= text[0] <= "Z":
            errors.append(
                f'the subject starts lowercase after "{scope}: " — capitalize its first word'
            )
    elif prefix := TYPE_PREFIX.match(reverted):
        errors.append(
            f'the subject has a type prefix — replace "{prefix[0]}" with a scope'
        )
    elif scoped:
        errors.append(f'"{scoped[1]}" is not a scope — use one of {", ".join(SCOPES)}')
    else:
        errors.append(
            f"the subject has no scope — start it with one of {', '.join(SCOPES)}"
        )
    if subject.endswith("."):
        errors.append("the subject ends with a period")
    if EMOJI.search(subject):
        errors.append("the subject has an emoji — only a release commit has one")

    if body and body[0]:
        errors.append("line 2 is not blank — separate the subject from the body")
    for number, line in enumerate(body, start=2):
        if ATTRIBUTION.match(line):
            errors.append(f"line {number} is an attribution trailer — remove it")
        elif SESSION_LINK.search(line):
            errors.append(f"line {number} links a Claude session — remove it")
    errors.extend(check_paths(scope, paths))
    return errors


def check_release(subject, body, version, previous_version, moves, paths):
    errors = []
    if any(body):
        errors.append("a release commit has no body")
    client = CLIENT_RELEASE.fullmatch(subject)
    if client:
        if client[1] not in CLIENTS:
            errors.append(
                f'"{client[1]}" is not a client — use one of {", ".join(CLIENTS)}'
            )
        else:
            errors.extend(check_paths(client[1], paths))
        if moves:
            errors.append("a client release commit leaves Cargo.toml's version")
        return errors
    if previous_version is not None and not moves:
        errors.append("a release commit moves Cargo.toml's version")
    release = RELEASE.fullmatch(subject)
    if not release:
        errors.append(
            f'a release subject is "{RELEASE_MARK} Materialize v<version>" or "{RELEASE_MARK} Materialize <client> v<version>"'
        )
    elif version is not None and release[1] != version:
        errors.append(f"the subject names v{release[1]}, Cargo.toml is at v{version}")
    return errors
