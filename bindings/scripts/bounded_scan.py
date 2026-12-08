#!/usr/bin/env python3
"""Deterministic, bounded directory enumeration shared by release evidence scanners."""
from __future__ import annotations
import os
from dataclasses import dataclass
from pathlib import Path

@dataclass(frozen=True)
class ScannedEntry:
    name: str
    path: Path
    is_directory: bool
    is_file: bool
    is_symlink: bool

def bounded_sorted_scandir(directory: Path, remaining_entries: int) -> tuple[list[ScannedEntry] | None, str | None]:
    """Read at most remaining_entries entries, plus one cap-detection entry."""
    if remaining_entries < 0:
        return None, "negative remaining directory-entry budget"
    children: list[ScannedEntry] = []
    try:
        with os.scandir(directory) as iterator:
            for entry in iterator:
                if len(children) >= remaining_entries:
                    return None, f"directory entry cap {remaining_entries} exceeded"
                try:
                    is_symlink = entry.is_symlink()
                    is_directory = entry.is_dir(follow_symlinks=True)
                    is_file = entry.is_file(follow_symlinks=True)
                except OSError:
                    return None, "directory entry type could not be inspected"
                children.append(ScannedEntry(entry.name, Path(entry.path), is_directory, is_file, is_symlink))
    except OSError:
        return None, "directory could not be enumerated"
    children.sort(key=lambda item: (item.name.casefold(), item.name))
    return children, None
