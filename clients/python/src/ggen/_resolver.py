from __future__ import annotations

import os
import threading
from collections.abc import Callable, Sequence
from contextlib import suppress
from dataclasses import dataclass
from functools import partial
from typing import Any

from . import _binary as binary
from ._binary import (
    ARCHIVE_DIGEST,
    AUTO_ORDER,
    BACKENDS,
    IDLE_TIMEOUT,
    RELEASES,
    Device,
    Manifest,
    OnDownload,
    Resolved,
)
from ._errors import GGenError
from ._version import SERVER_VERSION


@dataclass(frozen=True)
class _Lister:
    """A program that lists the devices."""

    name: str
    list: Callable[[], list[Device]]


Failures = list[tuple[str, Exception]]
"""The listers that failed, by name."""


def _first_devices(listers: list[_Lister], failures: Failures) -> tuple[str, list[Device]] | None:
    """The devices of the first of `listers` that runs, with its name; `failures` gets those before it."""
    for lister in listers:
        try:
            return lister.name, lister.list()
        except (binary.Stopped, binary.HandlerFailure):
            raise
        except Exception as e:
            failures.append((lister.name, e))
    return None


def _describe(failures: Failures) -> str:
    return "; ".join(f"{name}: {error}" for name, error in failures)


@dataclass(frozen=True)
class _Source:
    """The manifest `auto` chooses with."""

    manifest: Manifest | None = None
    consulted: bool = False
    """Whether the release's manifest was asked for."""
    unreachable: Exception | None = None
    """Why the release's manifest is missing."""


@dataclass(frozen=True)
class _Choice:
    backend: str
    missing: bool = False
    """Whether the devices report a better backend that only the release's manifest may have."""


