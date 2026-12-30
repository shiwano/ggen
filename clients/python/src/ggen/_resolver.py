from __future__ import annotations

import os
import threading
from collections.abc import Callable
from dataclasses import dataclass

from . import _binary as binary
from ._binary import ARCHIVE_DIGEST, AUTO_ORDER, BACKENDS, RELEASES, Device, Manifest, OnDownload, Resolved
from ._errors import GGenError
from ._version import SERVER_VERSION


@dataclass(frozen=True)
class _Choice:
    backend: str
    missing: bool = False


class Resolver:
    """Chooses the backend and makes its binary ready, for one call."""

    def __init__(
        self,
        *,
        binary_dir: str | None,
        prune_binaries: bool,
        download: bool,
        on_download: OnDownload | None,
        releases: str | None,
        stop: threading.Event | None,
        idle_timeout: float,
    ) -> None:
        self._version = SERVER_VERSION
        self._root = binary_dir or binary.default_binary_dir()
        self._binary_dir = os.path.join(self._root, self._version)
        self._prune = prune_binaries is not False
        self._download = download is not False
        self._on_download = on_download
        self._releases = releases or RELEASES
        self._platform = binary.platform()
        self._stop = stop
        self._idle_timeout = idle_timeout
        self._merged: Manifest | None = None

    def resolve(self, backend: str | None) -> Resolved:
        with binary.io_unavailable(self._binary_dir):
            return self._choose(backend)

    def _choose(self, backend: str | None) -> Resolved:
        if self._download:
            binary.remove_abandoned(self._binary_dir)
        if backend is None or backend == "auto":
            try:
                chosen = self._detect(remote=False)
            except (binary.Stopped, binary.HandlerFailure):
                raise
            except Exception:
                if not self._download:
                    raise
                chosen = self._detect(remote=True)
            if chosen.missing:
                self._merge()
                chosen = self._detect(remote=True)
            backend = chosen.backend
        elif backend not in BACKENDS:
            raise GGenError("INPUT_INVALID", f"backend: one of auto, {', '.join(BACKENDS)}", field="backend")
        return Resolved(path=self._ensure(backend), backend=backend)

    def _known(self) -> Manifest | None:
        return binary.saved_manifest(self._binary_dir, self._version)

    def _merge(self) -> Manifest:
        if self._merged is None:
            release = binary.release_manifest(self._binary_dir, self._version, self._releases, self._stop)
            saved = self._known() or {}
            self._merged = {
                "version": self._version,
                "archives": {**release["archives"], **saved.get("archives", {})},
                "probes": {**release.get("probes", {}), **saved.get("probes", {})},
            }
        return self._merged

    def _ensure(self, backend: str) -> str:
        binary.check_stop(self._stop)
        path = binary.executable(self._binary_dir, backend)
        key = f"{self._platform}-{backend}"
        if os.path.exists(path):
            known = self._known() or {}
            expected = known.get("archives", {}).get(key, {}).get("sha256")
            recorded = binary.read_text(os.path.join(self._binary_dir, key, ARCHIVE_DIGEST))
            if not expected or recorded is None:
                binary.check_version(path, self._version)
            elif recorded.strip().lower() != expected.lower():
                raise GGenError(
                    "BINARY_UNAVAILABLE",
                    f"{os.path.join(self._binary_dir, key)} holds another archive than the manifest of "
                    f"{self._version}; remove it",
                )
            return path
        if not self._download:
            raise GGenError("BINARY_UNAVAILABLE", f"{path} not found and download is false")
        local = self._known()
        source = local if local is not None and key in local["archives"] else self._merge()
        binary.install(source, self._binary_dir, backend, self._on_download, self._stop, self._idle_timeout)
        if self._prune:
            binary.prune_versions(self._root, self._version)
        return path

    def _installed(self) -> list[str]:
        try:
            names = os.listdir(self._binary_dir)
        except OSError:
            names = []
        prefix = f"{self._platform}-"
        return [
            b
            for b in (name.removeprefix(prefix) for name in names if name.startswith(prefix))
            if b in BACKENDS and os.path.exists(binary.executable(self._binary_dir, b))
        ]

    def _detect(self, *, remote: bool) -> _Choice:
        if self._platform == "darwin-arm64":
            return _Choice("metal")
        installed = self._installed()
        source: Manifest | None = None
        unreachable = ""
        consulted = False
        if self._download:
            local = self._known()
            if not remote and local is not None:
                source = local
            elif remote or not any(b in installed for b in AUTO_ORDER):
                consulted = True
                try:
                    source = self._merge()
                except binary.Stopped:
                    raise
                except Exception as e:
                    unreachable = f" ({e})"
        archives = source["archives"] if source is not None else {}
        candidates = [b for b in AUTO_ORDER if b in installed or f"{self._platform}-{b}" in archives]
        if not candidates:
            where = f"{self._binary_dir} or the manifest of {self._version}" if self._download else self._binary_dir
            raise GGenError("BINARY_UNAVAILABLE", f"no ggen binary for {self._platform} in {where}{unreachable}")
        if (consulted or not self._download) and candidates == ["cpu"]:
            return _Choice("cpu")

        order = (
            [b for b in candidates if b == "cpu"]
            + [b for b in candidates if b != "cpu" and b in installed]
            + [b for b in candidates if b != "cpu" and b not in installed]
        )

        def lister(backend: str) -> Callable[[], list[Device]]:
            return lambda: binary.devices(self._ensure(backend))

        probe = (source or {}).get("probes", {}).get(self._platform)
        listers: list[tuple[str, Callable[[], list[Device]]]] = [
            (b, lister(b)) for b in order if not probe or b in installed
        ]
        if probe and any(b not in installed for b in order):
            listers.append(
                (
                    "ggen-probe",
                    lambda: binary.probe_devices(binary.ensure_probe(self._binary_dir, probe, self._stop)),
                ),
            )
        failures: list[str] = []
        for name, list_devices in listers:
            try:
                available = [d.backend for d in list_devices()]
            except (binary.Stopped, binary.HandlerFailure):
                raise
            except Exception as e:
                failures.append(f"{name}: {e}")
                continue
            usable = [b for b in candidates if b in available]
            if usable:
                better = AUTO_ORDER[: AUTO_ORDER.index(usable[0])]
                missing = (
                    self._download
                    and not consulted
                    and any(
                        b in available and b not in installed and f"{self._platform}-{b}" not in archives
                        for b in better
                    )
                )
                return _Choice(usable[0], missing)
            failures.append(f"{name}: none of {', '.join(candidates)} has a device")
            break
        raise GGenError("BINARY_UNAVAILABLE", f"no ggen backend for {self._platform} runs here ({'; '.join(failures)})")
