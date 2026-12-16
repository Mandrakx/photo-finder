"""Run three fresh catalogues through the INT-014 production import."""
import argparse
import hashlib
import json
import stat
import subprocess
from pathlib import Path

from qa.indexing_benchmark import measure_three_passes


def snapshot(source):
    result = {}
    pending = [source]
    while pending:
        path = pending.pop()
        info = path.lstat()
        if info.st_file_attributes & stat.FILE_ATTRIBUTE_REPARSE_POINT:
            raise ValueError("indirect source entry")
        digest = None
        if stat.S_ISDIR(info.st_mode):
            pending.extend(path.iterdir())
        else:
            with path.open("rb") as stream:
                digest = hashlib.file_digest(stream, "sha256").hexdigest()
        result[path.relative_to(source)] = (
            info.st_size, info.st_mtime_ns, info.st_file_attributes, digest
        )
    return result


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("binary", type=Path)
    parser.add_argument("source", type=Path)
    parser.add_argument("workspace", type=Path)
    parser.add_argument("sample_size", type=int)
    args = parser.parse_args()
    if args.sample_size < 1:
        parser.error("sample_size must be positive")
    source = args.source.absolute()
    workspace = args.workspace.absolute()
    baseline = snapshot(source)

    def measure():
        try:
            output = subprocess.check_output([args.binary.absolute(), source, workspace])
        finally:
            if snapshot(source) != baseline:
                raise RuntimeError("source changed during import")
        run = json.loads(output)
        if run["catalogued_photos"] != args.sample_size:
            raise ValueError("incomplete gallery")
        return run

    runs = measure_three_passes(measure, args.sample_size)
    print(json.dumps({
        "scope": "metadata_import",
        "sample_size": args.sample_size,
        "runs": runs,
        "slowest_projected_seconds": max(r["projected_seconds"] for r in runs),
    }, indent=2))


if __name__ == "__main__":
    main()
