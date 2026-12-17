"""Audit SRC-001-H artifacts read-only. Report notice coverage, including gaps."""

import argparse
import hashlib
import json
from pathlib import Path, PurePosixPath
from zipfile import ZipFile

from windows_onnx_corpus import GRAPHS


HERE = Path(__file__).resolve().parent


def sha256(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def audit(root):
    runtime = root / "worker-runtime"
    reference = json.loads((HERE / "results.json").read_bytes())
    artifacts = {**GRAPHS, "tokenizer.json": reference["model_sha256"]["tokenizer.json"]}
    for name, expected in artifacts.items():
        if sha256(runtime / name) != expected:
            raise ValueError(f"SHA-256 mismatch: {name}")

    report = {}
    lock = HERE / "requirements-windows-cpu-qualification.txt"
    for line in lock.read_text(encoding="utf-8").splitlines():
        if not line.strip() or line.startswith("#"):
            continue
        requirement, expected = line.split(" --hash=sha256:")
        package, version = requirement.split("==")
        wheels = list((root / "verified-wheels").glob(f"{package}-{version}-*.whl"))
        if len(wheels) != 1 or sha256(wheels[0]) != expected:
            raise ValueError(f"Missing, ambiguous or unverified wheel: {requirement}")

        notices = []
        with ZipFile(wheels[0]) as wheel:
            for name in sorted(wheel.namelist()):
                basename = PurePosixPath(name).name.lower()
                if not basename.startswith(("license", "licence", "thirdpartynotice", "notice", "copying", "copyright")):
                    continue
                if wheel.getinfo(name).is_dir():
                    continue
                data = wheel.read(name)
                if (runtime / "packages" / name).read_bytes() != data:
                    raise ValueError(f"Installed notice differs: {name}")
                notices.append(name)
        report[requirement] = notices
    return {"verified_model_artifacts": artifacts, "installed_notice_files": report}


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("qualification_root", type=Path)
    print(json.dumps(audit(parser.parse_args().qualification_root), indent=2))
