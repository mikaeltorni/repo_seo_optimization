"""Centralized logging for the seo_optimization tooling.

Every script in this repository imports :func:`get_logger` from this module
instead of configuring logging itself, so diagnostics stay uniform and stdout
remains reserved for machine-readable or documented CLI output.

Components
----------
get_logger(name)
    Return the configured logger for a module, attaching the shared stderr
    handler exactly once.
traced(func)
    Decorator that records a function's module, name, arguments on entry and
    return value on exit at DEBUG level.

Usage
-----
    from seo_logging import get_logger, traced

    log = get_logger(__name__)

    @traced
    def parse(path):
        ...

Set ``SEO_LOG_LEVEL=DEBUG`` to see the call trace. Set ``SEO_LOG_FILE=1`` to
mirror records into the repository-root ``.log/`` directory.
"""

from __future__ import annotations

import functools
import logging
import os
from pathlib import Path
from typing import Any, Callable, TypeVar

_HANDLER_FLAG = "_seo_logging_configured"
_LOG_DIR = Path(__file__).resolve().parent.parent / ".log"
_FORMAT = "%(asctime)s %(levelname)-7s %(name)s: %(message)s"

F = TypeVar("F", bound=Callable[..., Any])


def _configure_root() -> None:
    """Attach the shared stderr handler (and optional file handler) once.

    Logging setup is best-effort: a read-only or missing ``.log/`` directory
    degrades to stderr-only rather than aborting the caller's workflow.
    """
    root = logging.getLogger("seo")
    if getattr(root, _HANDLER_FLAG, False):
        return

    level_name = os.environ.get("SEO_LOG_LEVEL", "INFO").upper()
    root.setLevel(getattr(logging, level_name, logging.INFO))

    stream = logging.StreamHandler()  # stderr by default
    stream.setFormatter(logging.Formatter(_FORMAT))
    root.addHandler(stream)

    if os.environ.get("SEO_LOG_FILE"):
        try:
            _LOG_DIR.mkdir(parents=True, exist_ok=True)
            file_handler = logging.FileHandler(_LOG_DIR / "seo_optimization.log", encoding="utf-8")
            file_handler.setFormatter(logging.Formatter(_FORMAT))
            root.addHandler(file_handler)
        except OSError as exc:  # pragma: no cover - environment dependent
            root.warning("file logging disabled (%s): %s", _LOG_DIR, exc)

    root.propagate = False
    setattr(root, _HANDLER_FLAG, True)


def get_logger(name: str) -> logging.Logger:
    """Return the shared logger for ``name``.

    Parameters
    ----------
    name:
        Usually ``__name__``. The returned logger is namespaced under ``seo``
        so every record routes through the one handler configured here.
    """
    _configure_root()
    return logging.getLogger("seo").getChild(name.rsplit(".", 1)[-1])


def traced(func: F) -> F:
    """Log a function's arguments on entry and its return value on exit.

    Parameters
    ----------
    func:
        The function to wrap. The emitted DEBUG records carry the defining
        module and the function name so a trace identifies its own source.
    """
    log = get_logger(func.__module__)

    @functools.wraps(func)
    def wrapper(*args: Any, **kwargs: Any) -> Any:
        log.debug("-> %s.%s args=%r kwargs=%r", func.__module__, func.__qualname__, args, kwargs)
        result = func(*args, **kwargs)
        log.debug("<- %s.%s returned %r", func.__module__, func.__qualname__, result)
        return result

    return wrapper  # type: ignore[return-value]
