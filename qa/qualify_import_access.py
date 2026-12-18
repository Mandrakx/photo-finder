"""Qualify source opens during import, display and personal tag and text edits on Windows."""
import argparse
import io
import json
import shutil
import stat
import subprocess
import tempfile
import uuid
import zipfile
from collections import Counter
from pathlib import Path

from qa.import_benchmark import snapshot

PROJECT = Path(__file__).resolve().parents[1]
# Generic read, SYNCHRONIZE, read attributes, traverse and list-directory.
READ_ONLY = 0x80000000 | 0x00100000 | 0x80 | 0x20 | 0x01
FILE_OPEN = 1
FILE_DELETE_ON_CLOSE = 0x1000


def replace_once(text, old, new):
    if text.count(old) != 1:
        raise ValueError(f"source-access probe requires review at {old!r}")
    return text.replace(old, new)


def instrument(scratch, tree):
    archive = subprocess.check_output(
        ["git", "archive", "--format=zip", tree, "Cargo.toml", "Cargo.lock", "crates", "contracts", "src-tauri"],
        cwd=PROJECT,
    )
    with zipfile.ZipFile(io.BytesIO(archive)) as files:
        files.extractall(scratch)
    crate = scratch / "crates/source-access/src"
    access = crate / "windows_access.rs"
    text = access.read_text(encoding="utf-8")
    text = replace_once(
        text, "    let mut units: Vec<u16>",
        "    let audit_target = audit::classify(parent, name)?;\n    let mut units: Vec<u16>",
    )
    text = replace_once(text, "        NtCreateFile(\n", "        audit::audited_create!(audit_target,\n")
    access.write_text(text + '\n#[path = "import_access_probe.rs"]\npub mod audit;\n', encoding="utf-8")
    shutil.copyfile(PROJECT / "src-tauri/tests/support/import_access_probe.rs", crate / "import_access_probe.rs")
    with (crate / "lib.rs").open("a", encoding="utf-8") as file:
        file.write("\npub use windows_access::audit::install as install_import_probe;\n")
    example = scratch / "src-tauri/examples/import_benchmark.rs"
    text = example.read_text(encoding="utf-8")
    marker = "    let args: Vec<PathBuf>"
    text = replace_once(text, marker, "    if source_access::install_import_probe()? { return Ok(()); }\n" + marker)
    marker = "        count += page.entries.len();"
    text = replace_once(text, marker, """
        for photo in &page.entries {
            let jpeg = library.thumbnail(&photo.photo_id)?;
            if !jpeg.starts_with(&[0xff, 0xd8]) {
                return Err("expected a gallery thumbnail".into());
            }
            let preview = library.preview(&photo.photo_id)?;
            if !preview.starts_with(&[0xff, 0xd8]) {
                return Err("expected a viewer preview".into());
            }
            let details = reader.gallery_photo_details(&photo.photo_id)?.ok_or("missing photo")?;
            let edited = library.edit_personal_tag(&photo.photo_id, details.annotation_revision, "Rivière", true)?;
            let removed = library.edit_personal_tag(&photo.photo_id, edited.annotation_revision, "Rivière", false)?;
            let annotated = library.set_personal_text(&photo.photo_id, removed.annotation_revision, "Promenade sur le sable")?;
            library.set_personal_text(&photo.photo_id, annotated.annotation_revision, "Promenade sur la dune")?;
        }
""" + marker)
    example.with_name("qualify_import_access.rs").write_text(text, encoding="utf-8")


def run_case(binary, source, argument):
    baseline = snapshot(source)
    try:
        process = subprocess.run([binary, source, argument], capture_output=True, text=True)
    finally:
        if snapshot(source) != baseline:
            raise RuntimeError("synthetic tree changed")
    if process.returncode:
        raise RuntimeError(f"instrumented process failed: {process.stderr}")
    counts = Counter()
    for line in process.stderr.splitlines():
        if line.startswith("PF_ACCESS "):
            _, target, access, disposition, options, status = line.split()
            counts[(target, *[int(n, 16) for n in (access, disposition, options, status)])] += 1
    return counts, process.stdout


def mutation(event):
    _, access, disposition, options, _ = event
    return bool(access & ~READ_ONLY or disposition != FILE_OPEN or options & FILE_DELETE_ON_CLOSE)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--tree", default="HEAD", help="Git tree to qualify (defaults to HEAD)")
    parser.add_argument("deployment", type=Path, help="existing private photo-finder-idx005-* LPAC test deployment")
    args = parser.parse_args()
    deployment = args.deployment.absolute()
    temp = Path(tempfile.gettempdir()).resolve(strict=True)
    if deployment.parent != temp or not deployment.name.startswith("photo-finder-idx005-"):
        parser.error("expected a local qualification deployment in the temporary application area")
    for path in (deployment, temp, *temp.parents):
        if path.lstat().st_file_attributes & stat.FILE_ATTRIBUTE_REPARSE_POINT:
            parser.error("indirect deployment")
    if not (deployment / "worker-runtime/exiftool/exiftool").is_file():
        parser.error("qualified runtime missing")
    scratch = Path(tempfile.mkdtemp(prefix="photo-finder-access-"))
    instrument(scratch, args.tree)
    build = subprocess.check_output(
        ["cargo", "build", "--locked", "--offline", "--example", "qualify_import_access", "--message-format=json",
         "--manifest-path", str(scratch / "src-tauri/Cargo.toml")], cwd=scratch, text=True,
    )
    artifacts = [json.loads(line) for line in build.splitlines()]
    result, = [a["executable"] for a in artifacts if a.get("executable") and a["target"]["name"] == "qualify_import_access"]
    binary = deployment / f"import-access-{uuid.uuid4()}.exe"
    with binary.open("xb") as dest, open(result, "rb") as src:
        shutil.copyfileobj(src, dest)

    source = scratch / "copies"
    workspace = scratch / "workspace"
    control = scratch / "control"
    for path in (source, workspace, control):
        path.mkdir()
    shutil.copyfile(scratch / "src-tauri/tests/fixtures/exiftool-qualification.jpg", source / "fixture.jpg")
    (control / "witness.txt").write_bytes(b"synthetic write-access control")
    witnesses, _ = run_case(binary, control, "--control")
    observed = Counter()
    for event, total in witnesses.items():
        if event[0] == "member" and mutation(event):
            observed[event[-1]] += total
    if observed != {0: 1, 0xC0000043: 1}:
        raise ValueError("expected one successful write open and one sharing violation on the witness")

    events, result = run_case(binary, source, workspace)
    if json.loads(result)["catalogued_photos"] != 1:
        raise ValueError("expected one published photo")
    if any(mutation(event) for event in events):
        raise ValueError("unsafe source access observed")
    if {event[0] for event in events if event[-1] == 0} != {"root", "member"}:
        raise ValueError("expected successful opens of both root and member")
    print("Witness write opens: 1 successful, 1 rejected (sharing violation)")
    for (target, access, disposition, options, status), count in sorted(events.items()):
        print(f"{target}: access={access:#x} disposition={disposition} options={options:#x} status={status:#x} count={count}")
    print("1 photo published, JPEG thumbnail and preview read, personal tag added and removed, personal text saved and replaced, 0 mutation requests observed, source snapshot identical")


if __name__ == "__main__":
    main()