class Resolver:
    """One resolution of the binary, or of the devices."""

    def __init__(
        self,
        *,
        binary_dir: str | None,
        prune_binaries: bool,
        download: bool,
        on_download: OnDownload | None,
        releases: str | None,
        stop: threading.Event | None = None,
        idle_timeout: float = IDLE_TIMEOUT,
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

    def find_devices(self) -> list[Device]:
        with binary.io_unavailable(self._binary_dir):
            return self._find_devices()

    def _find_devices(self) -> list[Device]:
        fallback = binary.relay_backend()
        installed = self._installed([fallback, *(b for b in BACKENDS if b != fallback)])
        failures: Failures = []
        found = _first_devices([self._resolved_lister(b, download=False) for b in installed], failures)
        found = found or _first_devices(self._downloaded_listers(fallback, installed), failures)
        if found:
            return found[1]
        if not failures:
            raise GGenError(
                "BINARY_UNAVAILABLE",
                f"no ggen binary for {self._platform} in {self._binary_dir} and download is false",
            )
        last = failures[-1][1]
        if len(failures) == 1:
            raise last
        raise GGenError(last.code if isinstance(last, GGenError) else "BINARY_UNAVAILABLE", _describe(failures))

    def _downloaded_listers(self, fallback: str, installed: list[str]) -> list[_Lister]:
        """What lists the devices when no installed binary does."""
        source: Manifest | None = None
        with suppress(Exception):
            source = self._known()
        if source is None and self._download:
            with suppress(Exception):
                source = self._fetch()
        probe = (source or {}).get("probes", {}).get(self._platform)
        if probe:
            usable = self._download or os.path.exists(binary.probe_path(self._binary_dir, probe))
            return [self._probe_lister(probe)] if usable else []
        if not self._download or fallback in installed:
            return []
        return [self._resolved_lister(fallback, download=True)]

    def _choose(self, backend: str | None) -> Resolved:
        if self._download:
            binary.remove_abandoned(self._binary_dir)
        if backend is None or backend == "auto":
            backend = self._auto()
        elif backend not in BACKENDS:
            raise GGenError("INPUT_INVALID", f"backend: one of auto, {', '.join(BACKENDS)}", field="backend")
        return Resolved(path=self._ensure(backend), backend=backend)

    def _auto(self) -> str:
        if self._platform == "darwin-arm64":
            return "metal"
        try:
            choice = self._detect(remote=False)
        except (binary.Stopped, binary.HandlerFailure):
            raise
        except Exception:
            if not self._download:
                raise
            choice = self._detect(remote=True)
        if choice.missing:
            self._merge()
            choice = self._detect(remote=True)
        return choice.backend

    def _known(self) -> Manifest | None:
        return binary.saved_manifest(self._binary_dir, self._version)

    def _fetch(self) -> Manifest:
        return binary.release_manifest(self._binary_dir, self._version, self._releases, self._stop)

    def _merge(self) -> Manifest:
        if self._merged is None:
            release = self._fetch()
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

    def _installed(self, backends: Sequence[str]) -> list[str]:
        """Those of `backends` whose executable is in the binary directory."""
        return [b for b in backends if os.path.exists(binary.executable(self._binary_dir, b))]

    def _detect(self, *, remote: bool) -> _Choice:
        """The first backend of `AUTO_ORDER` with a binary whose devices are here; `remote` asks the release first."""
        installed = self._installed(AUTO_ORDER)
        source = self._source(remote, installed)
        candidates = self._candidates(source, installed)
        settled = source.consulted or not self._download
        if settled and candidates == ["cpu"]:
            return _Choice("cpu")
        failures: Failures = []
        found = _first_devices(self._listers(candidates, installed, source.manifest), failures)
        if found:
            name, devices = found
            available = [b for b in AUTO_ORDER if any(d.backend == b for d in devices)]
            usable = next((b for b in available if b in candidates), None)
            if usable:
                return _Choice(usable, missing=not settled and usable != available[0])
            failures.append((name, Exception(f"none of {', '.join(candidates)} has a device")))
        raise GGenError("BINARY_UNAVAILABLE", f"no ggen backend for {self._platform} runs here ({_describe(failures)})")

    def _source(self, remote: bool, installed: list[str]) -> _Source:
        if not self._download:
            return _Source()
        manifest = self._known()
        if not remote and (manifest is not None or installed):
            return _Source(manifest)
        try:
            return _Source(self._merge(), consulted=True)
        except binary.Stopped:
            raise
        except Exception as e:
            return _Source(consulted=True, unreachable=e)

    def _candidates(self, source: _Source, installed: list[str]) -> list[str]:
        """The backends that are installed or have an archive, in the order of `AUTO_ORDER`."""
        archives = source.manifest["archives"] if source.manifest else {}
        candidates = [b for b in AUTO_ORDER if b in installed or f"{self._platform}-{b}" in archives]
        if candidates:
            return candidates
        where = f"{self._binary_dir} or the manifest of {self._version}" if self._download else self._binary_dir
        why = f" ({source.unreachable})" if source.unreachable else ""
        raise GGenError("BINARY_UNAVAILABLE", f"no ggen binary for {self._platform} in {where}{why}")

    def _listers(self, candidates: list[str], installed: list[str], manifest: Manifest | None) -> list[_Lister]:
        """The candidates' binaries, cpu's first, then the installed ones; `ggen-probe` stands in for those not
        installed."""
        order = sorted(candidates, key=lambda b: (b != "cpu", b not in installed))
        probe = (manifest or {}).get("probes", {}).get(self._platform)
        listers = [_Lister(b, partial(self._devices, b)) for b in order if not probe or b in installed]
        if len(listers) < len(order):
            listers.append(self._probe_lister(probe))
        return listers

    def _devices(self, backend: str) -> list[Device]:
        return binary.devices(self._ensure(backend))

    def _resolved_lister(self, backend: str, *, download: bool) -> _Lister:
        resolver = Resolver(
            binary_dir=self._root,
            prune_binaries=self._prune,
            download=download,
            on_download=self._on_download,
            releases=self._releases,
            stop=self._stop,
            idle_timeout=self._idle_timeout,
        )
        return _Lister(backend, lambda: binary.devices(resolver.resolve(backend).path))

    def _probe_lister(self, probe: dict[str, Any]) -> _Lister:
        return _Lister(
            "ggen-probe",
            lambda: binary.probe_devices(binary.ensure_probe(self._binary_dir, probe, self._stop)),
        )
