"""Run three fresh catalogues through the INT-014 production import."""
import argparse
import hashlib
import json
import stat
import subprocess
import uuid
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
    parser.add_argument("--search", help="measure a selective FTS query in a new process after each import")
    parser.add_argument("--expect-name", action="append", default=[], help="one expected matching filename per occurrence")
    args = parser.parse_args()
    if len(args.expect_name) > 64:
        parser.error("select up to 64 expected names for this query")
    if args.search is None and args.expect_name:
        parser.error("--expect-name requires --search")
    if args.search is not None and not args.search.strip():
        parser.error("--search must contain text")
    if args.sample_size < 1:
        parser.error("sample_size must be positive")
    source = args.source.absolute()
    workspace = args.workspace.absolute()
    baseline = snapshot(source)

    def measure():
        try:
            command = [args.binary.absolute(), source, workspace]
            if args.search is not None:
                command.append(str(uuid.uuid4()))
            run = json.loads(subprocess.check_output(command))
            if run["catalogued_photos"] != args.sample_size:
                raise ValueError("incomplete gallery")
            if args.search is not None:
                search = json.loads(subprocess.check_output([*command, "--search", args.search]))
                if sorted(search["result_names"]) != sorted(args.expect_name):
                    raise ValueError("unexpected gallery search results")
                run["search"] = {"query": args.search, **search}
        finally:
            if snapshot(source) != baseline:
                raise RuntimeError("source changed during import")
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
